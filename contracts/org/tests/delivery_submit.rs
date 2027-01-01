//! Submit a delivery. Task: C-11.

mod common;

use common::{Fixture, CONTEST_SECS, DEADLINE_SECS, INSPECTION_SECS};
use proviso_org::errors::Error;
use proviso_org::types::DeliveryStatus;

#[test]
fn seller_submits_a_delivery() {
    let f = Fixture::new();
    let po = f.active(&[(10, 50), (4, 10)]);
    let n = f
        .client()
        .submit_delivery(&f.seller, &po, &f.quantities(&[3, 4]), &f.hash(2));
    assert_eq!(n, 1);
    let d = f.client().delivery(&po, &n);
    assert_eq!(d.status, DeliveryStatus::Submitted);
    assert_eq!(d.claimed, f.quantities(&[3, 4]));
    assert_eq!(d.accepted, f.quantities(&[0, 0]));
    assert_eq!(d.evidence_hash, f.hash(2));
    assert_eq!(d.review_hash, None);
    assert_eq!(d.inspection_ends_at, f.now() + INSPECTION_SECS);
    assert_eq!(d.contest_ends_at, None);
    assert_eq!(f.po(po).delivery_count, 1);
    f.assert_budget(460, 540, 0);
}

#[test]
fn wrong_callers_and_states() {
    let f = Fixture::new();
    let approved = f.approved(&[(10, 50)]);
    assert_err!(
        f.client()
            .try_submit_delivery(&f.seller, &approved, &f.quantities(&[1]), &f.hash(1)),
        Error::WrongPoStatus
    );
    let po = f.canonical_active();
    for caller in [&f.admin, &f.finance, &f.requester, &f.receiver, &f.arbiter] {
        assert_err!(
            f.client()
                .try_submit_delivery(caller, &po, &f.quantities(&[1]), &f.hash(1)),
            Error::NotAuthorized
        );
    }
    assert_err!(
        f.client()
            .try_submit_delivery(&f.seller, &99, &f.quantities(&[1]), &f.hash(1)),
        Error::PoNotFound
    );
}

#[test]
fn quantities_are_checked() {
    let f = Fixture::new();
    let po = f.active(&[(10, 50), (4, 10)]);
    let s = &f.seller;
    let h = f.hash(1);
    assert_err!(
        f.client()
            .try_submit_delivery(s, &po, &f.quantities(&[1]), &h),
        Error::InvalidQuantities
    );
    assert_err!(
        f.client()
            .try_submit_delivery(s, &po, &f.quantities(&[1, 1, 1]), &h),
        Error::InvalidQuantities
    );
    assert_err!(
        f.client()
            .try_submit_delivery(s, &po, &f.quantities(&[0, 0]), &h),
        Error::InvalidQuantities
    );
    assert_err!(
        f.client()
            .try_submit_delivery(s, &po, &f.quantities(&[11, 0]), &h),
        Error::InvalidQuantities
    );
    assert_err!(
        f.client()
            .try_submit_delivery(s, &po, &f.quantities(&[0, 5]), &h),
        Error::InvalidQuantities
    );
    // Exactly the remaining quantity is fine.
    f.client()
        .submit_delivery(s, &po, &f.quantities(&[10, 4]), &h);
}

#[test]
fn claims_cannot_exceed_what_remains_across_deliveries() {
    let f = Fixture::new();
    let po = f.canonical_active();
    f.deliver(po, &[6]);
    f.review(po, &[6]);
    assert_err!(
        f.client()
            .try_submit_delivery(&f.seller, &po, &f.quantities(&[5]), &f.hash(1)),
        Error::InvalidQuantities
    );
    f.deliver(po, &[4]);
    // Rejected items can be claimed again.
    f.review(po, &[1]);
    f.advance(CONTEST_SECS);
    let n = f.deliver(po, &[3]);
    assert_eq!(n, 3);
}

#[test]
fn no_delivery_after_the_deadline() {
    let f = Fixture::new();
    let po = f.canonical_active();
    f.advance(DEADLINE_SECS - 1);
    f.deliver(po, &[1]);
    f.review(po, &[1]);
    f.advance(1);
    assert_err_unchanged!(
        f,
        f.client()
            .try_submit_delivery(&f.seller, &po, &f.quantities(&[1]), &f.hash(1)),
        Error::DeadlinePassed
    );
    assert_eq!(f.po(po).delivery_count, 1);
}

#[test]
fn one_unresolved_delivery_at_a_time() {
    let f = Fixture::new();
    let po = f.canonical_active();
    f.deliver(po, &[2]);
    assert_err!(
        f.client()
            .try_submit_delivery(&f.seller, &po, &f.quantities(&[2]), &f.hash(1)),
        Error::DeliveryUnresolved
    );
    f.advance(INSPECTION_SECS);
    f.client().escalate(&f.seller, &po);
    assert_err!(
        f.client()
            .try_submit_delivery(&f.seller, &po, &f.quantities(&[2]), &f.hash(1)),
        Error::DeliveryUnresolved
    );
    f.client().drop_dispute(&f.seller, &po);
    f.deliver(po, &[2]);
}

#[test]
fn submitting_waives_an_open_contest() {
    let f = Fixture::new();
    let po = f.canonical_active();
    f.deliver(po, &[5]);
    f.review(po, &[3]);
    assert_eq!(f.last_delivery_status(po), DeliveryStatus::Contestable);
    f.deliver(po, &[2]);
    assert_eq!(f.client().delivery(&po, &1).status, DeliveryStatus::Final);
    assert_err!(
        f.client().try_escalate(&f.seller, &po),
        Error::InspectionStillOpen
    );
}

#[test]
fn delivery_works_while_frozen() {
    let f = Fixture::new();
    let po = f.canonical_active();
    f.client().set_frozen(&f.admin, &true);
    f.deliver(po, &[10]);
    f.review(po, &[10]);
    f.assert_budget(500, 0, 500);
}
