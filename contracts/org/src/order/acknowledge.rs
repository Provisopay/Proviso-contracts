//! The seller accepts an Approved order. Task: C-10. Allowed while frozen.

use soroban_sdk::{Address, Env};

use crate::errors::Error;
use crate::events::{PoAcknowledged, EVENT_VERSION};
use crate::order::{now, require_status};
use crate::roles;
use crate::storage;
use crate::types::PoStatus;

pub fn acknowledge(env: &Env, seller: &Address, po_id: u64) -> Result<(), Error> {
    // Authorize.
    seller.require_auth();
    let mut po = storage::po(env, po_id)?;
    roles::require_party(seller, &po.seller)?;

    // Validate. Separation is rechecked: neither outside party became a member.
    require_status(&po, PoStatus::Approved)?;
    if now(env) >= po.delivery_deadline {
        return Err(Error::DeadlinePassed);
    }
    roles::check_outside_parties(env, &po.seller, &po.arbiter)?;

    // Write, then emit.
    po.status = PoStatus::Active;
    storage::set_po(env, &po);
    PoAcknowledged {
        po_id,
        version: EVENT_VERSION,
    }
    .publish(env);
    Ok(())
}
