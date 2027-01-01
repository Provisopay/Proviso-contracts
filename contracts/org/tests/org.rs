//! Constructor, views, members, rules and freeze. Tasks: C-05, C-08, C-15.

mod common;

use common::{Fixture, CONTEST_SECS, INSPECTION_SECS, TIER_MAX};
use proviso_org::errors::Error;
use proviso_org::types::{role, Tier, DAY_SECS};
use proviso_org::OrgContract;
use soroban_sdk::testutils::Address as _;
use soroban_sdk::{vec, Address, Env, Vec};

fn tiers(env: &Env, list: &[(i128, u32)]) -> Vec<Tier> {
    let mut out = Vec::new(env);
    for (max_amount, approvals) in list {
        out.push_back(Tier {
            max_amount: *max_amount,
            approvals: *approvals,
        });
    }
    out
}

fn try_deploy(list: &[(i128, u32)], inspection: u64, contest: u64) -> Result<(), String> {
    let env = Env::default();
    let admin = Address::generate(&env);
    let token = Address::generate(&env);
    let tiers = tiers(&env, list);
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        env.register(OrgContract, (admin, token, tiers, inspection, contest));
    }));
    result.map(|_| ()).map_err(|e| {
        e.downcast_ref::<String>()
            .cloned()
            .or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string()))
            .unwrap_or_default()
    })
}

// --- Constructor and views -------------------------------------------------

#[test]
fn constructor_sets_config_treasury_and_first_admin() {
    let f = Fixture::bare();
    let config = f.client().config();
    assert_eq!(config.token, f.token);
    assert_eq!(config.tiers.len(), 1);
    assert_eq!(config.tiers.get(0).unwrap().max_amount, TIER_MAX);
    assert_eq!(config.inspection_secs, INSPECTION_SECS);
    assert_eq!(config.contest_secs, CONTEST_SECS);
    assert!(!config.frozen);
    let treasury = f.client().treasury();
    assert_eq!((treasury.unallocated, treasury.custody), (0, 0));
    assert_eq!(f.client().member(&f.admin), role::ADMIN);
    assert_eq!(f.client().member(&f.finance), 0, "not a member yet");
}

#[test]
fn constructor_rejects_bad_tiers_and_windows() {
    let day = DAY_SECS;
    assert!(try_deploy(&[], day, day).is_err(), "no tiers");
    assert!(
        try_deploy(&[(100, 1), (200, 1), (300, 1), (400, 1)], day, day).is_err(),
        "4 tiers"
    );
    assert!(
        try_deploy(&[(200, 1), (100, 1)], day, day).is_err(),
        "not ascending"
    );
    assert!(
        try_deploy(&[(100, 1), (100, 1)], day, day).is_err(),
        "equal tiers"
    );
    assert!(try_deploy(&[(0, 1)], day, day).is_err(), "zero amount");
    assert!(try_deploy(&[(100, 0)], day, day).is_err(), "zero approvals");
    assert!(try_deploy(&[(100, 6)], day, day).is_err(), "six approvals");
    assert!(
        try_deploy(&[(100, 1)], day - 1, day).is_err(),
        "inspection under a day"
    );
    assert!(
        try_deploy(&[(100, 1)], day, 30 * day + 1).is_err(),
        "contest over 30 days"
    );
    // Boundaries that pass.
    assert!(try_deploy(&[(100, 1), (200, 5), (300, 5)], day, 30 * day).is_ok());
    assert!(try_deploy(&[(1, 1)], 30 * day, day).is_ok());
}

#[test]
fn views_report_missing_entries_with_errors() {
    let f = Fixture::bare();
    assert_err!(f.client().try_budget(&1), Error::BudgetNotFound);
    assert_err!(f.client().try_po(&1), Error::PoNotFound);
    assert_err!(f.client().try_delivery(&1, &1), Error::DeliveryNotFound);
    assert_err!(f.client().try_withdrawal(&1), Error::WithdrawalNotFound);
}

// --- Members ---------------------------------------------------------------

#[test]
fn admin_adds_changes_and_removes_members() {
    let f = Fixture::bare();
    let m = Address::generate(&f.env);
    f.client()
        .set_member(&f.admin, &m, &(role::FINANCE | role::REQUESTER));
    assert_eq!(f.client().member(&m), role::FINANCE | role::REQUESTER);
    f.client().set_member(&f.admin, &m, &role::RECEIVER);
    assert_eq!(f.client().member(&m), role::RECEIVER);
    f.client().set_member(&f.admin, &m, &0);
    assert_eq!(f.client().member(&m), 0);
}

#[test]
fn only_admin_sets_members() {
    let f = Fixture::new();
    let m = Address::generate(&f.env);
    for caller in [
        &f.finance,
        &f.requester,
        &f.approver1,
        &f.receiver,
        &f.seller,
    ] {
        assert_err!(
            f.client().try_set_member(caller, &m, &role::ADMIN),
            Error::NotAuthorized
        );
    }
    // A member cannot grant themselves Admin.
    assert_err!(
        f.client()
            .try_set_member(&f.finance, &f.finance, &(role::FINANCE | role::ADMIN)),
        Error::NotAuthorized
    );
}

