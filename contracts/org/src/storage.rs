//! Storage keys, reads, writes and entry lifetimes.
//! Design: ARCHITECTURE.md section 5.3. Task: C-05.
//!
//! Money state must never use temporary storage.

use soroban_sdk::{contracttype, Address};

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

// TODO(C-05): typed get and set helpers that extend entry lifetimes on write.
