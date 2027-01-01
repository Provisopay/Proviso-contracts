//! Delivery, review and disputes. Design: section 5.7.
//! Tasks: C-11, C-12, C-13.

pub mod arbiter;
pub mod escalate;
pub mod raise;
pub mod resolve;
pub mod review;
pub mod submit;

use soroban_sdk::Env;

use crate::errors::Error;
use crate::order::{all_accepted, close::close_order, last_delivery, require_status};
use crate::storage;
use crate::types::{Delivery, DeliveryStatus, PoStatus, PurchaseOrder};

/// The order's latest delivery, which must exist and have this status.
pub fn open_delivery(
    env: &Env,
    po: &PurchaseOrder,
    status: DeliveryStatus,
) -> Result<Delivery, Error> {
    require_status(po, PoStatus::Active)?;
    let delivery = last_delivery(env, po)?.ok_or(Error::DeliveryNotFound)?;
    if delivery.status != status {
        return Err(Error::WrongDeliveryStatus);
    }
    Ok(delivery)
}

/// True when every claimed quantity of the delivery is accepted.
pub fn fully_accepted(delivery: &Delivery) -> bool {
    delivery
        .claimed
        .iter()
        .zip(delivery.accepted.iter())
        .all(|(claimed, accepted)| claimed == accepted)
}

/// After a payment: an order with every line accepted closes by itself.
pub fn close_if_complete(env: &Env, po_id: u64) -> Result<(), Error> {
    let po = storage::po(env, po_id)?;
    if po.status == PoStatus::Active && all_accepted(&po) {
        close_order(env, po)?;
    }
    Ok(())
}
