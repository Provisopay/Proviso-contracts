//! Replays `scenarios/scenarios.json` on the real contract. Task: C-16.
//!
//! Each step is one contract call by a named actor. A step with
//! `expectError` must fail with that error and change nothing. A step with
//! `transferFails` is valid but its token transfer fails, so the whole call
//! reverts. `at` moves time before the call and keeps it moved.

#![allow(dead_code)]

use super::json::{self, Json};
use super::{outcome, Fixture, DEADLINE_SECS, START};
use proviso_org::errors::Error;
use proviso_org::types::{role, PoStatus, DAY_SECS};
use soroban_sdk::{Address, Vec};

pub const SCENARIOS_JSON: &str = include_str!("../../../../scenarios/scenarios.json");

pub fn load() -> Json {
    json::parse(SCENARIOS_JSON)
}

pub fn scenario<'a>(doc: &'a Json, id: &str) -> &'a Json {
    doc.array_of("scenarios")
        .iter()
        .find(|s| s.str_of("id") == id)
        .unwrap_or_else(|| panic!("scenario {id} not in scenarios.json"))
}

pub fn error_by_name(name: &str) -> Error {
    match name {
        "NotAuthorized" => Error::NotAuthorized,
        "RoleConflict" => Error::RoleConflict,
        "LastAdmin" => Error::LastAdmin,
        "InvalidRoles" => Error::InvalidRoles,
        "NotInitialized" => Error::NotInitialized,
        "InvalidAmount" => Error::InvalidAmount,
        "InvalidLines" => Error::InvalidLines,
        "InvalidTime" => Error::InvalidTime,
        "InvalidTiers" => Error::InvalidTiers,
        "InvalidWindow" => Error::InvalidWindow,
        "InvalidAddress" => Error::InvalidAddress,
        "Overflow" => Error::Overflow,
        "BudgetNotFound" => Error::BudgetNotFound,
        "BudgetInactive" => Error::BudgetInactive,
        "InsufficientBudget" => Error::InsufficientBudget,
        "InsufficientUnallocated" => Error::InsufficientUnallocated,
        "WithdrawalNotFound" => Error::WithdrawalNotFound,
        "WithdrawalDone" => Error::WithdrawalDone,
        "Frozen" => Error::Frozen,
        "PoNotFound" => Error::PoNotFound,
        "WrongPoStatus" => Error::WrongPoStatus,
        "ApprovalExpired" => Error::ApprovalExpired,
        "AlreadyApproved" => Error::AlreadyApproved,
        "AboveTopTier" => Error::AboveTopTier,
        "DeadlinePassed" => Error::DeadlinePassed,
        "DeadlineNotPassed" => Error::DeadlineNotPassed,
        "RefundTooLarge" => Error::RefundTooLarge,
        "DeliveryNotFound" => Error::DeliveryNotFound,
        "WrongDeliveryStatus" => Error::WrongDeliveryStatus,
        "DeliveryUnresolved" => Error::DeliveryUnresolved,
        "InvalidQuantities" => Error::InvalidQuantities,
        "InspectionStillOpen" => Error::InspectionStillOpen,
        "ContestWindowClosed" => Error::ContestWindowClosed,
        "ArbiterMismatch" => Error::ArbiterMismatch,
        other => panic!("unknown error name {other}"),
    }
}

fn status_by_name(name: &str) -> PoStatus {
    match name {
        "Pending" => PoStatus::Pending,
        "Approved" => PoStatus::Approved,
        "Active" => PoStatus::Active,
        "Closed" => PoStatus::Closed,
        "Rejected" => PoStatus::Rejected,
        "Cancelled" => PoStatus::Cancelled,
        other => panic!("unknown order status {other}"),
    }
}

fn role_by_name(name: &str) -> u32 {
    match name {
        "Admin" => role::ADMIN,
        "Finance" => role::FINANCE,
        "Requester" => role::REQUESTER,
        "Approver" => role::APPROVER,
        "Receiver" => role::RECEIVER,
        other => panic!("unknown role {other}"),
    }
}