#[test]
fn unknown_role_bits_and_contract_address_are_refused() {
    let f = Fixture::bare();
    let m = Address::generate(&f.env);
    assert_err!(
        f.client().try_set_member(&f.admin, &m, &(role::ALL + 1)),
        Error::InvalidRoles
    );
    assert_err!(
        f.client().try_set_member(&f.admin, &m, &(1 << 31)),
        Error::InvalidRoles
    );
    assert_err!(
        f.client()
            .try_set_member(&f.admin, &f.contract, &role::FINANCE),
        Error::InvalidAddress
    );
    assert_eq!(f.client().member(&m), 0);
}

#[test]
fn last_admin_cannot_be_removed_or_demoted() {
    let f = Fixture::bare();
    assert_err!(
        f.client().try_set_member(&f.admin, &f.admin, &0),
        Error::LastAdmin
    );
    assert_err!(
        f.client()
            .try_set_member(&f.admin, &f.admin, &role::FINANCE),
        Error::LastAdmin
    );
    assert_eq!(f.client().member(&f.admin), role::ADMIN);

    // With a second Admin, the first can step down, and then the second is last.
    let second = Address::generate(&f.env);
    f.client().set_member(&f.admin, &second, &role::ADMIN);
    f.client().set_member(&f.admin, &f.admin, &0);
    assert_eq!(f.client().member(&f.admin), 0);
    assert_err!(
        f.client().try_set_member(&second, &second, &0),
        Error::LastAdmin
    );
    // Re-adding and removing keeps the count right.
    f.client()
        .set_member(&second, &f.admin, &(role::ADMIN | role::FINANCE));
    f.client().set_member(&second, &f.admin, &role::FINANCE);
    assert_err!(
        f.client().try_set_member(&second, &second, &0),
        Error::LastAdmin
    );
}

// --- Config and freeze -----------------------------------------------------

#[test]
fn admin_changes_tiers_and_windows_for_new_orders_only() {
    let f = Fixture::new();
    let po_before = f.submit(&[(10, 50)]);
    let new_tiers = tiers(&f.env, &[(100, 1), (5_000, 3)]);
    f.client()
        .set_config(&f.admin, &new_tiers, &(2 * DAY_SECS), &(3 * DAY_SECS));
    let config = f.client().config();
    assert_eq!(config.tiers, new_tiers);
    assert_eq!(config.inspection_secs, 2 * DAY_SECS);
    assert_eq!(config.contest_secs, 3 * DAY_SECS);
    assert_eq!(config.token, f.token, "token never changes");

    // The old order keeps its terms; a new one takes the new ones.
    let old = f.po(po_before);
    assert_eq!(
        (old.approvals_needed, old.inspection_secs),
        (2, INSPECTION_SECS)
    );
    let po_after = f.submit(&[(10, 50)]);
    let new = f.po(po_after);
    assert_eq!(
        (new.approvals_needed, new.inspection_secs, new.contest_secs),
        (3, 2 * DAY_SECS, 3 * DAY_SECS)
    );
}

#[test]
fn set_config_validates_and_needs_admin() {
    let f = Fixture::new();
    let good = tiers(&f.env, &[(100, 1)]);
    assert_err!(
        f.client()
            .try_set_config(&f.finance, &good, &DAY_SECS, &DAY_SECS),
        Error::NotAuthorized
    );
    assert_err!(
        f.client()
            .try_set_config(&f.admin, &tiers(&f.env, &[]), &DAY_SECS, &DAY_SECS),
        Error::InvalidTiers
    );
    assert_err!(
        f.client().try_set_config(&f.admin, &good, &0, &DAY_SECS),
        Error::InvalidWindow
    );
    assert_err!(
        f.client()
            .try_set_config(&f.admin, &good, &DAY_SECS, &(31 * DAY_SECS)),
        Error::InvalidWindow
    );
    assert_eq!(f.client().config().tiers.len(), 1, "unchanged");
}

#[test]
fn only_admin_freezes() {
    let f = Fixture::new();
    assert_err!(
        f.client().try_set_frozen(&f.finance, &true),
        Error::NotAuthorized
    );
    f.client().set_frozen(&f.admin, &true);
    assert!(f.client().config().frozen);
    f.client().set_frozen(&f.admin, &false);
    assert!(!f.client().config().frozen);
}

#[test]
fn events_are_emitted_for_members_and_config() {
    let f = Fixture::bare();
    // The test host reports the events of the last call only.
    f.client().set_member(&f.admin, &f.finance, &role::FINANCE);
    assert_eq!(f.event_count(), 1);
    f.client().set_frozen(&f.admin, &true);
    assert_eq!(f.event_count(), 1);
    f.client()
        .set_config(&f.admin, &tiers(&f.env, &[(1, 1)]), &DAY_SECS, &DAY_SECS);
    assert_eq!(f.event_count(), 1);
    let _ = vec![&f.env, 1u32];
}
