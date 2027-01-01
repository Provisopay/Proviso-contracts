//! Move money between unallocated and a budget. Task: C-08.
//!
//! Allocation is blocked while frozen. Deallocation is not, so an
//! organization can wind a contract down.

use soroban_sdk::{Address, Env};

use crate::budget::emit_changed;
use crate::errors::Error;
use crate::roles;
use crate::storage;
use crate::types::role;

pub fn allocate(env: &Env, caller: &Address, budget_id: u32, amount: i128) -> Result<(), Error> {
    // Authorize.
    caller.require_auth();
    roles::require_role(env, caller, role::FINANCE)?;

    // Validate.
    if storage::config(env)?.frozen {
        return Err(Error::Frozen);
    }
    if amount <= 0 {
        return Err(Error::InvalidAmount);
    }
    let mut budget = storage::budget(env, budget_id)?;
    let mut treasury = storage::treasury(env);
    if treasury.unallocated < amount {
        return Err(Error::InsufficientUnallocated);
    }

    // Calculate: custody unchanged.
    treasury.unallocated = treasury
        .unallocated
        .checked_sub(amount)
        .ok_or(Error::Overflow)?;
    budget.allocated = budget
        .allocated
        .checked_add(amount)
        .ok_or(Error::Overflow)?;
    budget.available = budget
        .available
        .checked_add(amount)
        .ok_or(Error::Overflow)?;

    // Write, then emit.
    storage::set_treasury(env, &treasury);
    storage::set_budget(env, &budget);
    emit_changed(env, &budget);
    Ok(())
}

pub fn deallocate(env: &Env, caller: &Address, budget_id: u32, amount: i128) -> Result<(), Error> {
    // Authorize.
    caller.require_auth();
    roles::require_role(env, caller, role::FINANCE)?;

    // Validate. Only available money can leave; reserved and spent stay.
    if amount <= 0 {
        return Err(Error::InvalidAmount);
    }
    let mut budget = storage::budget(env, budget_id)?;
    let mut treasury = storage::treasury(env);
    if budget.available < amount {
        return Err(Error::InsufficientBudget);
    }

    // Calculate: custody unchanged.
    budget.available = budget
        .available
        .checked_sub(amount)
        .ok_or(Error::Overflow)?;
    budget.allocated = budget
        .allocated
        .checked_sub(amount)
        .ok_or(Error::Overflow)?;
    treasury.unallocated = treasury
        .unallocated
        .checked_add(amount)
        .ok_or(Error::Overflow)?;

    // Write, then emit.
    storage::set_treasury(env, &treasury);
    storage::set_budget(env, &budget);
    emit_changed(env, &budget);
    Ok(())
}
