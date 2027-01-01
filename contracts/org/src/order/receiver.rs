//! Admin replaces the receiver of an order. Task: C-10.
//!
//! The same separation rules apply as at submission, so a receiver who is
//! the requester or an approver is refused.

use soroban_sdk::{Address, Env};

use crate::errors::Error;
use crate::events::{ReceiverReassigned, EVENT_VERSION};
use crate::roles;
use crate::storage;
use crate::types::{role, PoStatus};

pub fn reassign(env: &Env, caller: &Address, po_id: u64, receiver: &Address) -> Result<(), Error> {
    // Authorize.
    caller.require_auth();
    roles::require_role(env, caller, role::ADMIN)?;
    let mut po = storage::po(env, po_id)?;

    // Validate.
    match po.status {
        PoStatus::Pending | PoStatus::Approved | PoStatus::Active => {}
        _ => return Err(Error::WrongPoStatus),
    }
    roles::check_receiver(env, &po, receiver)?;

    // Write, then emit.
    po.receiver = receiver.clone();
    storage::set_po(env, &po);
    ReceiverReassigned {
        po_id,
        receiver: receiver.clone(),
        version: EVENT_VERSION,
    }
    .publish(env);
    Ok(())
}
