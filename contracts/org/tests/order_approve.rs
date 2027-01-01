//! Approve, reject and reserve. Task: C-09.

mod common;

use common::{Fixture, APPROVAL_SECS};
use proviso_org::errors::Error;
use proviso_org::types::{role, PoStatus};

#[test]
fn final_approval_reserves_the_total() {
    let f = Fixture::new();
    let po = f.submit(&[(10, 50)]);
    f.client().approve_po(&f.approver1, &po);
    let p = f.po(po);
    assert_eq!(p.status, PoStatus::Pending);
    assert_eq!(p.approvals.len(), 1);
    f.assert_budget(1_000, 0, 0);

    f.client().approve_po(&f.approver2, &po);
    let p = f.po(po);
    assert_eq!(p.status, PoStatus::Approved);
    assert_eq!(p.approvals.len(), 2);
    f.assert_budget(500, 500, 0);
    f.check_invariants();
}

#[test]
fn one_approval_tier_reserves_at_once() {
    let f = Fixture::new();
    let tiers = soroban_sdk::vec![
        &f.env,
        proviso_org::types::Tier {
            max_amount: 2_000,
            approvals: 1
        }
    ];
    f.client().set_config(
        &f.admin,
        &tiers,
        &common::INSPECTION_SECS,
        &common::CONTEST_SECS,
    );
    let po = f.submit(&[(10, 50)]);
    f.client().approve_po(&f.approver1, &po);
    assert_eq!(f.po(po).status, PoStatus::Approved);
    f.assert_budget(500, 500, 0);
}

#[test]
fn wrong_callers_and_separation() {
    let f = Fixture::new();
    let po = f.submit(&[(10, 50)]);
    for caller in [&f.admin, &f.finance, &f.receiver, &f.seller, &f.arbiter] {
        assert_err!(f.client().try_approve_po(caller, &po), Error::NotAuthorized);
        assert_err!(f.client().try_reject_po(caller, &po), Error::NotAuthorized);
    }
    // The requester gains Approver: still cannot approve their own order.
    f.client()
        .set_member(&f.admin, &f.requester, &(role::REQUESTER | role::APPROVER));
    assert_err!(
        f.client().try_approve_po(&f.requester, &po),
        Error::RoleConflict
    );
    assert_err!(
        f.client().try_reject_po(&f.requester, &po),
        Error::RoleConflict
    );
    // The receiver gains Approver: cannot approve an order they receive.
    f.client()
        .set_member(&f.admin, &f.receiver, &(role::RECEIVER | role::APPROVER));
    assert_err!(
        f.client().try_approve_po(&f.receiver, &po),
        Error::RoleConflict
    );
    assert_eq!(f.po(po).approvals.len(), 0);
}

#[test]
fn double_approval_is_refused() {
    let f = Fixture::new();
    let po = f.submit(&[(10, 50)]);
    f.client().approve_po(&f.approver1, &po);
    assert_err_unchanged!(
        f,
        f.client().try_approve_po(&f.approver1, &po),
        Error::AlreadyApproved
    );
    assert_eq!(f.po(po).status, PoStatus::Pending);
}

#[test]
fn stale_approver_is_not_counted_but_kept() {
    let f = Fixture::new();
    let po = f.submit(&[(10, 50)]);
    f.client().approve_po(&f.approver1, &po);
    f.client().set_member(&f.admin, &f.approver1, &0);
    f.client().approve_po(&f.approver2, &po);
    let p = f.po(po);
    assert_eq!(p.status, PoStatus::Pending, "only one live approval");
    assert_eq!(p.approvals.len(), 2);
    // A third approver completes it.
    let third = f.member(role::APPROVER);
    f.client().approve_po(&third, &po);
    assert_eq!(f.po(po).status, PoStatus::Approved);
    f.assert_budget(500, 500, 0);
}

