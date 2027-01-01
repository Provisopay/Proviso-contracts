//! Review a delivery and pay accepted items through `pay_accepted()`.
//! Task: C-11.

mod common;

use common::{Fixture, CONTEST_SECS, INSPECTION_SECS, MINTED};
use proviso_org::errors::Error;
use proviso_org::types::{role, DeliveryStatus, PoStatus};

#[test]
fn eight_of_ten_pays_exactly_400() {
    let f = Fixture::new();
    let po = f.canonical_active();
    f.deliver(po, &[10]);
    f.review(po, &[8]);
    let d = f.client().delivery(&po, &1);
    assert_eq!(d.status, DeliveryStatus::Contestable);
    assert_eq!(d.accepted, f.quantities(&[8]));
    assert_eq!(d.review_hash, Some(f.hash(3)));
    assert_eq!(d.contest_ends_at, Some(f.now() + CONTEST_SECS));
    let p = f.po(po);
    assert_eq!(p.paid, 400);
    assert_eq!(p.lines.get(0).unwrap().accepted, 8);
    assert_eq!(p.status, PoStatus::Active);
    f.assert_budget(500, 100, 400);
    assert_eq!(f.balance(&f.seller) - MINTED, 400);
    assert_eq!(f.client().treasury().custody, 600);
    f.check_invariants();
}

#[test]
fn full_acceptance_is_final_and_closes_the_order() {
    let f = Fixture::new();
    let po = f.canonical_active();
    f.deliver(po, &[10]);
    f.review(po, &[10]);
    let d = f.client().delivery(&po, &1);
    assert_eq!(d.status, DeliveryStatus::Final);
    assert_eq!(d.contest_ends_at, None);
    assert_eq!(f.po(po).status, PoStatus::Closed);
    f.assert_budget(500, 0, 500);
}

#[test]
fn rejecting_everything_pays_nothing() {
    let f = Fixture::new();
    let po = f.canonical_active();
    f.deliver(po, &[10]);
    f.review(po, &[0]);
    assert_eq!(f.last_delivery_status(po), DeliveryStatus::Contestable);
    f.assert_budget(500, 500, 0);
    assert_eq!(f.balance(&f.seller), MINTED);
}

#[test]
fn multi_line_payment_sums_each_line() {
    let f = Fixture::new();
    let po = f.active(&[(10, 50), (4, 10), (1, 200)]);
    f.deliver(po, &[10, 4, 1]);
    f.review(po, &[3, 4, 0]);
    assert_eq!(f.po(po).paid, 190);
    f.assert_budget(260, 550, 190);
}

#[test]
fn only_the_assigned_receiver_with_the_role_reviews() {
    let f = Fixture::new();
    let po = f.canonical_active();
    f.deliver(po, &[10]);
    let other = f.member(role::RECEIVER);
    for caller in [
        &f.admin,
        &f.finance,
        &f.requester,
        &f.approver1,
        &f.seller,
        &f.arbiter,
        &other,
    ] {
        assert_err!(
            f.client()
                .try_review_delivery(caller, &po, &f.quantities(&[10]), &f.hash(1)),
            Error::NotAuthorized
        );
    }
    // The receiver lost the role.
    f.client().set_member(&f.admin, &f.receiver, &0);
    assert_err!(
        f.client()
            .try_review_delivery(&f.receiver, &po, &f.quantities(&[10]), &f.hash(1)),
        Error::NotAuthorized
    );
    f.client()
        .set_member(&f.admin, &f.receiver, &role::RECEIVER);
    f.review(po, &[10]);
}

#[test]
fn receiver_who_became_an_approver_of_the_order_cannot_review() {
    let f = Fixture::new();
    let po = f.submit(&[(10, 50)]);
    f.client().approve_po(&f.approver1, &po);
    // Give the receiver Approver and let them approve: refused by separation.
    f.client()
        .set_member(&f.admin, &f.receiver, &(role::RECEIVER | role::APPROVER));
    assert_err!(
        f.client().try_approve_po(&f.receiver, &po),
        Error::RoleConflict
    );
    f.client().approve_po(&f.approver2, &po);
    f.client().acknowledge_po(&f.seller, &po);
    f.deliver(po, &[10]);
    // Separation holds at review even with the extra role.
    f.review(po, &[10]);
}

