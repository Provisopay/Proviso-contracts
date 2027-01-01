//! Extend the deadline, change the payout, replace the receiver. Tasks:
//! C-10, C-13.

mod common;

use common::{Fixture, DEADLINE_SECS};
use proviso_org::errors::Error;
use proviso_org::types::{role, DAY_SECS};
use soroban_sdk::testutils::Address as _;
use soroban_sdk::Address;

// --- Deadline --------------------------------------------------------------

#[test]
fn finance_extends_the_deadline_later_only() {
    let f = Fixture::new();
    let po = f.active(&[(10, 50)]);
    let old = f.po(po).delivery_deadline;
    assert_err!(
        f.client().try_extend_deadline(&f.finance, &po, &old),
        Error::InvalidTime
    );
    assert_err!(
        f.client().try_extend_deadline(&f.finance, &po, &(old - 1)),
        Error::InvalidTime
    );
    f.client().extend_deadline(&f.finance, &po, &(old + 1));
    assert_eq!(f.po(po).delivery_deadline, old + 1);
    // At most a year from now.
    let latest = f.now() + 365 * DAY_SECS;
    assert_err!(
        f.client()
            .try_extend_deadline(&f.finance, &po, &(latest + 1)),
        Error::InvalidTime
    );
    f.client().extend_deadline(&f.finance, &po, &latest);
    assert_eq!(f.po(po).delivery_deadline, latest);
}

#[test]
fn extension_after_the_deadline_reopens_delivery() {
    let f = Fixture::new();
    let po = f.active(&[(10, 50)]);
    f.advance(DEADLINE_SECS);
    assert_err!(
        f.client()
            .try_submit_delivery(&f.seller, &po, &f.quantities(&[10]), &f.hash(1)),
        Error::DeadlinePassed
    );
    f.client()
        .extend_deadline(&f.finance, &po, &(f.now() + DAY_SECS));
    f.deliver(po, &[10]);
}

#[test]
fn extend_deadline_wrong_callers_and_states() {
    let f = Fixture::new();
    let po = f.active(&[(10, 50)]);
    let later = f.now() + 60 * DAY_SECS;
    for caller in [&f.admin, &f.requester, &f.approver1, &f.receiver, &f.seller] {
        assert_err!(
            f.client().try_extend_deadline(caller, &po, &later),
            Error::NotAuthorized
        );
    }
    let pending = f.submit(&[(10, 50)]);
    assert_err!(
        f.client().try_extend_deadline(&f.finance, &pending, &later),
        Error::WrongPoStatus
    );
    let approved = f.approved(&[(1, 50)]);
    f.client().extend_deadline(&f.finance, &approved, &later);
    f.client().seller_close(&f.seller, &po);
    assert_err!(
        f.client().try_extend_deadline(&f.finance, &po, &later),
        Error::WrongPoStatus
    );
}

// --- Payout ----------------------------------------------------------------

#[test]
fn seller_changes_the_payout_account() {
    let f = Fixture::new();
    let po = f.active(&[(10, 50)]);
    let payout = Address::generate(&f.env);
    for caller in [&f.admin, &f.finance, &f.arbiter, &f.receiver] {
        assert_err!(
            f.client().try_set_payout(caller, &po, &payout),
            Error::NotAuthorized
        );
    }
    assert_err!(
        f.client().try_set_payout(&f.seller, &po, &f.contract),
        Error::InvalidAddress
    );
    f.client().set_payout(&f.seller, &po, &payout);
    assert_eq!(f.po(po).payout, payout);
    f.deliver(po, &[10]);
    f.review(po, &[10]);
    assert_eq!(f.balance(&payout), 500);
    assert_eq!(
        f.balance(&f.seller),
        common::MINTED,
        "seller's own balance unchanged"
    );
    assert_err!(
        f.client().try_set_payout(&f.seller, &po, &f.seller),
        Error::WrongPoStatus
    );
}

#[test]
fn payout_can_be_a_member_or_the_arbiter_but_refunds_come_from_the_seller() {
    // A payout address is only where money goes; it carries no rights.
    let f = Fixture::new();
    let po = f.active(&[(10, 50)]);
    f.client().set_payout(&f.seller, &po, &f.arbiter);
    f.deliver(po, &[10]);
    f.review(po, &[10]);
    assert_eq!(f.balance(&f.arbiter), 500);
    assert_err!(
        f.client().try_refund(&f.arbiter, &po, &1),
        Error::NotAuthorized
    );
}

// --- Receiver --------------------------------------------------------------

#[test]
fn admin_reassigns_the_receiver_with_separation_rechecked() {
    let f = Fixture::new();
    let po = f.active(&[(10, 50)]);
    let fresh = f.member(role::RECEIVER);
    for caller in [&f.finance, &f.requester, &f.receiver, &f.seller] {
        assert_err!(
            f.client().try_reassign_receiver(caller, &po, &fresh),
            Error::NotAuthorized
        );
    }
    // Not a Receiver.
    assert_err!(
        f.client().try_reassign_receiver(&f.admin, &po, &f.finance),
        Error::NotAuthorized
    );
    // The requester with the Receiver role.
    f.client()
        .set_member(&f.admin, &f.requester, &(role::REQUESTER | role::RECEIVER));
    assert_err!(
        f.client()
            .try_reassign_receiver(&f.admin, &po, &f.requester),
        Error::RoleConflict
    );
    // An approver with the Receiver role.
    f.client()
        .set_member(&f.admin, &f.approver1, &(role::APPROVER | role::RECEIVER));
    assert_err!(
        f.client()
            .try_reassign_receiver(&f.admin, &po, &f.approver1),
        Error::RoleConflict
    );

    f.client().reassign_receiver(&f.admin, &po, &fresh);
    assert_eq!(f.po(po).receiver, fresh);
    f.deliver(po, &[10]);
    assert_err!(
        f.client()
            .try_review_delivery(&f.receiver, &po, &f.quantities(&[10]), &f.hash(1)),
        Error::NotAuthorized
    );
    f.client()
        .review_delivery(&fresh, &po, &f.quantities(&[10]), &f.hash(1));
    f.assert_budget(500, 0, 500);
}

#[test]
fn reassign_receiver_on_closed_order_fails() {
    let f = Fixture::new();
    let po = f.active(&[(10, 50)]);
    f.client().seller_close(&f.seller, &po);
    let fresh = f.member(role::RECEIVER);
    assert_err!(
        f.client().try_reassign_receiver(&f.admin, &po, &fresh),
        Error::WrongPoStatus
    );
    assert_err!(
        f.client().try_reassign_receiver(&f.admin, &99, &fresh),
        Error::PoNotFound
    );
}

/// After the deadline, an extension must reach the future, or delivery
/// stays blocked while the event says otherwise.
#[test]
fn extension_must_be_in_the_future() {
    let f = Fixture::new();
    let po = f.active(&[(10, 50)]);
    let old = f.po(po).delivery_deadline;
    f.advance(DEADLINE_SECS + 10);
    assert_err!(
        f.client().try_extend_deadline(&f.finance, &po, &(old + 5)),
        Error::InvalidTime
    );
    assert_err!(
        f.client().try_extend_deadline(&f.finance, &po, &f.now()),
        Error::InvalidTime
    );
    f.client().extend_deadline(&f.finance, &po, &(f.now() + 1));
    f.deliver(po, &[1]);
}