fn actor(f: &Fixture, name: &str) -> Address {
    match name {
        "admin" => f.admin.clone(),
        "finance" => f.finance.clone(),
        "requester" => f.requester.clone(),
        "approver1" => f.approver1.clone(),
        "approver2" => f.approver2.clone(),
        "receiver" => f.receiver.clone(),
        "seller" => f.seller.clone(),
        "arbiter" => f.arbiter.clone(),
        "seller_payout" => f.seller_payout.clone(),
        other => panic!("unknown actor {other}"),
    }
}

fn quantities(f: &Fixture, value: &Json) -> Vec<u64> {
    let mut out = Vec::new(&f.env);
    for v in value.as_array().expect("quantity list") {
        out.push_back(u64::try_from(v.as_i128().expect("quantity")).expect("fits u64"));
    }
    out
}

fn lines(value: &Json) -> std::vec::Vec<(u64, i128)> {
    value
        .as_array()
        .expect("lines")
        .iter()
        .map(|line| {
            (
                u64::try_from(line.i128_of("quantity")).expect("fits u64"),
                line.i128_of("unitPrice"),
            )
        })
        .collect()
}

/// Move time to the end of the named window of the current order and its
/// latest delivery. Returns the target time.
fn window_end(f: &Fixture, po_id: u64, name: &str) -> u64 {
    let po = f.po(po_id);
    match name {
        "delivery_deadline" => po.delivery_deadline,
        "inspection_window" => {
            f.client()
                .delivery(&po_id, &po.delivery_count)
                .inspection_ends_at
        }
        "contest_window" => f
            .client()
            .delivery(&po_id, &po.delivery_count)
            .contest_ends_at
            .expect("contest window set"),
        other => panic!("unknown window {other}"),
    }
}

fn apply_at(f: &Fixture, po_id: u64, at: &Json) {
    if let Some(after) = at.get("after") {
        let names: std::vec::Vec<&str> = match after {
            Json::String(s) => vec![s.as_str()],
            Json::Array(items) => items.iter().map(|i| i.as_str().expect("window")).collect(),
            _ => panic!("bad after"),
        };
        let target = names
            .iter()
            .map(|n| window_end(f, po_id, n))
            .max()
            .expect("at least one");
        if target > f.now() {
            f.set_time(target);
        }
    }
    if let Some(before) = at.get("before") {
        assert_eq!(before.as_str(), Some("delivery_deadline"));
        assert!(
            f.now() < f.po(po_id).delivery_deadline,
            "step expects the deadline not to have passed"
        );
    }
}

