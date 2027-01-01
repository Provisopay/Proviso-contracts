//! Delivery attacks. Task: C-18. Design: ARCHITECTURE.md section 9.

mod common;

use common::{Fixture, CONTEST_SECS, DEADLINE_SECS, INSPECTION_SECS};
use proviso_org::errors::Error;
use proviso_org::types::{DeliveryStatus, PoStatus};
use soroban_sdk::Address;

#[test]
fn endless_late_deliveries_cannot_block_closing() {
    let f = Fixture::new();
    let po = f.canonical_active();
    f.advance(DEADLINE_SECS);
    let before = f.snapshot();
    for _ in 0..25 {
        assert_err!(
            f.client()
                .try_submit_delivery(&f.seller, &po, &f.quantities(&[1]), &f.hash(1)),
            Error::DeadlinePassed
        );
    }
    assert_eq!(f.snapshot(), before);
    assert_eq!(f.po(po).delivery_count, 0);
    f.client().close_po(&f.finance, &po);
    f.assert_budget(1_000, 0, 0);
}

#[test]
fn claiming_more_than_remains_across_deliveries() {
    let f = Fixture::new();
    let po = f.active(&[(10, 50), (5, 10)]);
    f.deliver(po, &[6, 5]);
    f.review(po, &[6, 5]);
    for claim in [[5, 0], [0, 1], [4, 1], [11, 0]] {
        assert_err!(
            f.client()
                .try_submit_delivery(&f.seller, &po, &f.quantities(&claim), &f.hash(1)),
            Error::InvalidQuantities
        );
    }
    f.deliver(po, &[4, 0]);
    f.review(po, &[4, 0]);
    assert_eq!(f.po(po).status, PoStatus::Closed);
    f.assert_budget(450, 0, 550);
}

#[test]
fn review_with_a_payout_that_cannot_receive_reverts() {
    let f = Fixture::new();
    let po = f.canonical_active();
    f.deliver(po, &[10]);
    // An account address with no trustline for the token.
    let no_trustline = Address::from_str(
        &f.env,
        "GA7QYNF7SOWQ3GLR2BGMZEHXAVIRZA4KVWLTJJFC7MGXUA74P7UJVSGZ",
    );
    f.client().set_payout(&f.seller, &po, &no_trustline);
    let before = f.snapshot();
    let result = f
        .client()
        .try_review_delivery(&f.receiver, &po, &f.quantities(&[8]), &f.hash(1));
    assert!(common::is_host_error(&result), "{result:?}");
    assert_eq!(f.snapshot(), before);
    assert_eq!(f.last_delivery_status(po), DeliveryStatus::Submitted);
    // Deauthorized contract balance: same outcome.
    f.client().set_payout(&f.seller, &po, &f.seller_payout);
    f.asset_client().set_authorized(&f.seller_payout, &false);
    let before = f.snapshot();
    let result = f
        .client()
        .try_review_delivery(&f.receiver, &po, &f.quantities(&[8]), &f.hash(1));
    assert!(common::is_host_error(&result));
    assert_eq!(f.snapshot(), before);
    // Nothing stops the buyer from closing after the deadline.
    f.advance(DEADLINE_SECS);
    f.review(po, &[0]);
    f.advance(CONTEST_SECS);
    f.client().close_po(&f.finance, &po);
    f.assert_budget(1_000, 0, 0);
}

#[test]
fn escalating_early_and_contesting_late_fail() {
    let f = Fixture::new();
    let po = f.canonical_active();
    f.deliver(po, &[10]);
    for _ in 0..5 {
        assert_err_unchanged!(
            f,
            f.client().try_escalate(&f.seller, &po),
            Error::InspectionStillOpen
        );
        f.advance(DAY);
    }
    f.review(po, &[8]);
    f.advance(CONTEST_SECS);
    assert_err_unchanged!(
        f,
        f.client().try_escalate(&f.seller, &po),
        Error::ContestWindowClosed
    );
    // The expired contestable delivery counts as Final: a new one can follow.
    f.deliver(po, &[2]);
    assert_eq!(f.client().delivery(&po, &1).status, DeliveryStatus::Final);
}