#[test]
fn role_given_back_counts_again() {
    let f = Fixture::new();
    let po = f.submit(&[(10, 50)]);
    f.client().approve_po(&f.approver1, &po);
    f.client().set_member(&f.admin, &f.approver1, &0);
    f.client()
        .set_member(&f.admin, &f.approver1, &role::APPROVER);
    assert_err!(
        f.client().try_approve_po(&f.approver1, &po),
        Error::AlreadyApproved
    );
    f.client().approve_po(&f.approver2, &po);
    assert_eq!(f.po(po).status, PoStatus::Approved);
}

#[test]
fn approval_expires() {
    let f = Fixture::new();
    let po = f.submit(&[(10, 50)]);
    f.client().approve_po(&f.approver1, &po);
    f.advance(APPROVAL_SECS);
    assert_err_unchanged!(
        f,
        f.client().try_approve_po(&f.approver2, &po),
        Error::ApprovalExpired
    );
    // Rejection and cancellation still work.
    f.client().reject_po(&f.approver2, &po);
    assert_eq!(f.po(po).status, PoStatus::Rejected);
}

#[test]
fn short_budget_fails_the_final_approval_and_records_nothing() {
    let f = Fixture::new();
    let po = f.submit(&[(10, 120)]);
    f.client().approve_po(&f.approver1, &po);
    assert_err_unchanged!(
        f,
        f.client().try_approve_po(&f.approver2, &po),
        Error::InsufficientBudget
    );
    let p = f.po(po);
    assert_eq!(p.status, PoStatus::Pending);
    assert_eq!(p.approvals.len(), 1, "the failed approval is not stored");
    // Funding the budget lets the same approver finish it.
    f.client().deposit(&f.finance, &200);
    f.client().allocate(&f.finance, &f.budget_id, &200);
    f.client().approve_po(&f.approver2, &po);
    f.assert_budget(0, 1_200, 0);
}

#[test]
fn exact_budget_is_enough() {
    let f = Fixture::new();
    let po = f.approved(&[(10, 100)]);
    f.assert_budget(0, 1_000, 0);
    assert_eq!(f.po(po).total, 1_000);
}

#[test]
fn inactive_budget_blocks_reservation() {
    let f = Fixture::new();
    let po = f.submit(&[(10, 50)]);
    f.client().approve_po(&f.approver1, &po);
    f.client()
        .set_budget_active(&f.finance, &f.budget_id, &false);
    assert_err_unchanged!(
        f,
        f.client().try_approve_po(&f.approver2, &po),
        Error::BudgetInactive
    );
}

#[test]
fn wrong_states() {
    let f = Fixture::new();
    let po = f.approved(&[(10, 50)]);
    let third = f.member(role::APPROVER);
    assert_err!(f.client().try_approve_po(&third, &po), Error::WrongPoStatus);
    assert_err!(f.client().try_reject_po(&third, &po), Error::WrongPoStatus);
    assert_err!(f.client().try_approve_po(&third, &99), Error::PoNotFound);
}

#[test]
fn reject_ends_a_pending_order() {
    let f = Fixture::new();
    let po = f.submit(&[(10, 50)]);
    f.client().approve_po(&f.approver1, &po);
    f.client().reject_po(&f.approver2, &po);
    assert_eq!(f.po(po).status, PoStatus::Rejected);
    f.assert_budget(1_000, 0, 0);
    assert_err!(
        f.client().try_approve_po(&f.approver2, &po),
        Error::WrongPoStatus
    );
    assert_err!(
        f.client().try_cancel_po(&f.requester, &po),
        Error::WrongPoStatus
    );
}

#[test]
fn approval_is_blocked_while_frozen() {
    let f = Fixture::new();
    let po = f.submit(&[(10, 50)]);
    f.client().set_frozen(&f.admin, &true);
    assert_err_unchanged!(
        f,
        f.client().try_approve_po(&f.approver1, &po),
        Error::Frozen
    );
    // Rejection is not new activity.
    f.client().reject_po(&f.approver1, &po);
}
