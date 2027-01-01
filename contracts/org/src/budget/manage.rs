//! Create a budget and switch it on or off. Task: C-08.

use soroban_sdk::{Address, BytesN, Env};

use crate::budget::emit_changed;
use crate::errors::Error;
use crate::events::{BudgetCreated, EVENT_VERSION};
use crate::roles;
use crate::storage;
use crate::types::{role, Budget};

/// Finance creates an empty, active budget. The name stays off-chain; only
/// its salted hash is stored (see `docs/plans/event-and-data-gaps.md`).
pub fn create(env: &Env, caller: &Address, name_hash: &BytesN<32>) -> Result<u32, Error> {
    caller.require_auth();
    roles::require_role(env, caller, role::FINANCE)?;

    let id = storage::next_budget_id(env)?;
    let budget = Budget {
        id,
        name_hash: name_hash.clone(),
        allocated: 0,
        available: 0,
        reserved: 0,
        spent: 0,
        active: true,
    };
    storage::set_budget(env, &budget);
    BudgetCreated {
        budget_id: id,
        name_hash: name_hash.clone(),
        version: EVENT_VERSION,
    }
    .publish(env);
    Ok(id)
}

/// Inactive budgets accept no new orders. Existing orders are unaffected.
pub fn set_active(env: &Env, caller: &Address, budget_id: u32, active: bool) -> Result<(), Error> {
    caller.require_auth();
    roles::require_role(env, caller, role::FINANCE)?;

    let mut budget = storage::budget(env, budget_id)?;
    budget.active = active;
    storage::set_budget(env, &budget);
    emit_changed(env, &budget);
    Ok(())
}
