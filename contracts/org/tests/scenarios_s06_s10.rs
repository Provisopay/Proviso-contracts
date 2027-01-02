//! Scenarios S06, S07, S08, S09, S10 from PRD.md appendix A, replayed from
//! `scenarios/scenarios.json` on the real contract. Task: C-16.

mod common;

use common::scenario;

#[test]
fn s06() {
    scenario::run("S06");
}

#[test]
fn s07() {
    scenario::run("S07");
}

#[test]
fn s08() {
    scenario::run("S08");
}

#[test]
fn s09() {
    scenario::run("S09");
}

#[test]
fn s10() {
    scenario::run("S10");
}

/// S08 leaves the first order Approved with 600 reserved and the second
/// Pending with both approvals still missing, because the failed final
/// approval was not recorded.
#[test]
fn s08_failed_approval_is_not_recorded() {
    use proviso_org::types::PoStatus;
    let f = scenario::run("S08");
    let second = f.po(2);
    assert_eq!(second.status, PoStatus::Pending);
    assert_eq!(second.approvals.len(), 1, "only the first approval stands");
    assert_eq!(f.po(1).total, 600);
}

/// In S10 the refused late delivery leaves no delivery behind.
#[test]
fn s10_refused_delivery_leaves_no_trace() {
    let f = scenario::run("S10");
    assert_eq!(f.po(1).delivery_count, 1);
}