const DAY: u64 = proviso_org::types::DAY_SECS;

#[test]
fn exact_window_edges() {
    let f = Fixture::new();
    let po = f.canonical_active();
    f.deliver(po, &[10]);
    let d = f.client().delivery(&po, &1);
    // One second before the inspection window ends: too early.
    f.set_time(d.inspection_ends_at - 1);
    assert_err!(
        f.client().try_escalate(&f.seller, &po),
        Error::InspectionStillOpen
    );
    // Exactly at the end: allowed.
    f.set_time(d.inspection_ends_at);
    f.client().escalate(&f.seller, &po);
    f.client().drop_dispute(&f.seller, &po);
}

#[test]
fn contest_window_last_second_and_first_second_after() {
    let contested = |at_end: bool| {
        let f = Fixture::new();
        let po = f.canonical_active();
        f.deliver(po, &[10]);
        f.review(po, &[1]);
        let ends = f.client().delivery(&po, &1).contest_ends_at.unwrap();
        f.set_time(if at_end { ends } else { ends - 1 });
        (f, po)
    };
    let (f, po) = contested(false);
    f.client().escalate(&f.seller, &po);
    assert_eq!(f.last_delivery_status(po), DeliveryStatus::Escalated);
    let (f, po) = contested(true);
    assert_err!(
        f.client().try_escalate(&f.seller, &po),
        Error::ContestWindowClosed
    );
}

#[test]
fn deadline_edge_for_delivery_and_close() {
    let f = Fixture::new();
    let po = f.canonical_active();
    let deadline = f.po(po).delivery_deadline;
    f.set_time(deadline - 1);
    assert_err!(
        f.client().try_close_po(&f.finance, &po),
        Error::DeadlineNotPassed
    );
    f.deliver(po, &[1]);
    f.review(po, &[1]);
    f.set_time(deadline);
    assert_err!(
        f.client()
            .try_submit_delivery(&f.seller, &po, &f.quantities(&[1]), &f.hash(1)),
        Error::DeadlinePassed
    );
    f.client().close_po(&f.finance, &po);
}

#[test]
fn seller_closing_during_a_dispute_forfeits_the_claim() {
    let f = Fixture::new();
    let po = f.canonical_active();
    f.deliver(po, &[10]);
    f.review(po, &[3]);
    f.client().escalate(&f.seller, &po);
    f.client().seller_close(&f.seller, &po);
    assert_eq!(f.last_delivery_status(po), DeliveryStatus::Final);
    f.assert_budget(850, 0, 150);
    // The arbiter can no longer award anything.
    assert_err!(
        f.client()
            .try_resolve(&f.arbiter, &po, &f.quantities(&[10]), &f.hash(1)),
        Error::WrongPoStatus
    );
}

#[test]
fn finance_cannot_close_during_a_dispute() {
    let f = Fixture::new();
    let po = f.canonical_active();
    f.deliver(po, &[10]);
    f.advance(INSPECTION_SECS);
    f.client().escalate(&f.seller, &po);
    f.advance(DEADLINE_SECS);
    assert_err_unchanged!(
        f,
        f.client().try_close_po(&f.finance, &po),
        Error::DeliveryUnresolved
    );
    assert_err_unchanged!(
        f,
        f.client().try_cancel_po(&f.finance, &po),
        Error::WrongPoStatus
    );
}

#[test]
fn a_rejected_delivery_cannot_be_reviewed_again_to_pay() {
    let f = Fixture::new();
    let po = f.canonical_active();
    f.deliver(po, &[10]);
    f.review(po, &[0]);
    assert_err_unchanged!(
        f,
        f.client()
            .try_review_delivery(&f.receiver, &po, &f.quantities(&[10]), &f.hash(1)),
        Error::WrongDeliveryStatus
    );
}
