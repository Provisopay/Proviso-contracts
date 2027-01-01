//! Close and seller close. Task: C-14.

mod common;

use common::{Fixture, CONTEST_SECS, DEADLINE_SECS, INSPECTION_SECS};
use proviso_org::errors::Error;
use proviso_org::types::{DeliveryStatus, PoStatus};

#[test]
fn canonical_result_never_changes() {
    // Allocate 1,000; order 10 x 50; accept 8; close.
    let f = Fixture::new();
    let po = f.canonical_active();
    f.deliver(po, &[10]);
    f.review(po, &[8]);
    f.advance(DEADLINE_SECS);
    f.client().close_po(&f.finance, &po);
    f.assert_budget(600, 0, 400);
    assert_eq!(f.balance(&f.seller) - common::MINTED, 400);
    assert_eq!(f.po(po).status, PoStatus::Closed);
    f.check_invariants();
}

#[test]
fn finance_closes_only_after_the_deadline() {
    let f = Fixture::new();
    let po = f.canonical_active();
    assert_err_unchanged!(
        f,
        f.client().try_close_po(&f.finance, &po),
        Error::DeadlineNotPassed
    );
    f.advance(DEADLINE_SECS - 1);
    assert_err!(
        f.client().try_close_po(&f.finance, &po),
        Error::DeadlineNotPassed
    );
    f.advance(1);
    f.client().close_po(&f.finance, &po);
    f.assert_budget(1_000, 0, 0);
}

#[test]
fn close_wrong_callers_and_states() {
    let f = Fixture::new();
    let po = f.canonical_active();
    f.advance(DEADLINE_SECS);
    for caller in [&f.admin, &f.requester, &f.approver1, &f.receiver, &f.seller] {
        assert_err!(f.client().try_close_po(caller, &po), Error::NotAuthorized);
    }
    let approved = f.approved(&[(1, 50)]);
    assert_err!(
        f.client().try_close_po(&f.finance, &approved),
        Error::WrongPoStatus
    );
    f.client().close_po(&f.finance, &po);
    assert_err!(
        f.client().try_close_po(&f.finance, &po),
        Error::WrongPoStatus
    );
}

#[test]
fn close_waits_for_unresolved_deliveries() {
    let f = Fixture::new();
    let po = f.canonical_active();
    f.deliver(po, &[10]);
    f.advance(DEADLINE_SECS);
    // Submitted: unresolved.
    assert_err!(
        f.client().try_close_po(&f.finance, &po),
        Error::DeliveryUnresolved
    );
    f.review(po, &[8]);
    // Contestable with an open window: still unresolved.
    assert_err!(
        f.client().try_close_po(&f.finance, &po),
        Error::DeliveryUnresolved
    );
    f.advance(CONTEST_SECS - 1);
    assert_err!(
        f.client().try_close_po(&f.finance, &po),
        Error::DeliveryUnresolved
    );
    f.advance(1);
    // Window expired: closing marks the delivery Final.
    f.client().close_po(&f.finance, &po);
    assert_eq!(f.last_delivery_status(po), DeliveryStatus::Final);
    f.assert_budget(600, 0, 400);
}

#[test]
fn close_waits_for_an_escalated_delivery() {
    let f = Fixture::new();
    let po = f.canonical_active();
    f.deliver(po, &[10]);
    f.advance(INSPECTION_SECS);
    f.client().escalate(&f.seller, &po);
    f.advance(DEADLINE_SECS);
    assert_err!(
        f.client().try_close_po(&f.finance, &po),
        Error::DeliveryUnresolved
    );
    f.client()
        .resolve(&f.arbiter, &po, &f.quantities(&[3]), &f.hash(5));
    f.client().close_po(&f.finance, &po);
    f.assert_budget(850, 0, 150);
}

#[test]
fn seller_closes_any_time_and_open_delivery_ends_as_is() {
    let f = Fixture::new();
    let po = f.canonical_active();
    f.deliver(po, &[10]);
    f.review(po, &[4]);
    f.client().seller_close(&f.seller, &po);
    assert_eq!(f.po(po).status, PoStatus::Closed);
    assert_eq!(f.last_delivery_status(po), DeliveryStatus::Final);
    f.assert_budget(800, 0, 200);
    f.check_invariants();
}

#[test]
fn seller_close_ends_an_escalated_delivery_without_payment() {
    let f = Fixture::new();
    let po = f.canonical_active();
    f.deliver(po, &[10]);
    f.review(po, &[2]);
    f.client().escalate(&f.seller, &po);
    f.client().seller_close(&f.seller, &po);
    assert_eq!(f.last_delivery_status(po), DeliveryStatus::Final);
    f.assert_budget(900, 0, 100);
}

#[test]
fn seller_close_wrong_callers_and_states() {
    let f = Fixture::new();
    let approved = f.approved(&[(10, 50)]);
    assert_err!(
        f.client().try_seller_close(&f.seller, &approved),
        Error::WrongPoStatus
    );
    let po = f.canonical_active();
    for caller in [&f.admin, &f.finance, &f.requester, &f.receiver, &f.arbiter] {
        assert_err!(
            f.client().try_seller_close(caller, &po),
            Error::NotAuthorized
        );
    }
    f.client().seller_close(&f.seller, &po);
    assert_err!(
        f.client().try_seller_close(&f.seller, &po),
        Error::WrongPoStatus
    );
}

#[test]
fn full_acceptance_closes_by_itself() {
    let f = Fixture::new();
    let po = f.active(&[(2, 100), (3, 10)]);
    f.deliver(po, &[2, 1]);
    f.review(po, &[2, 1]);
    assert_eq!(f.po(po).status, PoStatus::Active);
    f.deliver(po, &[0, 2]);
    f.review(po, &[0, 2]);
    assert_eq!(f.po(po).status, PoStatus::Closed);
    f.assert_budget(770, 0, 230);
}

#[test]
fn closing_works_while_frozen() {
    let f = Fixture::new();
    let a = f.canonical_active();
    let b = f.active(&[(1, 50)]);
    f.client().set_frozen(&f.admin, &true);
    f.client().seller_close(&f.seller, &a);
    f.advance(DEADLINE_SECS);
    f.client().close_po(&f.finance, &b);
    f.assert_budget(1_000, 0, 0);
}
