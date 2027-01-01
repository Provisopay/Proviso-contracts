//! The seller sends a delivery to the arbiter, or drops the dispute.
//! Task: C-12. Allowed while frozen.
//!
//! Silence never pays: a receiver who misses the inspection window only
//! lets the seller escalate.

use soroban_sdk::{Address, Env};

use crate::errors::Error;
use crate::events::{DeliveryEscalated, DisputeDropped, EVENT_VERSION};
use crate::order::{last_delivery, now, require_status};
use crate::roles;
use crate::storage;
use crate::types::{DeliveryStatus, PoStatus};

pub fn escalate(env: &Env, seller: &Address, po_id: u64) -> Result<(), Error> {
    // Authorize.
    seller.require_auth();
    let po = storage::po(env, po_id)?;
    roles::require_party(seller, &po.seller)?;

    // Validate.
    require_status(&po, PoStatus::Active)?;
    let mut delivery = last_delivery(env, &po)?.ok_or(Error::DeliveryNotFound)?;
    let now = now(env);
    match delivery.status {
        DeliveryStatus::Submitted => {
            if now < delivery.inspection_ends_at {
                return Err(Error::InspectionStillOpen);
            }
        }
        DeliveryStatus::Contestable => {
            let ends_at = delivery.contest_ends_at.ok_or(Error::WrongDeliveryStatus)?;
            if now >= ends_at {
                return Err(Error::ContestWindowClosed);
            }
        }
        DeliveryStatus::Escalated | DeliveryStatus::Final => {
            return Err(Error::WrongDeliveryStatus);
        }
    }

    // Write, then emit.
    delivery.status = DeliveryStatus::Escalated;
    storage::set_delivery(env, &delivery);
    DeliveryEscalated {
        po_id,
        number: delivery.number,
        version: EVENT_VERSION,
    }
    .publish(env);
    Ok(())
}

/// The seller ends an escalated or contestable delivery at its current
/// accepted amounts. Nothing is paid.
pub fn drop_dispute(env: &Env, seller: &Address, po_id: u64) -> Result<(), Error> {
    // Authorize.
    seller.require_auth();
    let po = storage::po(env, po_id)?;
    roles::require_party(seller, &po.seller)?;

    // Validate.
    require_status(&po, PoStatus::Active)?;
    let mut delivery = last_delivery(env, &po)?.ok_or(Error::DeliveryNotFound)?;
    match delivery.status {
        DeliveryStatus::Escalated | DeliveryStatus::Contestable => {}
        DeliveryStatus::Submitted | DeliveryStatus::Final => {
            return Err(Error::WrongDeliveryStatus);
        }
    }

    // Write, then emit.
    delivery.status = DeliveryStatus::Final;
    storage::set_delivery(env, &delivery);
    DisputeDropped {
        po_id,
        number: delivery.number,
        version: EVENT_VERSION,
    }
    .publish(env);
    Ok(())
}
