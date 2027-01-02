//! Create, allocate, deallocate and activate budgets. Task: C-08.

mod common;

use common::Fixture;
use proviso_org::errors::Error;

#[test]
fn finance_creates_empty_active_budgets_with_rising_ids() {
    let f = Fixture::bare();
    f.client()
        .set_member(&f.admin, &f.finance, &proviso_org::types::role::FINANCE);
    let a = f.client().create_budget(&f.finance, &f.hash(1));
    let b = f.client().create_budget(&f.finance, &f.hash(2));
    assert_eq!((a, b), (1, 2));
    let budget = f.client().budget(&b);
    assert_eq!(budget.name_hash, f.hash(2));
    assert_eq!(
        (
            budget.allocated,
            budget.available,
            budget.reserved,
            budget.spent
        ),
        (0, 0, 0, 0)
    );
    assert!(budget.active);
}

#[test]
fn only_finance_manages_budgets() {
    let f = Fixture::new();
    for caller in [&f.admin, &f.requester, &f.approver1, &f.receiver, &f.seller] {
        assert_err!(
            f.client().try_create_budget(caller, &f.hash(3)),
            Error::NotAuthorized
        );
        assert_err!(
            f.client().try_allocate(caller, &f.budget_id, &1),
            Error::NotAuthorized
        );
        assert_err!(
            f.client().try_deallocate(caller, &f.budget_id, &1),
            Error::NotAuthorized
        );
        assert_err!(
            f.client()
                .try_set_budget_active(caller, &f.budget_id, &false),
            Error::NotAuthorized
        );
    }
}

#[test]
fn allocate_and_deallocate_keep_the_equations() {
    let f = Fixture::new();
    f.client().deposit(&f.finance, &500);
    let b = f.client().create_budget(&f.finance, &f.hash(2));
    f.client().allocate(&f.finance, &b, &300);
    let budget = f.budget_by(b);
    assert_eq!((budget.allocated, budget.available), (300, 300));
    assert_eq!(f.client().treasury().unallocated, 200);
    f.check_invariants();

    f.client().deallocate(&f.finance, &b, &120);
    let budget = f.budget_by(b);
    assert_eq!((budget.allocated, budget.available), (180, 180));
    assert_eq!(f.client().treasury().unallocated, 320);
    let custody = f.client().treasury().custody;
    assert_eq!(custody, 1_500, "custody is unchanged by allocation");
    f.check_invariants();
}

#[test]
fn allocate_boundaries() {
    let f = Fixture::new();
    assert_err_unchanged!(
        f,
        f.client().try_allocate(&f.finance, &f.budget_id, &0),
        Error::InvalidAmount
    );
    assert_err_unchanged!(
        f,
        f.client().try_allocate(&f.finance, &f.budget_id, &-1),
        Error::InvalidAmount
    );
    assert_err_unchanged!(
        f,
        f.client().try_allocate(&f.finance, &99, &1),
        Error::BudgetNotFound
    );
    // Nothing unallocated is left after the fixture's allocation.
    assert_err_unchanged!(
        f,
        f.client().try_allocate(&f.finance, &f.budget_id, &1),
        Error::InsufficientUnallocated
    );
    f.client().deposit(&f.finance, &7);
    f.client().allocate(&f.finance, &f.budget_id, &7);
    assert_eq!(f.client().treasury().unallocated, 0);
    assert_eq!(f.budget().allocated, 1_007);
}

#[test]
fn deallocate_only_takes_available_money() {
    let f = Fixture::new();
    let po = f.approved(&[(10, 50)]);
    f.assert_budget(500, 500, 0);
    assert_err_unchanged!(
        f,
        f.client().try_deallocate(&f.finance, &f.budget_id, &501),
        Error::InsufficientBudget
    );
    assert_err_unchanged!(
        f,
        f.client().try_deallocate(&f.finance, &f.budget_id, &0),
        Error::InvalidAmount
    );
    assert_err_unchanged!(
        f,
        f.client().try_deallocate(&f.finance, &99, &1),
        Error::BudgetNotFound
    );
    f.client().deallocate(&f.finance, &f.budget_id, &500);
    f.assert_budget(0, 500, 0);
    assert_eq!(f.budget().allocated, 500);
    // The reserved order is untouched.
    assert_eq!(f.po(po).total, 500);
    f.check_invariants();
}

#[test]
fn inactive_budgets_refuse_new_orders_but_settle_old_ones() {
    let f = Fixture::new();
    let po = f.active(&[(10, 50)]);
    f.client()
        .set_budget_active(&f.finance, &f.budget_id, &false);
    assert!(!f.budget().active);
    assert_err!(
        f.client().try_submit_po(&f.requester, &f.canonical_input()),
        Error::BudgetInactive
    );
    // Delivery, payment and closing still work.
    f.deliver(po, &[10]);
    f.review(po, &[10]);
    f.assert_budget(500, 0, 500);
    // And money can still leave an inactive budget.
    f.client().deallocate(&f.finance, &f.budget_id, &500);
    f.assert_budget(0, 0, 500);
    f.client()
        .set_budget_active(&f.finance, &f.budget_id, &true);
    assert!(f.budget().active);
    assert_err!(
        f.client().try_set_budget_active(&f.finance, &99, &true),
        Error::BudgetNotFound
    );
}

#[test]
fn allocation_is_blocked_while_frozen_but_deallocation_is_not() {
    let f = Fixture::new();
    f.client().deposit(&f.finance, &10);
    f.client().set_frozen(&f.admin, &true);
    assert_err_unchanged!(
        f,
        f.client().try_allocate(&f.finance, &f.budget_id, &10),
        Error::Frozen
    );
    f.client().deallocate(&f.finance, &f.budget_id, &1_000);
    assert_eq!(f.client().treasury().unallocated, 1_010);
    f.client().create_budget(&f.finance, &f.hash(4));
}
