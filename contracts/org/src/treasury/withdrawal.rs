//! Two-person withdrawals. Finance requests, a different Admin approves.
//! Design: section 5.4 and 5.5. Task: C-07. Allowed while frozen.

use soroban_sdk::{Address, Env};

use crate::errors::Error;
use crate::events::{WithdrawalRequested, Withdrawn, EVENT_VERSION};
use crate::payment::transfer_out;
use crate::roles;
use crate::storage;
use crate::types::{role, Withdrawal};

/// Records the request only. Unallocated is checked at approval.
pub fn request(env: &Env, caller: &Address, to: &Address, amount: i128) -> Result<u64, Error> {
    // Authorize.
    caller.require_auth();
    roles::require_role(env, caller, role::FINANCE)?;

    // Validate.
    if amount <= 0 {
        return Err(Error::InvalidAmount);
    }
    if *to == env.current_contract_address() {
        return Err(Error::InvalidAddress);
    }

    // Write state, then emit.
    let id = storage::next_withdrawal_id(env)?;
    let withdrawal = Withdrawal {
        id,
        to: to.clone(),
        amount,
        requested_by: caller.clone(),
        done: false,
    };
    storage::set_withdrawal(env, &withdrawal);
    WithdrawalRequested {
        withdrawal_id: id,
        to: to.clone(),
        amount,
        version: EVENT_VERSION,
    }
    .publish(env);
    Ok(id)
}

/// An Admin who did not request it checks unallocated, then pays.
pub fn approve(env: &Env, caller: &Address, withdrawal_id: u64) -> Result<(), Error> {
    // Authorize.
    caller.require_auth();
    roles::require_role(env, caller, role::ADMIN)?;
    let mut withdrawal = storage::withdrawal(env, withdrawal_id)?;
    if withdrawal.requested_by == *caller {
        return Err(Error::RoleConflict);
    }

    // Validate.
    if withdrawal.done {
        return Err(Error::WithdrawalDone);
    }
    let mut treasury = storage::treasury(env);
    if treasury.unallocated < withdrawal.amount {
        return Err(Error::InsufficientUnallocated);
    }

    // Calculate and write.
    treasury.unallocated = treasury
        .unallocated
        .checked_sub(withdrawal.amount)
        .ok_or(Error::Overflow)?;
    treasury.custody = treasury
        .custody
        .checked_sub(withdrawal.amount)
        .ok_or(Error::Overflow)?;
    withdrawal.done = true;
    storage::set_withdrawal(env, &withdrawal);
    storage::set_treasury(env, &treasury);

    // Transfer, then emit.
    transfer_out(env, &withdrawal.to, withdrawal.amount)?;
    Withdrawn {
        withdrawal_id,
        to: withdrawal.to.clone(),
        amount: withdrawal.amount,
        unallocated: treasury.unallocated,
        version: EVENT_VERSION,
    }
    .publish(env);
    Ok(())
}
