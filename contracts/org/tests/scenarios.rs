//! Purchase scenarios from PRD.md appendix A. Task: C-16.
//!
//! Ignored tests are placeholders. They fail if run, so they cannot pass by accident.

/// All 10 accepted. Expect 500 / 0 / 500, Closed.
#[test]
#[ignore = "C-16"]
fn s01_all_10_accepted() {
    todo!("C-16")
}

/// 8 of 10 accepted, then closed after the deadline. Expect 600 / 0 / 400, Closed.
#[test]
#[ignore = "C-16"]
fn s02_8_of_10_accepted_then_closed_after_the_deadline() {
    todo!("C-16")
}

/// Two deliveries: 4, then 6. Expect 500 / 0 / 500, Closed.
#[test]
#[ignore = "C-16"]
fn s03_two_deliveries_4_then_6() {
    todo!("C-16")
}

/// All rejected, not contested, then closed. Expect 1000 / 0 / 0, Closed.
#[test]
#[ignore = "C-16"]
fn s04_all_rejected_not_contested_then_closed() {
    todo!("C-16")
}

/// 8 accepted, contested, arbiter decides 9, then closed. Expect 550 / 0 / 450, Closed.
#[test]
#[ignore = "C-16"]
fn s05_8_accepted_contested_arbiter_decides_9_then_closed() {
    todo!("C-16")
}

/// Receiver silent, escalated, arbiter decides 10. Expect 500 / 0 / 500, Closed.
#[test]
#[ignore = "C-16"]
fn s06_receiver_silent_escalated_arbiter_decides_10() {
    todo!("C-16")
}

/// Order for 1,200 exceeds the budget. Expect 1000 / 0 / 0, Pending.
#[test]
#[ignore = "C-16"]
fn s07_order_for_1200_exceeds_the_budget() {
    todo!("C-16")
}

/// Orders for 600 and 500 compete. Expect 400 / 600 / 0, Approved.
#[test]
#[ignore = "C-16"]
fn s08_orders_for_600_and_500_compete() {
    todo!("C-16")
}

/// Seller declines. Expect 1000 / 0 / 0, Cancelled.
#[test]
#[ignore = "C-16"]
fn s09_seller_declines() {
    todo!("C-16")
}

/// Late delivery refused, deadline extended, 10 accepted. Expect 500 / 0 / 500, Closed.
#[test]
#[ignore = "C-16"]
fn s10_late_delivery_refused_deadline_extended_10_accepted() {
    todo!("C-16")
}

/// Seller stops after 4 accepted. Expect 800 / 0 / 200, Closed.
#[test]
#[ignore = "C-16"]
fn s11_seller_stops_after_4_accepted() {
    todo!("C-16")
}

/// Payout cannot receive USDC, then fixed, 10 accepted. Expect 500 / 0 / 500, Closed.
#[test]
#[ignore = "C-16"]
fn s12_payout_cannot_receive_usdc_then_fixed_10_accepted() {
    todo!("C-16")
}

/// All accepted, then 100 refunded. Expect 600 / 0 / 400, Closed.
#[test]
#[ignore = "C-16"]
fn s13_all_accepted_then_100_refunded() {
    todo!("C-16")
}

/// Requester tries to approve own order. Expect 1000 / 0 / 0, Pending.
#[test]
#[ignore = "C-16"]
fn s14_requester_tries_to_approve_own_order() {
    todo!("C-16")
}

/// Fake delivery after the deadline refused, then closed. Expect 1000 / 0 / 0, Closed.
#[test]
#[ignore = "C-16"]
fn s15_fake_delivery_after_the_deadline_refused_then_closed() {
    todo!("C-16")
}
