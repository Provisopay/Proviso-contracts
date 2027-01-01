//! Attack tests. Design: ARCHITECTURE.md section 9. Task: C-18.
//!
//! Ignored tests are placeholders. They fail if run, so they cannot pass by accident.

/// The same items cannot be paid twice.
#[test]
#[ignore = "C-18"]
fn double_payment() {
    todo!("C-18")
}

/// One approver counts once.
#[test]
#[ignore = "C-18"]
fn double_approval() {
    todo!("C-18")
}

/// Overflow fails safely.
#[test]
#[ignore = "C-18"]
fn amount_overflow() {
    todo!("C-18")
}

/// A failed transfer changes nothing.
#[test]
#[ignore = "C-18"]
fn missing_trustline() {
    todo!("C-18")
}

/// The seller must name the proposed arbiter.
#[test]
#[ignore = "C-18"]
fn swapped_arbiter_proposal() {
    todo!("C-18")
}

/// A removed member cannot act.
#[test]
#[ignore = "C-18"]
fn stale_role() {
    todo!("C-18")
}

/// No delivery after the deadline.
#[test]
#[ignore = "C-18"]
fn endless_deliveries() {
    todo!("C-18")
}

/// The contract cannot be a payout address.
#[test]
#[ignore = "C-18"]
fn contract_pays_itself() {
    todo!("C-18")
}
