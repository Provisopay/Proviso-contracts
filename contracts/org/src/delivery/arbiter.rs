//! Replace an order's arbiter: Admin proposes, the seller accepts the same
//! address. Task: C-13. Allowed while frozen.
//!
//! The only joint action in the contract. Naming the address again on
//! acceptance stops an Admin from swapping the proposal after the seller
//! has read it.

use soroban_sdk::{Address, Env};

use crate::errors::Error;
use crate::events::{ArbiterProposed, ArbiterReplaced, EVENT_VERSION};
use crate::roles;
use crate::storage;
use crate::types::{role, PoStatus};

fn require_open(status: PoStatus) -> Result<(), Error> {
    match status {
        PoStatus::Pending | PoStatus::Approved | PoStatus::Active => Ok(()),
        _ => Err(Error::WrongPoStatus),
    }
}

pub fn propose(env: &Env, caller: &Address, po_id: u64, arbiter: &Address) -> Result<(), Error> {
    // Authorize.
    caller.require_auth();
    roles::require_role(env, caller, role::ADMIN)?;
    let mut po = storage::po(env, po_id)?;

    // Validate.
    require_open(po.status)?;
    roles::check_outside_parties(env, &po.seller, arbiter)?;

    // Write, then emit.
    po.pending_arbiter = Some(arbiter.clone());
    storage::set_po(env, &po);
    ArbiterProposed {
        po_id,
        arbiter: arbiter.clone(),
        version: EVENT_VERSION,
    }
    .publish(env);
    Ok(())
}

pub fn accept(env: &Env, seller: &Address, po_id: u64, arbiter: &Address) -> Result<(), Error> {
    // Authorize.
    seller.require_auth();
    let mut po = storage::po(env, po_id)?;
    roles::require_party(seller, &po.seller)?;

    // Validate.
    require_open(po.status)?;
    match &po.pending_arbiter {
        Some(pending) if pending == arbiter => {}
        _ => return Err(Error::ArbiterMismatch),
    }
    roles::check_outside_parties(env, &po.seller, arbiter)?;

    // Write, then emit.
    po.arbiter = arbiter.clone();
    po.pending_arbiter = None;
    storage::set_po(env, &po);
    ArbiterReplaced {
        po_id,
        arbiter: arbiter.clone(),
        version: EVENT_VERSION,
    }
    .publish(env);
    Ok(())
}
