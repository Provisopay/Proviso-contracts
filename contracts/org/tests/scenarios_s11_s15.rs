//! Scenarios S11, S12, S13, S14, S15 from PRD.md appendix A, replayed from
//! `scenarios/scenarios.json` on the real contract. Task: C-16.

mod common;

use common::scenario;

#[test]
fn s11() {
    scenario::run("S11");
}

#[test]
fn s12() {
    scenario::run("S12");
}

#[test]
fn s13() {
    scenario::run("S13");
}

#[test]
fn s14() {
    scenario::run("S14");
}

#[test]
fn s15() {
    scenario::run("S15");
}

/// In S12 the failed review is undone completely: no delivery state, no
/// payment, no budget change. The retry pays the new payout account.
#[test]
fn s12_payment_reaches_the_new_payout_account() {
    let f = scenario::run("S12");
    assert_eq!(f.balance(&f.seller_payout), 500);
    assert_eq!(f.po(1).payout, f.seller_payout);
}

/// In S13 the refund lands after closing and does not reopen the order.
#[test]
fn s13_refund_after_close_keeps_it_closed() {
    use proviso_org::types::PoStatus;
    let f = scenario::run("S13");
    let po = f.po(1);
    assert_eq!(po.status, PoStatus::Closed);
    assert_eq!((po.paid, po.refunded), (500, 100));
    assert_eq!(f.client().treasury().custody, 600);
}
