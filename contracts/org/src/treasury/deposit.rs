//! Deposit and reconcile. Design: section 5.4. Task: C-07.

use soroban_sdk::{Address, Env};

use crate::errors::Error;
use crate::events::{Deposited, Reconciled, EVENT_VERSION};
use crate::payment::{token_client, transfer_in};
use crate::storage;

/// Anyone may deposit. Blocked while frozen. The contract cannot deposit
/// into itself.
pub fn deposit(env: &Env, from: &Address, amount: i128) -> Result<(), Error> {
    // Authorize.
    from.require_auth();

    // Validate.
    let config = storage::config(env)?;
    if config.frozen {
        return Err(Error::Frozen);
    }
    if amount <= 0 {
        return Err(Error::InvalidAmount);
    }
    if *from == env.current_contract_address() {
        return Err(Error::InvalidAddress);
    }

    // Calculate and write.
    let mut treasury = storage::treasury(env);
    treasury.unallocated = treasury
        .unallocated
        .checked_add(amount)
        .ok_or(Error::Overflow)?;
    treasury.custody = treasury
        .custody
        .checked_add(amount)
        .ok_or(Error::Overflow)?;
    storage::set_treasury(env, &treasury);

    // Transfer, then emit.
    transfer_in(env, from, amount)?;
    Deposited {
        from: from.clone(),
        amount,
        unallocated: treasury.unallocated,
        version: EVENT_VERSION,
    }
    .publish(env);
    Ok(())
}

/// Credit tokens that arrived without `deposit` to unallocated. Anyone may
/// call it. Returns the surplus credited, which is zero when the balance is
/// not above custody. A balance below custody is never "fixed" here: it
/// means an issuer action or a bug, and must be alerted on off-chain.
pub fn reconcile(env: &Env) -> Result<i128, Error> {
    let client = token_client(env)?;
    let balance = client.balance(&env.current_contract_address());
    let mut treasury = storage::treasury(env);
    let surplus = balance
        .checked_sub(treasury.custody)
        .ok_or(Error::Overflow)?;
    if surplus <= 0 {
        return Ok(0);
    }
    treasury.unallocated = treasury
        .unallocated
        .checked_add(surplus)
        .ok_or(Error::Overflow)?;
    treasury.custody = balance;
    storage::set_treasury(env, &treasury);
    Reconciled {
        surplus,
        unallocated: treasury.unallocated,
        version: EVENT_VERSION,
    }
    .publish(env);
    Ok(surplus)
}
