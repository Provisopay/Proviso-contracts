//! The arbiter rules on an escalated delivery. Task: C-12. Allowed while
//! frozen.
//!
//! `already_accepted[i] <= final[i] <= claimed[i]`. Only the increase is
//! paid, through the shared `pay_accepted()`.

use soroban_sdk::{Address, BytesN, Env, Vec};

use crate::delivery::{close_if_complete, open_delivery};
use crate::errors::Error;
use crate::events::{DeliveryResolved, EVENT_VERSION};
use crate::payment::pay_accepted;
use crate::roles;
use crate::storage;
use crate::types::DeliveryStatus;

pub fn resolve(
    env: &Env,
    arbiter: &Address,
    po_id: u64,
    accepted: &Vec<u64>,
    ruling_hash: &BytesN<32>,
) -> Result<(), Error> {
    // Authorize. A replacement arbiter counts only once the seller accepted
    // it. Membership is not rechecked here: an Admin could otherwise block a
    // ruling by making the arbiter a member, and section 5.8 says nothing
    // blocks resolution.
    arbiter.require_auth();
    let mut po = storage::po(env, po_id)?;
    roles::require_party(arbiter, &po.arbiter)?;

    // Validate.
    let mut delivery = open_delivery(env, &po, DeliveryStatus::Escalated)?;

    // Calculate: the ruling is final whatever it accepts.
    delivery.status = DeliveryStatus::Final;
    delivery.contest_ends_at = None;
    delivery.review_hash = Some(ruling_hash.clone());

    // Write state, transfer and emit payment_made.
    pay_accepted(env, &mut po, &mut delivery, accepted)?;

    // Emit, then close the order if nothing is left to deliver.
    DeliveryResolved {
        po_id,
        number: delivery.number,
        accepted: accepted.clone(),
        version: EVENT_VERSION,
    }
    .publish(env);
    close_if_complete(env, po_id)
}
