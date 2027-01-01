//! Admin pays more of an escalated claim without waiting for the arbiter.
//! Task: C-12. Allowed while frozen.
//!
//! The delivery stays Escalated unless every line now equals its claim. An
//! Admin who requested the order cannot use this.

use soroban_sdk::{Address, Env, Vec};

use crate::delivery::{close_if_complete, fully_accepted, open_delivery};
use crate::errors::Error;
use crate::events::{AcceptanceRaised, EVENT_VERSION};
use crate::payment::pay_accepted;
use crate::roles;
use crate::storage;
use crate::types::{role, DeliveryStatus};

pub fn raise_acceptance(
    env: &Env,
    caller: &Address,
    po_id: u64,
    accepted: &Vec<u64>,
) -> Result<(), Error> {
    // Authorize.
    caller.require_auth();
    roles::require_role(env, caller, role::ADMIN)?;
    let mut po = storage::po(env, po_id)?;
    if *caller == po.requester {
        return Err(Error::RoleConflict);
    }

    // Validate.
    let mut delivery = open_delivery(env, &po, DeliveryStatus::Escalated)?;
    let before = delivery.accepted.clone();
    if accepted.len() != before.len() {
        return Err(Error::InvalidQuantities);
    }
    let increase = accepted
        .iter()
        .zip(before.iter())
        .any(|(new, old)| new > old);
    if !increase {
        return Err(Error::InvalidQuantities);
    }

    // Write state, transfer and emit payment_made.
    pay_accepted(env, &mut po, &mut delivery, accepted)?;
    if fully_accepted(&delivery) {
        delivery.status = DeliveryStatus::Final;
        storage::set_delivery(env, &delivery);
    }

    // Emit, then close the order if nothing is left to deliver.
    AcceptanceRaised {
        po_id,
        number: delivery.number,
        accepted: accepted.clone(),
        version: EVENT_VERSION,
    }
    .publish(env);
    close_if_complete(env, po_id)
}
