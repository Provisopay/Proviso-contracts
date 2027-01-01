//! Recovery of archived orders. Task: C-19.
//!
//! Stellar archives persistent entries whose lifetime ran out. This test
//! lets the order, its delivery, the budget and the member entries run out,
//! then completes the order and shows every lifetime was renewed.
//!
//! The SDK's test host restores an expired persistent entry the moment a
//! call touches it, as the network does after a `RestoreFootprint`
//! operation. Even a TTL read from test code counts as a touch and restores
//! the entry with the minimum lifetime, so "archived" is shown here by the
//! recorded live-until ledger being behind the current ledger, not by a
//! failing read. On a real network the client must send the restore
//! operation first; that is the SDK's job (S-10). The entries a late action
//! needs are listed in `entries_to_restore`.

mod common;

use common::Fixture;
use proviso_org::storage::{DataKey, TTL_EXTEND_TO, TTL_THRESHOLD};
use proviso_org::types::{role, PoStatus, DAY_SECS};
use soroban_sdk::testutils::storage::{Instance as _, Persistent as _};
use soroban_sdk::testutils::Ledger as _;

/// The persistent entries a transaction on an old order can touch.
fn entries_to_restore(f: &Fixture, po: u64) -> Vec<DataKey> {
    let p = f.po(po);
    let mut keys = vec![
        DataKey::Po(po),
        DataKey::Budget(p.budget_id),
        DataKey::Member(p.receiver.clone()),
        DataKey::Member(f.finance.clone()),
        DataKey::Member(f.admin.clone()),
    ];
    for n in 1..=p.delivery_count {
        keys.push(DataKey::Delivery(po, n));
    }
    keys
}

/// Ledgers left for the entry, excluding the current one.
fn ttl_of(f: &Fixture, key: &DataKey) -> u32 {
    let env = f.env.clone();
    env.as_contract(&f.contract, || env.storage().persistent().get_ttl(key))
}

/// The last ledger the entry is live in.
fn live_until(f: &Fixture, key: &DataKey) -> u32 {
    f.env.ledger().sequence() + ttl_of(f, key)
}

fn instance_ttl(f: &Fixture) -> u32 {
    let env = f.env.clone();
    env.as_contract(&f.contract, || env.storage().instance().get_ttl())
}

fn jump(f: &Fixture, ledgers: u32) {
    let seq = f.env.ledger().sequence();
    f.env.ledger().set_sequence_number(seq + ledgers);
}

#[test]
fn an_expired_order_is_restored_and_completed() {
    let f = Fixture::new();
    let po = f.canonical_active();
    f.deliver(po, &[10]);
    f.review(po, &[6]);
    // A long deadline, so time is not what stops the order.
    f.client()
        .extend_deadline(&f.finance, &po, &(f.now() + 300 * DAY_SECS));
    let keys = entries_to_restore(&f, po);
    let live: Vec<(DataKey, u32)> = keys
        .iter()
        .map(|k| (k.clone(), live_until(&f, k)))
        .collect();
    for (key, until) in &live {
        let ttl = until - f.env.ledger().sequence();
        assert!(ttl > 0 && ttl <= TTL_EXTEND_TO, "{key:?} ttl {ttl}");
    }
    let instance_until = f.env.ledger().sequence() + instance_ttl(&f);

    jump(&f, TTL_EXTEND_TO + 1);
    let now = f.env.ledger().sequence();
    for (key, until) in &live {
        assert!(*until < now, "{key:?} should be archived by ledger {now}");
    }
    assert!(instance_until < now, "instance should be archived");

    // The late actions restore what they touch and renew those lifetimes.
    // Finance and Admin entries are not touched by the seller and receiver.
    f.deliver(po, &[4]);
    f.review(po, &[4]);
    assert_eq!(f.po(po).status, PoStatus::Closed);
    f.assert_budget(500, 0, 500);
    let touched = [
        DataKey::Po(po),
        DataKey::Budget(f.budget_id),
        DataKey::Member(f.receiver.clone()),
        DataKey::Delivery(po, 2),
    ];
    for key in &touched {
        let ttl = ttl_of(&f, key);
        assert!(ttl >= TTL_EXTEND_TO - 1, "{key:?} ttl {ttl} not extended");
    }
    // A Finance action renews its own entry and the instance on the way.
    f.client().deallocate(&f.finance, &f.budget_id, &1);
    assert!(ttl_of(&f, &DataKey::Member(f.finance.clone())) >= TTL_EXTEND_TO - 1);
    assert!(
        instance_ttl(&f) >= TTL_EXTEND_TO - 1,
        "instance not extended"
    );
    f.check_invariants();
}

#[test]
fn only_some_entries_archived() {
    let f = Fixture::new();
    let po = f.canonical_active();
    f.deliver(po, &[10]);
    // Touch the budget and member entries once they are below the renewal
    // threshold, so they are renewed and only the order and its delivery
    // run out first.
    jump(&f, TTL_EXTEND_TO - TTL_THRESHOLD + 1);
    f.client()
        .set_member(&f.admin, &f.receiver, &role::RECEIVER);
    f.client().deposit(&f.finance, &1);
    f.client().allocate(&f.finance, &f.budget_id, &1);
    let order_until = live_until(&f, &DataKey::Po(po));
    let delivery_until = live_until(&f, &DataKey::Delivery(po, 1));
    let budget_until = live_until(&f, &DataKey::Budget(f.budget_id));
    let member_until = live_until(&f, &DataKey::Member(f.receiver.clone()));

    jump(&f, TTL_THRESHOLD + 1);
    let now = f.env.ledger().sequence();
    assert!(order_until < now, "order archived");
    assert!(delivery_until < now, "delivery archived");
    assert!(budget_until >= now, "budget still live");
    assert!(member_until >= now, "member still live");

    f.review(po, &[10]);
    assert_eq!(f.po(po).status, PoStatus::Closed);
    assert!(ttl_of(&f, &DataKey::Po(po)) >= TTL_EXTEND_TO - 1);
    assert!(ttl_of(&f, &DataKey::Delivery(po, 1)) >= TTL_EXTEND_TO - 1);
    // The budget was still above the renewal threshold, so it keeps its
    // lifetime instead of paying for an extension it does not need.
    let budget_ttl = ttl_of(&f, &DataKey::Budget(f.budget_id));
    assert!(
        budget_ttl > TTL_THRESHOLD && budget_ttl < TTL_EXTEND_TO - 1,
        "{budget_ttl}"
    );
    f.assert_budget(501, 0, 500);
}

#[test]
fn contract_instance_archived_and_restored() {
    let f = Fixture::new();
    let po = f.approved(&[(10, 50)]);
    let instance_until = f.env.ledger().sequence() + instance_ttl(&f);
    jump(&f, TTL_EXTEND_TO + 1);
    assert!(instance_until < f.env.ledger().sequence());
    // The instance (config, treasury, counters) is restored with the call.
    f.client().acknowledge_po(&f.seller, &po);
    assert_eq!(f.po(po).status, PoStatus::Active);
    assert!(instance_ttl(&f) >= TTL_EXTEND_TO - 1);
    assert_eq!(f.client().treasury().custody, 1_000);
}
