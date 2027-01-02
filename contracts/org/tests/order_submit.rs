//! Submit an order. Task: C-09.

mod common;

use common::{Fixture, APPROVAL_SECS, DEADLINE_SECS};
use proviso_org::errors::Error;
use proviso_org::types::{role, PoStatus, DAY_SECS};
use soroban_sdk::testutils::Address as _;
use soroban_sdk::Address;

#[test]
fn requester_submits_a_pending_order_with_fixed_terms() {
    let f = Fixture::new();
    let input = f.po_input(&[(10, 50), (2, 25)]);
    let id = f.client().submit_po(&f.requester, &input);
    assert_eq!(id, 1);
    let po = f.po(id);
    assert_eq!(po.status, PoStatus::Pending);
    assert_eq!(po.total, 550);
    assert_eq!(po.approvals_needed, 2);
    assert_eq!(po.lines.len(), 2);
    assert_eq!(po.lines.get(1).unwrap().accepted, 0);
    assert_eq!(po.requester, f.requester);
    assert_eq!(po.payout, f.seller, "payout starts as the seller");
    assert_eq!(po.pending_arbiter, None);
    assert_eq!((po.paid, po.refunded, po.delivery_count), (0, 0, 0));
    assert_eq!(po.metadata_hash, input.metadata_hash);
    f.assert_budget(1_000, 0, 0);
    assert_eq!(f.client().submit_po(&f.requester, &input), 2, "ids rise");
}

#[test]
fn wrong_callers_cannot_submit() {
    let f = Fixture::new();
    let input = f.canonical_input();
    for caller in [
        &f.admin,
        &f.finance,
        &f.approver1,
        &f.receiver,
        &f.seller,
        &f.arbiter,
    ] {
        assert_err!(
            f.client().try_submit_po(caller, &input),
            Error::NotAuthorized
        );
    }
}

#[test]
fn line_limits() {
    let f = Fixture::new();
    let r = &f.requester;
    assert_err!(
        f.client().try_submit_po(r, &f.po_input(&[])),
        Error::InvalidLines
    );
    assert_err!(
        f.client().try_submit_po(r, &f.po_input(&[(0, 50)])),
        Error::InvalidLines
    );
    assert_err!(
        f.client().try_submit_po(r, &f.po_input(&[(1, 0)])),
        Error::InvalidLines
    );
    assert_err!(
        f.client().try_submit_po(r, &f.po_input(&[(1, -50)])),
        Error::InvalidLines
    );
    let eleven = [(1u64, 1i128); 11];
    assert_err!(
        f.client().try_submit_po(r, &f.po_input(&eleven)),
        Error::InvalidLines
    );
    let ten = [(1u64, 1i128); 10];
    let id = f.client().submit_po(r, &f.po_input(&ten));
    assert_eq!(f.po(id).lines.len(), 10);
}

#[test]
fn totals_overflow_safely() {
    let f = Fixture::new();
    let r = &f.requester;
    assert_err!(
        f.client()
            .try_submit_po(r, &f.po_input(&[(u64::MAX, i128::MAX)])),
        Error::Overflow
    );
    assert_err!(
        f.client()
            .try_submit_po(r, &f.po_input(&[(1, i128::MAX), (1, 1)])),
        Error::Overflow
    );
}

#[test]
fn tiers_decide_approvals_and_cap_the_total() {
    let f = Fixture::new();
    let tiers = soroban_sdk::vec![
        &f.env,
        proviso_org::types::Tier {
            max_amount: 100,
            approvals: 1
        },
        proviso_org::types::Tier {
            max_amount: 1_000,
            approvals: 3
        },
        proviso_org::types::Tier {
            max_amount: 2_000,
            approvals: 5
        },
    ];
    f.client()
        .set_config(&f.admin, &tiers, &DAY_SECS, &DAY_SECS);
    let r = &f.requester;
    assert_eq!(
        f.po(f.client().submit_po(r, &f.po_input(&[(1, 100)])))
            .approvals_needed,
        1
    );
    assert_eq!(
        f.po(f.client().submit_po(r, &f.po_input(&[(1, 101)])))
            .approvals_needed,
        3
    );
    assert_eq!(
        f.po(f.client().submit_po(r, &f.po_input(&[(1, 2_000)])))
            .approvals_needed,
        5
    );
    assert_err!(
        f.client().try_submit_po(r, &f.po_input(&[(1, 2_001)])),
        Error::AboveTopTier
    );
    // Nothing is reserved at submission, so a total above the budget is allowed.
    f.client().submit_po(r, &f.po_input(&[(1, 1_500)]));
    f.assert_budget(1_000, 0, 0);
}

#[test]
fn time_rules() {
    let f = Fixture::new();
    let now = f.now();
    let r = &f.requester;
    let mut input = f.canonical_input();
    input.approval_expires_at = now;
    assert_err!(f.client().try_submit_po(r, &input), Error::InvalidTime);
    input.approval_expires_at = now + 1;
    input.delivery_deadline = now + 1;
    assert_err!(f.client().try_submit_po(r, &input), Error::InvalidTime);
    input.delivery_deadline = now + 365 * DAY_SECS + 1;
    assert_err!(f.client().try_submit_po(r, &input), Error::InvalidTime);
    input.delivery_deadline = now + 365 * DAY_SECS;
    f.client().submit_po(r, &input);
    input.approval_expires_at = now + 365 * DAY_SECS - 1;
    f.client().submit_po(r, &input);
    let _ = (APPROVAL_SECS, DEADLINE_SECS);
}

#[test]
fn parties_must_be_separate() {
    let f = Fixture::new();
    let r = &f.requester;
    let mut input = f.canonical_input();
    input.arbiter = f.seller.clone();
    assert_err!(f.client().try_submit_po(r, &input), Error::RoleConflict);

    let mut input = f.canonical_input();
    input.seller = f.finance.clone();
    assert_err!(f.client().try_submit_po(r, &input), Error::RoleConflict);
    input.seller = f.contract.clone();
    assert_err!(f.client().try_submit_po(r, &input), Error::InvalidAddress);

    let mut input = f.canonical_input();
    input.arbiter = f.admin.clone();
    assert_err!(f.client().try_submit_po(r, &input), Error::RoleConflict);

    let mut input = f.canonical_input();
    input.receiver = Address::generate(&f.env);
    assert_err!(f.client().try_submit_po(r, &input), Error::NotAuthorized);

    // A requester who also holds Receiver cannot receive their own order.
    let both = f.member(role::REQUESTER | role::RECEIVER);
    let mut input = f.canonical_input();
    input.receiver = both.clone();
    assert_err!(f.client().try_submit_po(&both, &input), Error::RoleConflict);
    // But can submit with another receiver.
    f.client().submit_po(&both, &f.canonical_input());
}

#[test]
fn unknown_or_inactive_budget() {
    let f = Fixture::new();
    let mut input = f.canonical_input();
    input.budget_id = 9;
    assert_err!(
        f.client().try_submit_po(&f.requester, &input),
        Error::BudgetNotFound
    );
    f.client()
        .set_budget_active(&f.finance, &f.budget_id, &false);
    assert_err!(
        f.client().try_submit_po(&f.requester, &f.canonical_input()),
        Error::BudgetInactive
    );
}

#[test]
fn submission_is_blocked_while_frozen() {
    let f = Fixture::new();
    f.client().set_frozen(&f.admin, &true);
    assert_err!(
        f.client().try_submit_po(&f.requester, &f.canonical_input()),
        Error::Frozen
    );
}
