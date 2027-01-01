//! Order submission, approval, acknowledgement and closing.
//! Design: section 5.6. Tasks: C-09, C-10, C-14.

pub mod acknowledge;
pub mod amend;
pub mod approve;
pub mod cancel;
pub mod close;
pub mod receiver;
pub mod submit;

use soroban_sdk::Env;

use crate::errors::Error;
use crate::storage;
use crate::types::{Delivery, DeliveryStatus, PoStatus, PurchaseOrder};

/// Seconds since the epoch of the current ledger.
pub fn now(env: &Env) -> u64 {
    env.ledger().timestamp()
}

pub fn require_status(po: &PurchaseOrder, status: PoStatus) -> Result<(), Error> {
    if po.status == status {
        Ok(())
    } else {
        Err(Error::WrongPoStatus)
    }
}

/// The latest delivery of the order, if it has one.
pub fn last_delivery(env: &Env, po: &PurchaseOrder) -> Result<Option<Delivery>, Error> {
    if po.delivery_count == 0 {
        return Ok(None);
    }
    storage::delivery(env, po.id, po.delivery_count).map(Some)
}

/// True when the delivery still blocks closing: Submitted, Escalated, or
/// Contestable with its window open. An expired Contestable delivery counts
/// as Final without a transaction.
pub fn is_unresolved(env: &Env, delivery: &Delivery) -> bool {
    match delivery.status {
        DeliveryStatus::Submitted | DeliveryStatus::Escalated => true,
        DeliveryStatus::Contestable => match delivery.contest_ends_at {
            Some(ends_at) => now(env) < ends_at,
            None => true,
        },
        DeliveryStatus::Final => false,
    }
}

/// True when every line is fully accepted.
pub fn all_accepted(po: &PurchaseOrder) -> bool {
    po.lines.iter().all(|line| line.accepted == line.quantity)
}