#[test]
fn review_quantities_are_checked() {
    let f = Fixture::new();
    let po = f.active(&[(10, 50), (4, 10)]);
    f.deliver(po, &[5, 4]);
    let r = &f.receiver;
    let h = f.hash(1);
    assert_err!(
        f.client()
            .try_review_delivery(r, &po, &f.quantities(&[5]), &h),
        Error::InvalidQuantities
    );
    assert_err!(
        f.client()
            .try_review_delivery(r, &po, &f.quantities(&[6, 4]), &h),
        Error::InvalidQuantities
    );
    assert_err!(
        f.client()
            .try_review_delivery(r, &po, &f.quantities(&[5, 5]), &h),
        Error::InvalidQuantities
    );
    f.assert_budget(460, 540, 0);
    f.client()
        .review_delivery(r, &po, &f.quantities(&[5, 4]), &h);
    f.assert_budget(460, 250, 290);
}

#[test]
fn review_wrong_states() {
    let f = Fixture::new();
    let po = f.canonical_active();
    assert_err!(
        f.client()
            .try_review_delivery(&f.receiver, &po, &f.quantities(&[1]), &f.hash(1)),
        Error::DeliveryNotFound
    );
    f.deliver(po, &[10]);
    f.review(po, &[8]);
    assert_err!(
        f.client()
            .try_review_delivery(&f.receiver, &po, &f.quantities(&[9]), &f.hash(1)),
        Error::WrongDeliveryStatus
    );
}

#[test]
fn late_review_is_allowed_until_escalation() {
    let f = Fixture::new();
    let po = f.canonical_active();
    f.deliver(po, &[10]);
    f.advance(INSPECTION_SECS + 1);
    f.review(po, &[10]);
    f.assert_budget(500, 0, 500);

    let po2 = f.canonical_active();
    f.deliver(po2, &[10]);
    f.advance(INSPECTION_SECS);
    f.client().escalate(&f.seller, &po2);
    assert_err!(
        f.client()
            .try_review_delivery(&f.receiver, &po2, &f.quantities(&[10]), &f.hash(1)),
        Error::WrongDeliveryStatus
    );
}

#[test]
fn failed_transfer_reverts_the_whole_review() {
    let f = Fixture::new();
    let po = f.canonical_active();
    f.deliver(po, &[10]);
    f.asset_client().set_authorized(&f.seller, &false);
    let before = f.snapshot();
    let result = f
        .client()
        .try_review_delivery(&f.receiver, &po, &f.quantities(&[8]), &f.hash(1));
    assert!(common::is_host_error(&result));
    assert_eq!(f.snapshot(), before);
    assert_eq!(f.last_delivery_status(po), DeliveryStatus::Submitted);
    // Fix the account and retry.
    f.asset_client().set_authorized(&f.seller, &true);
    f.review(po, &[8]);
    f.assert_budget(500, 100, 400);
}

#[test]
fn review_emits_payment_and_review_events() {
    let f = Fixture::new();
    let po = f.canonical_active();
    f.deliver(po, &[10]);
    // The test host reports the events of the last call only:
    // payment_made and delivery_reviewed (the token's transfer event is its own).
    f.review(po, &[8]);
    assert_eq!(f.event_count(), 2);
    let po2 = f.canonical_active();
    f.deliver(po2, &[10]);
    assert_eq!(f.event_count(), 1);
    // No payment event when nothing is paid.
    f.review(po2, &[0]);
    assert_eq!(f.event_count(), 1);
    // Full acceptance also closes: delivery_reviewed, payment_made, po_closed.
    f.client().seller_close(&f.seller, &po);
    f.client().seller_close(&f.seller, &po2);
    let po3 = f.canonical_active();
    f.deliver(po3, &[10]);
    f.review(po3, &[10]);
    assert_eq!(f.event_count(), 3);
}
