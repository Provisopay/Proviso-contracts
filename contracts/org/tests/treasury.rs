//! Deposit, reconcile and two-person withdrawals. Task: C-07.

mod common;

use common::{Fixture, MINTED};
use proviso_org::errors::Error;
use proviso_org::types::role;
use soroban_sdk::testutils::Address as _;
use soroban_sdk::Address;

// --- Deposit ---------------------------------------------------------------

#[test]
fn anyone_can_deposit_and_custody_follows() {
    let f = Fixture::bare();
    f.client().deposit(&f.finance, &250);
    let t = f.client().treasury();
    assert_eq!((t.unallocated, t.custody), (250, 250));
    assert_eq!(f.balance(&f.contract), 250);
    assert_eq!(f.balance(&f.finance), MINTED - 250);
    // A non-member can deposit too.
    f.client().deposit(&f.seller, &1);
    assert_eq!(f.client().treasury().unallocated, 251);
    f.check_invariants();
}

#[test]
fn deposit_rejects_zero_negative_and_the_contract_itself() {
    let f = Fixture::bare();
    assert_err_unchanged!(
        f,
        f.client().try_deposit(&f.finance, &0),
        Error::InvalidAmount
    );
    assert_err_unchanged!(
        f,
        f.client().try_deposit(&f.finance, &-5),
        Error::InvalidAmount
    );
    assert_err_unchanged!(
        f,
        f.client().try_deposit(&f.contract, &5),
        Error::InvalidAddress
    );
}

#[test]
fn deposit_without_tokens_fails_and_changes_nothing() {
    let f = Fixture::bare();
    let poor = Address::generate(&f.env);
    let before = f.snapshot();
    let result = f.client().try_deposit(&poor, &5);
    assert!(common::is_host_error(&result), "the token transfer fails");
    assert_eq!(f.snapshot(), before);
}

#[test]
fn deposit_is_blocked_while_frozen() {
    let f = Fixture::new();
    f.client().set_frozen(&f.admin, &true);
    assert_err_unchanged!(f, f.client().try_deposit(&f.finance, &5), Error::Frozen);
}

// --- Reconcile -------------------------------------------------------------

#[test]
fn reconcile_credits_tokens_sent_directly() {
    let f = Fixture::new();
    f.token_client().transfer(&f.finance, &f.contract, &70);
    let before = f.client().treasury();
    assert_eq!(f.balance(&f.contract), before.custody + 70);
    assert_eq!(f.client().reconcile(), 70);
    let after = f.client().treasury();
    assert_eq!(after.unallocated, before.unallocated + 70);
    assert_eq!(after.custody, before.custody + 70);
    // A second call finds nothing.
    assert_eq!(f.client().reconcile(), 0);
    f.check_invariants();
}

#[test]
fn reconcile_never_lowers_custody() {
    let f = Fixture::new();
    // Only an issuer can pull tokens out: simulate a clawback.
    f.asset_client().clawback(&f.contract, &100);
    let before = f.client().treasury();
    assert_eq!(f.client().reconcile(), 0);
    assert_eq!(
        f.client().treasury(),
        before,
        "a deficit is reported, not hidden"
    );
}

// --- Withdrawal ------------------------------------------------------------

#[test]
fn finance_requests_and_a_different_admin_approves() {
    let f = Fixture::new();
    f.client().deposit(&f.finance, &300);
    let to = Address::generate(&f.env);
    let id = f.client().request_withdrawal(&f.finance, &to, &200);
    let w = f.client().withdrawal(&id);
    assert_eq!((w.id, w.amount, w.done), (1, 200, false));
    assert_eq!(w.requested_by, f.finance);
    assert_eq!(w.to, to);
    assert_eq!(
        f.client().treasury().unallocated,
        300,
        "request moves nothing"
    );

    f.client().approve_withdrawal(&f.admin, &id);
    assert!(f.client().withdrawal(&id).done);
    let t = f.client().treasury();
    assert_eq!(t.unallocated, 100);
    assert_eq!(f.balance(&to), 200);
    f.check_invariants();
}

#[test]
fn withdrawal_needs_two_different_people() {
    let f = Fixture::new();
    f.client().deposit(&f.finance, &300);
    let both = f.member(role::FINANCE | role::ADMIN);
    let to = Address::generate(&f.env);
    let id = f.client().request_withdrawal(&both, &to, &10);
    assert_err_unchanged!(
        f,
        f.client().try_approve_withdrawal(&both, &id),
        Error::RoleConflict
    );
    // Another Admin can.
    f.client().approve_withdrawal(&f.admin, &id);
    assert_eq!(f.balance(&to), 10);
}

#[test]
fn withdrawal_wrong_callers() {
    let f = Fixture::new();
    let to = Address::generate(&f.env);
    for caller in [&f.admin, &f.requester, &f.seller] {
        assert_err!(
            f.client().try_request_withdrawal(caller, &to, &10),
            Error::NotAuthorized
        );
    }
    let id = f.client().request_withdrawal(&f.finance, &to, &10);
    for caller in [&f.finance, &f.requester, &f.seller] {
        assert_err!(
            f.client().try_approve_withdrawal(caller, &id),
            Error::NotAuthorized
        );
    }
}

#[test]
fn withdrawal_validates_amount_target_and_state() {
    let f = Fixture::new();
    let to = Address::generate(&f.env);
    assert_err!(
        f.client().try_request_withdrawal(&f.finance, &to, &0),
        Error::InvalidAmount
    );
    assert_err!(
        f.client().try_request_withdrawal(&f.finance, &to, &-1),
        Error::InvalidAmount
    );
    assert_err!(
        f.client()
            .try_request_withdrawal(&f.finance, &f.contract, &1),
        Error::InvalidAddress
    );
    assert_err!(
        f.client().try_approve_withdrawal(&f.admin, &99),
        Error::WithdrawalNotFound
    );

    // Everything is allocated: nothing to withdraw.
    let id = f.client().request_withdrawal(&f.finance, &to, &1);
    assert_err_unchanged!(
        f,
        f.client().try_approve_withdrawal(&f.admin, &id),
        Error::InsufficientUnallocated
    );
    f.client().deposit(&f.finance, &1);
    f.client().approve_withdrawal(&f.admin, &id);
    assert_err_unchanged!(
        f,
        f.client().try_approve_withdrawal(&f.admin, &id),
        Error::WithdrawalDone
    );
}

#[test]
fn withdrawal_works_while_frozen() {
    let f = Fixture::new();
    f.client().deposit(&f.finance, &50);
    f.client().set_frozen(&f.admin, &true);
    let to = Address::generate(&f.env);
    let id = f.client().request_withdrawal(&f.finance, &to, &50);
    f.client().approve_withdrawal(&f.admin, &id);
    assert_eq!(f.balance(&to), 50);
    assert_eq!(f.client().treasury().unallocated, 0);
}

#[test]
fn withdrawal_ids_never_repeat() {
    let f = Fixture::new();
    let to = Address::generate(&f.env);
    let a = f.client().request_withdrawal(&f.finance, &to, &1);
    let b = f.client().request_withdrawal(&f.finance, &to, &1);
    assert_eq!((a, b), (1, 2));
}