/// Run one step. Returns the contract error when the call failed with one.
fn call(
    f: &Fixture,
    who: &Address,
    action: &str,
    args: &Json,
    default_lines: &[(u64, i128)],
) -> Result<(), Error> {
    let c = f.client();
    let po = || {
        args.get("po")
            .and_then(Json::as_i128)
            .map(|n| n as u64)
            .unwrap_or(1)
    };
    let hash = f.hash(7);
    match action {
        "submit_po" => {
            let owned;
            let lines: &[(u64, i128)] = match args.get("lines") {
                Some(v) => {
                    owned = lines(v);
                    &owned
                }
                None => default_lines,
            };
            outcome(c.try_submit_po(who, &f.po_input(lines))).map(|_| ())
        }
        "approve_po" => outcome(c.try_approve_po(who, &po())),
        "reject_po" => outcome(c.try_reject_po(who, &po())),
        "cancel_po" => outcome(c.try_cancel_po(who, &po())),
        "acknowledge_po" => outcome(c.try_acknowledge_po(who, &po())),
        "decline_po" => outcome(c.try_decline_po(who, &po())),
        "extend_deadline" => {
            let days = args.i128_of("deadlineDays") as u64;
            outcome(c.try_extend_deadline(who, &po(), &(f.now() + days * DAY_SECS)))
        }
        "set_payout" => outcome(c.try_set_payout(who, &po(), &actor(f, args.str_of("payout")))),
        "close_po" => outcome(c.try_close_po(who, &po())),
        "seller_close" => outcome(c.try_seller_close(who, &po())),
        "refund" => outcome(c.try_refund(who, &po(), &args.i128_of("amount"))),
        "submit_delivery" => {
            let claimed = quantities(f, args.get("claimed").expect("claimed"));
            outcome(c.try_submit_delivery(who, &po(), &claimed, &hash)).map(|_| ())
        }
        "review_delivery" => {
            let accepted = quantities(f, args.get("accepted").expect("accepted"));
            outcome(c.try_review_delivery(who, &po(), &accepted, &hash))
        }
        "escalate" => outcome(c.try_escalate(who, &po())),
        "resolve" => {
            let accepted = quantities(f, args.get("accepted").expect("accepted"));
            outcome(c.try_resolve(who, &po(), &accepted, &hash))
        }
        "raise_acceptance" => {
            let accepted = quantities(f, args.get("accepted").expect("accepted"));
            outcome(c.try_raise_acceptance(who, &po(), &accepted))
        }
        "drop_dispute" => outcome(c.try_drop_dispute(who, &po())),
        "set_member" => {
            let member = actor(f, args.str_of("member"));
            let roles = args
                .array_of("roles")
                .iter()
                .map(|r| role_by_name(r.as_str().expect("role")))
                .fold(0, |acc, r| acc | r);
            outcome(c.try_set_member(who, &member, &roles))
        }
        other => panic!("scenario action {other} is not supported by the runner"),
    }
}

/// One line of the trace: what the contract did at one step. The SDK mock is
/// compared against `scenarios/trace.json` step by step (S-12).
fn record(
    f: &Fixture,
    step: usize,
    po_id: u64,
    result: &str,
    seller_before: i128,
    payout_before: i128,
) -> String {
    let b = f.budget();
    let po = f.po(po_id);
    let delivery = if po.delivery_count > 0 {
        format!(
            "{{\"number\":{},\"status\":\"{:?}\"}}",
            po.delivery_count,
            f.last_delivery_status(po_id)
        )
    } else {
        "null".to_string()
    };
    let gain = f.balance(&f.seller) - seller_before + f.balance(&f.seller_payout) - payout_before;
    format!(
        "{{\"step\":{step},\"po\":{po_id},\"result\":\"{result}\",\"time\":{},\"available\":{},\"reserved\":{},\"spent\":{},\"orderStatus\":\"{:?}\",\"delivery\":{delivery},\"sellerGain\":{gain}}}",
        f.now() - START,
        b.available,
        b.reserved,
        b.spent,
        po.status
    )
}

/// Writes the trace when `PROVISO_TRACE_OUT` names a folder; otherwise compares
/// it with the committed `scenarios/trace.json` when that file exists.
fn check_trace(id: &str, records: &[String]) {
    let text = format!("[{}]", records.join(","));
    if let Ok(dir) = std::env::var("PROVISO_TRACE_OUT") {
        std::fs::write(format!("{dir}/{id}.json"), &text).expect("write trace");
        return;
    }
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../scenarios/trace.json");
    let Ok(committed) = std::fs::read_to_string(path) else {
        return;
    };
    let doc = json::parse(&committed);
    let recorded = doc
        .get(id)
        .unwrap_or_else(|| panic!("{id} is missing from scenarios/trace.json; regenerate it"));
    let mine = json::parse(&text);
    assert_eq!(
        &mine, recorded,
        "{id}: the contract no longer matches scenarios/trace.json; regenerate it with PROVISO_TRACE_OUT"
    );
}

