//! Payment attacks. Task: C-18. Design: ARCHITECTURE.md section 9.
//!
//! Every attack fails and leaves balances unchanged.

mod common;

use common::{Fixture, INSPECTION_SECS, MINTED};
use proviso_org::errors::Error;
use proviso_org::types::DeliveryStatus;
use soroban_sdk::{
    contract, contractimpl, contracttype, symbol_short, Address, Env, IntoVal, Symbol, Val, Vec,
};

fn reviewed_8(f: &Fixture) -> u64 {
    let po = f.canonical_active();
    f.deliver(po, &[10]);
    f.review(po, &[8]);
    po
}

#[test]
fn review_cannot_pay_twice() {
    let f = Fixture::new();
    let po = reviewed_8(&f);
    let before = f.snapshot();
    assert_err!(
        f.client()
            .try_review_delivery(&f.receiver, &po, &f.quantities(&[8]), &f.hash(1)),
        Error::WrongDeliveryStatus
    );
    assert_err!(
        f.client()
            .try_review_delivery(&f.receiver, &po, &f.quantities(&[10]), &f.hash(1)),
        Error::WrongDeliveryStatus
    );
    assert_eq!(f.snapshot(), before);
}

#[test]
fn resolve_then_raise_then_resolve_pays_each_item_once() {
    let f = Fixture::new();
    let po = reviewed_8(&f);
    f.client().escalate(&f.seller, &po);
    f.client()
        .raise_acceptance(&f.admin, &po, &f.quantities(&[9]));
    assert_eq!(f.po(po).paid, 450);
    // The arbiter cannot go below 9 or pay the 9 again.
    assert_err!(
        f.client()
            .try_resolve(&f.arbiter, &po, &f.quantities(&[8]), &f.hash(1)),
        Error::InvalidQuantities
    );
    f.client()
        .resolve(&f.arbiter, &po, &f.quantities(&[9]), &f.hash(1));
    assert_eq!(f.po(po).paid, 450);
    let before = f.snapshot();
    assert_err!(
        f.client()
            .try_resolve(&f.arbiter, &po, &f.quantities(&[10]), &f.hash(1)),
        Error::WrongDeliveryStatus
    );
    assert_err!(
        f.client()
            .try_raise_acceptance(&f.admin, &po, &f.quantities(&[10])),
        Error::WrongDeliveryStatus
    );
    assert_eq!(f.snapshot(), before);
    assert_eq!(f.balance(&f.seller) - MINTED, 450);
}

#[test]
fn refund_then_repay_is_not_possible() {
    let f = Fixture::new();
    let po = reviewed_8(&f);
    f.client().refund(&f.seller, &po, &400);
    f.assert_budget(900, 100, 0);
    // The refunded items stay accepted: they cannot be delivered or paid again.
    assert_err!(
        f.client()
            .try_submit_delivery(&f.seller, &po, &f.quantities(&[8]), &f.hash(1)),
        Error::InvalidQuantities
    );
    f.client().escalate(&f.seller, &po);
    f.client()
        .resolve(&f.arbiter, &po, &f.quantities(&[10]), &f.hash(1));
    // Only the remaining two are paid.
    f.assert_budget(900, 0, 100);
    assert_eq!(f.balance(&f.seller) - MINTED, 100);
}

#[test]
fn second_delivery_cannot_reclaim_paid_items() {
    let f = Fixture::new();
    let po = reviewed_8(&f);
    f.client().drop_dispute(&f.seller, &po);
    let before = f.snapshot();
    assert_err!(
        f.client()
            .try_submit_delivery(&f.seller, &po, &f.quantities(&[3]), &f.hash(1)),
        Error::InvalidQuantities
    );
    assert_eq!(f.snapshot(), before);
    f.deliver(po, &[2]);
    f.review(po, &[2]);
    f.assert_budget(500, 0, 500);
}

