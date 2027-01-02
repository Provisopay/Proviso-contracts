//! Closing an Active order. Task: C-14. Allowed while frozen.
//!
//! Closing returns the unpaid reserved money to the same budget and keeps
//! payments already made. Three ways in: every line accepted (automatic),
//! Finance after the deadline with nothing unresolved, or the seller at any
//! time.

use soroban_sdk::{Address, Env};

use crate::errors::Error;
use crate::events::{PoClosed, EVENT_VERSION};
use crate::order::{is_unresolved, last_delivery, now, require_status};
use crate::roles;
use crate::storage;
use crate::types::{role, Budget, DeliveryStatus, PoStatus, PurchaseOrder};

/// Move the order's unpaid reserved amount back to available. Returns the
/// amount and the updated budget, not yet written. Pending orders have
/// nothing reserved.
pub fn release_unpaid(env: &Env, po: &PurchaseOrder) -> Result<(i128, Budget), Error> {
    let mut budget = storage::budget(env, po.budget_id)?;
    let unpaid = match po.status {
        PoStatus::Approved | PoStatus::Active => {
            po.total.checked_sub(po.paid).ok_or(Error::Overflow)?
        }
        _ => 0,
    };
    if unpaid < 0 || budget.reserved < unpaid {
        return Err(Error::Overflow);
    }
    budget.reserved = budget.reserved.checked_sub(unpaid).ok_or(Error::Overflow)?;
    budget.available = budget
        .available
        .checked_add(unpaid)
        .ok_or(Error::Overflow)?;
    Ok((unpaid, budget))
}

/// Write the order as Closed, release unpaid money and emit `po_closed`.
pub fn close_order(env: &Env, mut po: PurchaseOrder) -> Result<(), Error> {
    let (released, budget) = release_unpaid(env, &po)?;
    po.status = PoStatus::Closed;
    storage::set_po(env, &po);
    storage::set_budget(env, &budget);
    PoClosed {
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

/// Finance closes after the deadline when no delivery is unresolved. An
/// expired Contestable delivery is made Final on the way.
pub fn close(env: &Env, caller: &Address, po_id: u64) -> Result<(), Error> {
    // Authorize.
    caller.require_auth();
    roles::require_role(env, caller, role::FINANCE)?;
    let po = storage::po(env, po_id)?;

    // Validate.
    require_status(&po, PoStatus::Active)?;
    if now(env) < po.delivery_deadline {
        return Err(Error::DeadlineNotPassed);
    }
    if let Some(mut delivery) = last_delivery(env, &po)? {
        if is_unresolved(env, &delivery) {
            return Err(Error::DeliveryUnresolved);
        }
        if delivery.status != DeliveryStatus::Final {
            delivery.status = DeliveryStatus::Final;
            storage::set_delivery(env, &delivery);
        }
    }

    // Write, then emit.
    close_order(env, po)
}

/// The seller gives up the rest of the order. Any open delivery ends at its
/// current accepted amounts, including an escalated one.
pub fn seller_close(env: &Env, seller: &Address, po_id: u64) -> Result<(), Error> {
    // Authorize.
    seller.require_auth();
    let po = storage::po(env, po_id)?;
    roles::require_party(seller, &po.seller)?;

    // Validate.
    require_status(&po, PoStatus::Active)?;
    if let Some(mut delivery) = last_delivery(env, &po)? {
        if delivery.status != DeliveryStatus::Final {
            delivery.status = DeliveryStatus::Final;
            storage::set_delivery(env, &delivery);
        }
    }

    // Write, then emit.
    close_order(env, po)
}
