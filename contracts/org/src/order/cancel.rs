//! Cancel before the seller acknowledges, or the seller declines. Task: C-10.
//!
//! Leaving Approved releases the reserved total to the same budget in the
//! same transaction. Allowed while frozen.

use soroban_sdk::{Address, Env};

use crate::errors::Error;
use crate::events::{PoCancelled, EVENT_VERSION};
use crate::order::close::release_unpaid;
use crate::roles;
use crate::storage;
use crate::types::{role, PoStatus, PurchaseOrder};

fn cancel_inner(env: &Env, mut po: PurchaseOrder) -> Result<(), Error> {
    // Validate.
    if po.status != PoStatus::Pending && po.status != PoStatus::Approved {
        return Err(Error::WrongPoStatus);
    }

    // Calculate and write. A Pending order releases nothing.
    let (released, budget) = release_unpaid(env, &po)?;
    po.status = PoStatus::Cancelled;
    storage::set_po(env, &po);
    storage::set_budget(env, &budget);

    // Emit.
    PoCancelled {
        po_id: po.id,
        budget_id: po.budget_id,
        released,
        available: budget.available,
        reserved: budget.reserved,
        version: EVENT_VERSION,
    }
    .publish(env);
    Ok(())
}

/// The order's own requester (still holding the role) or Finance.
pub fn cancel(env: &Env, caller: &Address, po_id: u64) -> Result<(), Error> {
    caller.require_auth();
    let po = storage::po(env, po_id)?;
    let own = *caller == po.requester && roles::has_role(env, caller, role::REQUESTER);
    if !own && !roles::has_role(env, caller, role::FINANCE) {
        return Err(Error::NotAuthorized);
    }
    cancel_inner(env, po)
}

/// The seller turns an Approved order down.
pub fn decline(env: &Env, seller: &Address, po_id: u64) -> Result<(), Error> {
    seller.require_auth();
    let po = storage::po(env, po_id)?;
    roles::require_party(seller, &po.seller)?;
    if po.status != PoStatus::Approved {
        return Err(Error::WrongPoStatus);
    }
    cancel_inner(env, po)
}