/// Run a scenario end to end and check its expected result.
pub fn run(id: &str) -> Fixture {
    let doc = load();
    let start = doc.get("start").expect("start");
    assert_eq!(start.i128_of("allocated"), super::START_ALLOCATED);
    let tiers = start.array_of("tiers");
    assert_eq!(tiers.len(), 1, "the fixture has one tier");
    assert_eq!(tiers[0].i128_of("maxAmount"), super::TIER_MAX);
    assert_eq!(tiers[0].i128_of("approvals"), 2);
    let default_lines = lines(start.get("lines").expect("lines"));

    let f = Fixture::new();
    let seller_before = f.balance(&f.seller);
    let payout_before = f.balance(&f.seller_payout);
    let s = scenario(&doc, id);
    let mut records = std::vec::Vec::new();
    for (i, step) in s.array_of("steps").iter().enumerate() {
        let who = actor(&f, step.str_of("actor"));
        let action = step.str_of("action");
        let args = step.get("args").expect("args");
        let po_id = args
            .get("po")
            .and_then(Json::as_i128)
            .map(|n| n as u64)
            .unwrap_or(1);
        if let Some(at) = step.get("at") {
            apply_at(&f, po_id, at);
        }
        let label = format!("{id} step {} {} {action}", i + 1, step.str_of("actor"));
        let transfer_fails = step
            .get("transferFails")
            .and_then(Json::as_bool)
            .unwrap_or(false);
        if transfer_fails {
            // The payout account refuses the token. The call is otherwise valid.
            let payout = f.po(po_id).payout;
            f.asset_client().set_authorized(&payout, &false);
            let before = f.snapshot();
            let result = f.client().try_review_delivery(
                &who,
                &po_id,
                &quantities(&f, args.get("accepted").expect("accepted")),
                &f.hash(7),
            );
            assert!(
                super::is_host_error(&result),
                "{label}: expected the transfer to fail"
            );
            assert_eq!(
                f.snapshot(),
                before,
                "{label}: a failed transfer changed state"
            );
            f.asset_client().set_authorized(&payout, &true);
            f.check_invariants();
            records.push(record(
                &f,
                i + 1,
                po_id,
                "transfer-failed",
                seller_before,
                payout_before,
            ));
            continue;
        }
        match step
            .get("expectError")
            .map(|e| error_by_name(e.as_str().expect("error name")))
        {
            None => {
                let result = call(&f, &who, action, args, &default_lines);
                assert_eq!(result, Ok(()), "{label}: expected success");
                records.push(record(&f, i + 1, po_id, "ok", seller_before, payout_before));
            }
            Some(expected) => {
                let before = f.snapshot();
                let result = call(&f, &who, action, args, &default_lines);
                assert_eq!(result, Err(expected), "{label}: expected {expected:?}");
                assert_eq!(f.snapshot(), before, "{label}: a failed call changed state");
                let result = format!("error:{expected:?}");
                records.push(record(
                    &f,
                    i + 1,
                    po_id,
                    &result,
                    seller_before,
                    payout_before,
                ));
            }
        }
        f.check_invariants();
    }
    check_trace(id, &records);

    let expect = s.get("expect").expect("expect");
    f.assert_budget(
        expect.i128_of("available"),
        expect.i128_of("reserved"),
        expect.i128_of("spent"),
    );
    assert_eq!(
        f.po(1).status,
        status_by_name(expect.str_of("orderStatus")),
        "{id}: order status"
    );
    // Everything spent by the budget reached the seller's accounts, net of refunds.
    let seller_gain =
        f.balance(&f.seller) - seller_before + f.balance(&f.seller_payout) - payout_before;
    assert_eq!(seller_gain, expect.i128_of("spent"), "{id}: seller balance");
    f
}

/// Every scenario ID in the file, in order.
pub fn ids() -> std::vec::Vec<String> {
    load()
        .array_of("scenarios")
        .iter()
        .map(|s| s.str_of("id").to_string())
        .collect()
}

/// The deadline used by the fixture, for tests that reason about time.
pub const DEFAULT_DEADLINE_SECS: u64 = DEADLINE_SECS;
