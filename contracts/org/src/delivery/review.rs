//! The receiver reviews a delivery and accepted items are paid. Task: C-11.
//! Allowed while frozen.
//!
//! Late reviews are allowed until the seller escalates. A receiver who lost
//! the role, or who is the requester or an approver, cannot review.

use soroban_sdk::{Address, BytesN, Env, Vec};

use crate::delivery::{close_if_complete, fully_accepted, open_delivery};
use crate::errors::Error;
use crate::events::{DeliveryReviewed, EVENT_VERSION};
use crate::order::now;
use crate::payment::pay_accepted;
use crate::roles;
use crate::storage;
use crate::types::DeliveryStatus;

pub fn review(
    env: &Env,
    receiver: &Address,
    po_id: u64,
    accepted: &Vec<u64>,
    review_hash: &BytesN<32>,
) -> Result<(), Error> {
    // Authorize.
    receiver.require_auth();
    let mut po = storage::po(env, po_id)?;
    roles::require_party(receiver, &po.receiver)?;
    roles::check_receiver(env, &po, receiver)?;

    // Validate. Quantities are checked in pay_accepted: 0 <= accepted <= claimed.
    let mut delivery = open_delivery(env, &po, DeliveryStatus::Submitted)?;

    // Calculate the delivery's new state.
    delivery.review_hash = Some(review_hash.clone());
    let all = accepted.len() == delivery.claimed.len()
        && accepted
            .iter()
            .zip(delivery.claimed.iter())
            .all(|(a, c)| a == c);
    if all {
        delivery.status = DeliveryStatus::Final;
        delivery.contest_ends_at = None;
    } else {
        delivery.status = DeliveryStatus::Contestable;
        delivery.contest_ends_at = Some(
            now(env)
                .checked_add(po.contest_secs)
                .ok_or(Error::Overflow)?,
        );
    }

    // Write state, transfer and emit payment_made.
    pay_accepted(env, &mut po, &mut delivery, accepted)?;
    debug_assert!(all == fully_accepted(&delivery));

    // Emit, then close the order if nothing is left to deliver.
    DeliveryReviewed {
        po_id,
        number: delivery.number,
        accepted: accepted.clone(),
        version: EVENT_VERSION,
    }
    .publish(env);
    close_if_complete(env, po_id)
}
