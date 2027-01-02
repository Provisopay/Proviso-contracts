//! The seller submits a delivery. Task: C-11. Allowed while frozen.
//!
//! No new delivery after the deadline, so a seller cannot block closing
//! with endless claims. Late goods need `extend_deadline` first.

use soroban_sdk::{Address, BytesN, Env, Vec};

use crate::errors::Error;
use crate::events::{DeliverySubmitted, EVENT_VERSION};
use crate::order::{last_delivery, now, require_status};
use crate::roles;
use crate::storage;
use crate::types::{Delivery, DeliveryStatus, PoStatus};

pub fn submit(
    env: &Env,
    seller: &Address,
    po_id: u64,
    claimed: &Vec<u64>,
    evidence_hash: &BytesN<32>,
) -> Result<u32, Error> {
    // Authorize.
    seller.require_auth();
    let mut po = storage::po(env, po_id)?;
    roles::require_party(seller, &po.seller)?;

    // Validate.
    require_status(&po, PoStatus::Active)?;
    let now = now(env);
    if now >= po.delivery_deadline {
        return Err(Error::DeadlinePassed);
    }
    if let Some(mut last) = last_delivery(env, &po)? {
        match last.status {
            DeliveryStatus::Final => {}
            // Submitting waives the contest, whether or not its window is open.
            DeliveryStatus::Contestable => {
                last.status = DeliveryStatus::Final;
                storage::set_delivery(env, &last);
            }
            DeliveryStatus::Submitted | DeliveryStatus::Escalated => {
                return Err(Error::DeliveryUnresolved);
            }
        }
    }
    if claimed.len() != po.lines.len() {
        return Err(Error::InvalidQuantities);
    }
    let mut any = false;
    let mut accepted: Vec<u64> = Vec::new(env);
    for (i, line) in po.lines.iter().enumerate() {
        let claim = claimed.get(i as u32).ok_or(Error::InvalidQuantities)?;
        let remaining = line
            .quantity
            .checked_sub(line.accepted)
            .ok_or(Error::Overflow)?;
        if claim > remaining {
            return Err(Error::InvalidQuantities);
        }
        any |= claim > 0;
        accepted.push_back(0);
    }
    if !any {
        return Err(Error::InvalidQuantities);
    }

    // Calculate.
    let number = po.delivery_count.checked_add(1).ok_or(Error::Overflow)?;
    let inspection_ends_at = now.checked_add(po.inspection_secs).ok_or(Error::Overflow)?;
    let delivery = Delivery {
        po_id,
        number,
        claimed: claimed.clone(),
        accepted,
        evidence_hash: evidence_hash.clone(),
        review_hash: None,
        inspection_ends_at,
        contest_ends_at: None,
        status: DeliveryStatus::Submitted,
    };
    po.delivery_count = number;

    // Write, then emit.
    storage::set_delivery(env, &delivery);
    storage::set_po(env, &po);
    DeliverySubmitted {
        po_id,
        number,
        claimed: claimed.clone(),
        evidence_hash: evidence_hash.clone(),
        version: EVENT_VERSION,
    }
    .publish(env);
    Ok(number)
}
