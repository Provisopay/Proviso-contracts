//! Storage keys, typed reads and writes, and entry lifetimes.
//! Design: ARCHITECTURE.md section 5.3. Task: C-05.
//!
//! Money state never uses temporary storage. Every read or write of a
//! persistent entry extends its lifetime, and every entry point extends the
//! instance.

use soroban_sdk::{contracttype, Address, Env};

use crate::errors::Error;
use crate::types::{Budget, Config, Delivery, PurchaseOrder, Treasury, Withdrawal};

/// Ledgers close about every 5 seconds: 17,280 a day.
pub const LEDGERS_PER_DAY: u32 = 17_280;
/// Extend an entry when fewer than this many ledgers remain (about 60 days).
pub const TTL_THRESHOLD: u32 = 60 * LEDGERS_PER_DAY;
/// Extend an entry to this many ledgers (about 180 days, the network cap of
/// 3,110,400). The host clamps a persistent extension to the cap instead of
/// failing, so a lower cap after a network upgrade cannot block calls.
pub const TTL_EXTEND_TO: u32 = 180 * LEDGERS_PER_DAY;

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DataKey {
    // Instance storage: small and bounded.
    Config,
    Treasury,
    AdminCount,
    NextBudgetId,
    NextPoId,
    NextWithdrawalId,
    // Persistent storage.
    Member(Address),
    Budget(u32),
    Po(u64),
    /// (order ID, delivery number)
    Delivery(u64, u32),
    Withdrawal(u64),
}

/// Keep the instance (config, treasury, counters) alive.
pub fn extend_instance(env: &Env) {
    env.storage()
        .instance()
        .extend_ttl(TTL_THRESHOLD, TTL_EXTEND_TO);
}

fn extend_persistent(env: &Env, key: &DataKey) {
    env.storage()
        .persistent()
        .extend_ttl(key, TTL_THRESHOLD, TTL_EXTEND_TO);
}

// --- Instance entries ------------------------------------------------------

pub fn config(env: &Env) -> Result<Config, Error> {
    env.storage()
        .instance()
        .get(&DataKey::Config)
        .ok_or(Error::NotInitialized)
}

pub fn set_config(env: &Env, config: &Config) {
    env.storage().instance().set(&DataKey::Config, config);
}

pub fn treasury(env: &Env) -> Treasury {
    env.storage()
        .instance()
        .get(&DataKey::Treasury)
        .unwrap_or_default()
}

pub fn set_treasury(env: &Env, treasury: &Treasury) {
    env.storage().instance().set(&DataKey::Treasury, treasury);
}

pub fn admin_count(env: &Env) -> u32 {
    env.storage()
        .instance()
        .get(&DataKey::AdminCount)
        .unwrap_or(0)
}

pub fn set_admin_count(env: &Env, count: u32) {
    env.storage().instance().set(&DataKey::AdminCount, &count);
}

fn next_id_u32(env: &Env, key: DataKey) -> Result<u32, Error> {
    let id: u32 = env.storage().instance().get(&key).unwrap_or(1);
    let next = id.checked_add(1).ok_or(Error::Overflow)?;
    env.storage().instance().set(&key, &next);
    Ok(id)
}

fn next_id_u64(env: &Env, key: DataKey) -> Result<u64, Error> {
    let id: u64 = env.storage().instance().get(&key).unwrap_or(1);
    let next = id.checked_add(1).ok_or(Error::Overflow)?;
    env.storage().instance().set(&key, &next);
    Ok(id)
}

/// Budget IDs start at 1 and never repeat.
pub fn next_budget_id(env: &Env) -> Result<u32, Error> {
    next_id_u32(env, DataKey::NextBudgetId)
}

/// Order IDs start at 1 and never repeat.
pub fn next_po_id(env: &Env) -> Result<u64, Error> {
    next_id_u64(env, DataKey::NextPoId)
}

/// Withdrawal IDs start at 1 and never repeat.
pub fn next_withdrawal_id(env: &Env) -> Result<u64, Error> {
    next_id_u64(env, DataKey::NextWithdrawalId)
}

// --- Persistent entries ----------------------------------------------------

/// Role bits of a member. Zero when the address is not a member.
pub fn member_roles(env: &Env, member: &Address) -> u32 {
    let key = DataKey::Member(member.clone());
    match env.storage().persistent().get::<DataKey, u32>(&key) {
        Some(roles) => {
            extend_persistent(env, &key);
            roles
        }
        None => 0,
    }
}

/// Zero roles removes the entry.
pub fn set_member_roles(env: &Env, member: &Address, roles: u32) {
    let key = DataKey::Member(member.clone());
    if roles == 0 {
        env.storage().persistent().remove(&key);
    } else {
        env.storage().persistent().set(&key, &roles);
        extend_persistent(env, &key);
    }
}

pub fn budget(env: &Env, budget_id: u32) -> Result<Budget, Error> {
    let key = DataKey::Budget(budget_id);
    let budget: Budget = env
        .storage()
        .persistent()
        .get(&key)
        .ok_or(Error::BudgetNotFound)?;
    extend_persistent(env, &key);
    Ok(budget)
}

pub fn set_budget(env: &Env, budget: &Budget) {
    let key = DataKey::Budget(budget.id);
    env.storage().persistent().set(&key, budget);
    extend_persistent(env, &key);
}

pub fn po(env: &Env, po_id: u64) -> Result<PurchaseOrder, Error> {
    let key = DataKey::Po(po_id);
    let po: PurchaseOrder = env
        .storage()
        .persistent()
        .get(&key)
        .ok_or(Error::PoNotFound)?;
    extend_persistent(env, &key);
    Ok(po)
}

pub fn set_po(env: &Env, po: &PurchaseOrder) {
    let key = DataKey::Po(po.id);
    env.storage().persistent().set(&key, po);
    extend_persistent(env, &key);
}

pub fn delivery(env: &Env, po_id: u64, number: u32) -> Result<Delivery, Error> {
    let key = DataKey::Delivery(po_id, number);
    let delivery: Delivery = env
        .storage()
        .persistent()
        .get(&key)
        .ok_or(Error::DeliveryNotFound)?;
    extend_persistent(env, &key);
    Ok(delivery)
}

pub fn set_delivery(env: &Env, delivery: &Delivery) {
    let key = DataKey::Delivery(delivery.po_id, delivery.number);
    env.storage().persistent().set(&key, delivery);
    extend_persistent(env, &key);
}

pub fn withdrawal(env: &Env, withdrawal_id: u64) -> Result<Withdrawal, Error> {
    let key = DataKey::Withdrawal(withdrawal_id);
    let withdrawal: Withdrawal = env
        .storage()
        .persistent()
        .get(&key)
        .ok_or(Error::WithdrawalNotFound)?;
    extend_persistent(env, &key);
    Ok(withdrawal)
}

pub fn set_withdrawal(env: &Env, withdrawal: &Withdrawal) {
    let key = DataKey::Withdrawal(withdrawal.id);
    env.storage().persistent().set(&key, withdrawal);
    extend_persistent(env, &key);
}
