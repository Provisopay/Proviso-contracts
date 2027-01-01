//! The only terms that may change after submission: a later deadline and
//! the payout address. Task: C-10. Both allowed while frozen.

use soroban_sdk::{Address, Env};

use crate::errors::Error;
use crate::events::{DeadlineExtended, PayoutSet, EVENT_VERSION};
use crate::order::now;
use crate::roles;
use crate::storage;
use crate::types::{role, PoStatus, MAX_DEADLINE_SECS};

/// Finance gives the seller more time. Later than the current deadline and
/// than now, and at most a year out. Needs no seller consent because it
/// only helps the seller.
pub fn extend_deadline(
    env: &Env,
    caller: &Address,
    po_id: u64,
    deadline: u64,
) -> Result<(), Error> {
    // Authorize.
    caller.require_auth();
    roles::require_role(env, caller, role::FINANCE)?;
    let mut po = storage::po(env, po_id)?;

    // Validate.
    if po.status != PoStatus::Approved && po.status != PoStatus::Active {
        return Err(Error::WrongPoStatus);
    }
    let latest = now(env)
        .checked_add(MAX_DEADLINE_SECS)
        .ok_or(Error::Overflow)?;
    if deadline <= po.delivery_deadline || deadline <= now(env) || deadline > latest {
        return Err(Error::InvalidTime);
    }

    // Write, then emit.
    po.delivery_deadline = deadline;
    storage::set_po(env, &po);
    DeadlineExtended {
        po_id,
        deadline,
        version: EVENT_VERSION,
    }
    .publish(env);
    Ok(())
}

/// The seller chooses where payments go. Never the contract itself.
pub fn set_payout(env: &Env, seller: &Address, po_id: u64, payout: &Address) -> Result<(), Error> {
    // Authorize.
    seller.require_auth();
    let mut po = storage::po(env, po_id)?;
    roles::require_party(seller, &po.seller)?;

    // Validate.
    match po.status {
        PoStatus::Pending | PoStatus::Approved | PoStatus::Active => {}
        _ => return Err(Error::WrongPoStatus),
    }
    if *payout == env.current_contract_address() {
        return Err(Error::InvalidAddress);
    }

    // Write, then emit.
    po.payout = payout.clone();
    storage::set_po(env, &po);
    PayoutSet {
        po_id,
        payout: payout.clone(),
        version: EVENT_VERSION,
    }
    .publish(env);
    Ok(())
}