#[test]
fn overflowing_amounts_fail_before_anything_is_written() {
    let f = Fixture::new();
    let before = f.snapshot();
    assert_err!(
        f.client()
            .try_submit_po(&f.requester, &f.po_input(&[(u64::MAX, i128::MAX)])),
        Error::Overflow
    );
    assert_err!(
        f.client()
            .try_submit_po(&f.requester, &f.po_input(&[(2, i128::MAX / 2 + 1)])),
        Error::Overflow
    );
    assert_err!(
        f.client()
            .try_submit_po(&f.requester, &f.po_input(&[(1, i128::MAX), (1, 1)])),
        Error::Overflow
    );
    assert_err!(
        f.client().try_deposit(&f.finance, &i128::MAX),
        Error::Overflow
    );
    assert_eq!(f.snapshot(), before);
    // A huge order is fine to submit but can never reserve above the tier.
    assert_err!(
        f.client()
            .try_submit_po(&f.requester, &f.po_input(&[(u64::MAX, 1)])),
        Error::AboveTopTier
    );
}

#[test]
fn deposit_of_more_than_held_fails_cleanly() {
    let f = Fixture::new();
    let before = f.snapshot();
    let result = f.client().try_deposit(&f.finance, &(MINTED + 1));
    assert!(common::is_host_error(&result));
    assert_eq!(f.snapshot(), before);
}

#[test]
fn the_contract_cannot_pay_itself() {
    let f = Fixture::new();
    let po = f.canonical_active();
    assert_err!(
        f.client().try_set_payout(&f.seller, &po, &f.contract),
        Error::InvalidAddress
    );
    let mut input = f.canonical_input();
    input.seller = f.contract.clone();
    assert_err!(
        f.client().try_submit_po(&f.requester, &input),
        Error::InvalidAddress
    );
    assert_err!(
        f.client()
            .try_request_withdrawal(&f.finance, &f.contract, &1),
        Error::InvalidAddress
    );
    assert_err!(
        f.client().try_deposit(&f.contract, &1),
        Error::InvalidAddress
    );
    assert_err!(
        f.client().try_propose_arbiter(&f.admin, &po, &f.contract),
        Error::InvalidAddress
    );
}

#[test]
fn no_rounding_exists() {
    let f = Fixture::new();
    let po = f.active(&[(3, 1), (7, 3)]);
    f.deliver(po, &[3, 7]);
    f.review(po, &[1, 2]);
    assert_eq!(f.po(po).paid, 7);
    f.assert_budget(976, 17, 7);
    assert_eq!(f.balance(&f.seller) - MINTED, 7);
}

// --- Hostile token ---------------------------------------------------------

#[contracttype]
#[derive(Clone)]
enum HostileKey {
    Balance(Address),
    Target,
    Attack,
}

/// A token that calls back into the organization contract during
/// `transfer`. Re-entry is forbidden by the host, so the callback fails and
/// the whole payment reverts.
#[contract]
struct HostileToken;

#[contractimpl]
impl HostileToken {
    pub fn set_target(env: Env, target: Address) {
        env.storage().instance().set(&HostileKey::Target, &target);
    }

    pub fn set_attack(env: Env, attack: bool) {
        env.storage().instance().set(&HostileKey::Attack, &attack);
    }

    pub fn mint(env: Env, to: Address, amount: i128) {
        let key = HostileKey::Balance(to);
        let bal: i128 = env.storage().persistent().get(&key).unwrap_or(0);
        env.storage().persistent().set(&key, &(bal + amount));
    }

    pub fn balance(env: Env, id: Address) -> i128 {
        env.storage()
            .persistent()
            .get(&HostileKey::Balance(id))
            .unwrap_or(0)
    }

    pub fn transfer(env: Env, from: Address, to: Address, amount: i128) {
        from.require_auth();
        let attack: bool = env
            .storage()
            .instance()
            .get(&HostileKey::Attack)
            .unwrap_or(false);
        if attack {
            let target: Address = env.storage().instance().get(&HostileKey::Target).unwrap();
            // Try to close the order while its payment is in flight.
            let args: Vec<Val> =
                Vec::from_array(&env, [to.clone().into_val(&env), 1u64.into_val(&env)]);
            let _: Val = env.invoke_contract(&target, &Symbol::new(&env, "seller_close"), args);
        }
        let from_key = HostileKey::Balance(from);
        let to_key = HostileKey::Balance(to);
        let fb: i128 = env.storage().persistent().get(&from_key).unwrap_or(0);
        assert!(fb >= amount, "insufficient");
        env.storage().persistent().set(&from_key, &(fb - amount));
        let tb: i128 = env.storage().persistent().get(&to_key).unwrap_or(0);
        env.storage().persistent().set(&to_key, &(tb + amount));
        let _ = symbol_short!("x");
    }
}

