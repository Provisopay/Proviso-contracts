//! Scenarios S01, S02, S03, S04, S05 from PRD.md appendix A, replayed from
//! `scenarios/scenarios.json` on the real contract. Task: C-16.

mod common;

use common::scenario;

#[test]
fn s01() {
    scenario::run("S01");
}

#[test]
fn s02() {
    scenario::run("S02");
}

#[test]
fn s03() {
    scenario::run("S03");
}

#[test]
fn s04() {
    scenario::run("S04");
}

#[test]
fn s05() {
    scenario::run("S05");
}

/// The file holds exactly the 15 scenarios of the PRD, in order.
#[test]
fn file_lists_all_fifteen() {
    let ids = scenario::ids();
    let expected: Vec<String> = (1..=15).map(|n| format!("S{n:02}")).collect();
    assert_eq!(ids, expected);
}

/// Two deliveries in S03 produce payments for delivery 1 and 2, and the
/// order closes by itself on the second review.
#[test]
fn s03_pays_each_delivery_separately() {
    let f = scenario::run("S03");
    let po = f.po(1);
    assert_eq!(po.delivery_count, 2);
    assert_eq!(f.client().delivery(&1, &1).accepted.get(0), Some(4));
    assert_eq!(f.client().delivery(&1, &2).accepted.get(0), Some(6));
    assert_eq!(po.paid, 500);
}
