//! Cancel, decline and acknowledge. Task: C-10.

mod common;

use common::{Fixture, DEADLINE_SECS};
use proviso_org::errors::Error;
use proviso_org::types::{role, PoStatus};

#[test]
fn requester_cancels_pending_order() {
    let f = Fixture::new();
    let po = f.submit(&[(10, 50)]);
    f.client().cancel_po(&f.requester, &po);
    assert_eq!(f.po(po).status, PoStatus::Cancelled);
    f.assert_budget(1_000, 0, 0);
}

#[test]
fn cancelling_an_approved_order_releases_the_reserve() {
    let f = Fixture::new();
    let po = f.approved(&[(10, 50)]);
    f.assert_budget(500, 500, 0);
    f.client().cancel_po(&f.finance, &po);
    assert_eq!(f.po(po).status, PoStatus::Cancelled);
    f.assert_budget(1_000, 0, 0);
    f.check_invariants();
}

#[test]
fn only_own_requester_or_finance_cancel() {
    let f = Fixture::new();
    let po = f.submit(&[(10, 50)]);
    let other_requester = f.member(role::REQUESTER);
    for caller in [
        &f.admin,
        &f.approver1,
        &f.receiver,
        &f.seller,
        &other_requester,
    ] {
        assert_err!(f.client().try_cancel_po(caller, &po), Error::NotAuthorized);
    }
    // The requester who lost the role cannot cancel either.
    f.client().set_member(&f.admin, &f.requester, &0);
    assert_err!(
        f.client().try_cancel_po(&f.requester, &po),
        Error::NotAuthorized
    );
    f.client().cancel_po(&f.finance, &po);
}

#[test]
fn cancel_wrong_states() {
    let f = Fixture::new();
    let po = f.active(&[(10, 50)]);
    assert_err!(
        f.client().try_cancel_po(&f.finance, &po),
        Error::WrongPoStatus
    );
    assert_err!(
        f.client().try_cancel_po(&f.requester, &po),
        Error::WrongPoStatus
    );
    assert_err!(f.client().try_cancel_po(&f.finance, &99), Error::PoNotFound);
    f.assert_budget(500, 500, 0);
}

#[test]
fn seller_declines_an_approved_order() {
    let f = Fixture::new();
    let po = f.approved(&[(10, 50)]);
    assert_err!(
        f.client().try_decline_po(&f.arbiter, &po),
        Error::NotAuthorized
    );
    assert_err!(
        f.client().try_decline_po(&f.requester, &po),
        Error::NotAuthorized
    );
    f.client().decline_po(&f.seller, &po);
    assert_eq!(f.po(po).status, PoStatus::Cancelled);
    f.assert_budget(1_000, 0, 0);
}

#[test]
fn seller_cannot_decline_pending_or_active() {
    let f = Fixture::new();
    let pending = f.submit(&[(10, 50)]);
    assert_err!(
        f.client().try_decline_po(&f.seller, &pending),
        Error::WrongPoStatus
    );
    let active = f.active(&[(10, 50)]);
    assert_err!(
        f.client().try_decline_po(&f.seller, &active),
        Error::WrongPoStatus
    );
}

#[test]
fn seller_acknowledges_before_the_deadline() {
    let f = Fixture::new();
    let po = f.approved(&[(10, 50)]);
    assert_err!(
        f.client().try_acknowledge_po(&f.arbiter, &po),
        Error::NotAuthorized
    );
    f.client().acknowledge_po(&f.seller, &po);
    assert_eq!(f.po(po).status, PoStatus::Active);
    assert_err!(
        f.client().try_acknowledge_po(&f.seller, &po),
        Error::WrongPoStatus
    );
    f.assert_budget(500, 500, 0);
}

#[test]
fn late_acknowledgement_fails() {
    let f = Fixture::new();
    let po = f.approved(&[(10, 50)]);
    f.advance(DEADLINE_SECS);
    assert_err_unchanged!(
        f,
        f.client().try_acknowledge_po(&f.seller, &po),
        Error::DeadlinePassed
    );
    // Finance can still cancel and get the money back.
    f.client().cancel_po(&f.finance, &po);
    f.assert_budget(1_000, 0, 0);
}

#[test]
fn acknowledgement_rechecks_outside_parties() {
    let f = Fixture::new();
    let po = f.approved(&[(10, 50)]);
    f.client().set_member(&f.admin, &f.seller, &role::RECEIVER);
    assert_err!(
        f.client().try_acknowledge_po(&f.seller, &po),
        Error::RoleConflict
    );
    f.client().set_member(&f.admin, &f.seller, &0);
    f.client().set_member(&f.admin, &f.arbiter, &role::ADMIN);
    assert_err!(
        f.client().try_acknowledge_po(&f.seller, &po),
        Error::RoleConflict
    );
    f.client().set_member(&f.admin, &f.arbiter, &0);
    f.client().acknowledge_po(&f.seller, &po);
}

#[test]
fn cancel_decline_and_acknowledge_work_while_frozen() {
    let f = Fixture::new();
    let a = f.approved(&[(1, 50)]);
    let b = f.approved(&[(1, 50)]);
    let c = f.approved(&[(1, 50)]);
    f.client().set_frozen(&f.admin, &true);
    f.client().cancel_po(&f.finance, &a);
    f.client().decline_po(&f.seller, &b);
    f.client().acknowledge_po(&f.seller, &c);
    f.assert_budget(950, 50, 0);
}