#[test]
fn a_token_that_calls_back_cannot_change_the_outcome() {
    use proviso_org::types::{role, Tier};
    use soroban_sdk::testutils::{Address as _, Ledger as _};
    let env = Env::default();
    env.mock_all_auths_allowing_non_root_auth();
    env.ledger().set_timestamp(common::START);
    let token = env.register(HostileToken, ());
    let hostile = HostileTokenClient::new(&env, &token);
    let admin = Address::generate(&env);
    let tiers = soroban_sdk::vec![
        &env,
        Tier {
            max_amount: 2_000,
            approvals: 1
        }
    ];
    let org = env.register(
        proviso_org::OrgContract,
        (
            admin.clone(),
            token.clone(),
            tiers,
            INSPECTION_SECS,
            INSPECTION_SECS,
        ),
    );
    hostile.set_target(&org);
    let c = proviso_org::OrgContractClient::new(&env, &org);
    let finance = Address::generate(&env);
    let requester = Address::generate(&env);
    let approver = Address::generate(&env);
    let receiver = Address::generate(&env);
    let seller = Address::generate(&env);
    let arbiter = Address::generate(&env);
    c.set_member(&admin, &finance, &role::FINANCE);
    c.set_member(&admin, &requester, &role::REQUESTER);
    c.set_member(&admin, &approver, &role::APPROVER);
    c.set_member(&admin, &receiver, &role::RECEIVER);
    hostile.mint(&finance, &1_000);
    c.deposit(&finance, &1_000);
    let budget = c.create_budget(&finance, &soroban_sdk::BytesN::from_array(&env, &[1; 32]));
    c.allocate(&finance, &budget, &1_000);
    let input = proviso_org::types::PoInput {
        budget_id: budget,
        receiver: receiver.clone(),
        seller: seller.clone(),
        arbiter,
        lines: soroban_sdk::vec![
            &env,
            proviso_org::types::LineInput {
                quantity: 10,
                unit_price: 50
            }
        ],
        approval_expires_at: common::START + common::APPROVAL_SECS,
        delivery_deadline: common::START + common::DEADLINE_SECS,
        metadata_hash: soroban_sdk::BytesN::from_array(&env, &[9; 32]),
    };
    let po = c.submit_po(&requester, &input);
    c.approve_po(&approver, &po);
    c.acknowledge_po(&seller, &po);
    let claimed = soroban_sdk::vec![&env, 10u64];
    c.submit_delivery(
        &seller,
        &po,
        &claimed,
        &soroban_sdk::BytesN::from_array(&env, &[2; 32]),
    );

    hostile.set_attack(&true);
    let accepted = soroban_sdk::vec![&env, 8u64];
    let result = c.try_review_delivery(
        &receiver,
        &po,
        &accepted,
        &soroban_sdk::BytesN::from_array(&env, &[3; 32]),
    );
    assert!(
        common::is_host_error(&result),
        "re-entry must fail the payment: {result:?}"
    );
    let b = c.budget(&budget);
    assert_eq!((b.available, b.reserved, b.spent), (500, 500, 0));
    assert_eq!(c.delivery(&po, &1).status, DeliveryStatus::Submitted);
    assert_eq!(hostile.balance(&seller), 0);

    hostile.set_attack(&false);
    c.review_delivery(
        &receiver,
        &po,
        &accepted,
        &soroban_sdk::BytesN::from_array(&env, &[3; 32]),
    );
    let b = c.budget(&budget);
    assert_eq!((b.available, b.reserved, b.spent), (500, 100, 400));
    assert_eq!(hostile.balance(&seller), 400);
}
