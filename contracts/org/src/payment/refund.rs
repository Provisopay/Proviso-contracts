//! Refund: the seller returns paid money to the order's budget. Task: C-14.
//!
//! Payments cannot be reversed by the buyer. A refund is voluntary, can be
//! partial, can add up to the full payment over several calls, and is
//! allowed after the order closes. It never reopens an order.

use soroban_sdk::{Address, Env};

use crate::errors::Error;
use crate::events::{Refunded, EVENT_VERSION};
use crate::payment::transfer_in;
use crate::roles;
use crate::storage;

pub fn refund(env: &Env, seller: &Address, po_id: u64, amount: i128) -> Result<(), Error> {
    // Authorize.
    seller.require_auth();
    let mut po = storage::po(env, po_id)?;
    roles::require_party(seller, &po.seller)?;

    // Validate: works while frozen, on any order status, on inactive budgets.
    if amount <= 0 {
        return Err(Error::InvalidAmount);
    }
    let refundable = po.paid.checked_sub(po.refunded).ok_or(Error::Overflow)?;
    if amount > refundable {
        return Err(Error::RefundTooLarge);
    }

    // Calculate: spent -> available, custody rises, allocated unchanged.
    let mut budget = storage::budget(env, po.budget_id)?;
    let mut treasury = storage::treasury(env);
    budget.spent = budget.spent.checked_sub(amount).ok_or(Error::Overflow)?;
    budget.available = budget
        .available
        .checked_add(amount)
        .ok_or(Error::Overflow)?;
    treasury.custody = treasury
        .custody
        .checked_add(amount)
        .ok_or(Error::Overflow)?;
    po.refunded = po.refunded.checked_add(amount).ok_or(Error::Overflow)?;

    // Write state.
    storage::set_po(env, &po);
    storage::set_budget(env, &budget);
    storage::set_treasury(env, &treasury);

    // Transfer, then emit.
    transfer_in(env, seller, amount)?;
    Refunded {
        po_id,
        budget_id: po.budget_id,
        amount,
        available: budget.available,
        spent: budget.spent,
        version: EVENT_VERSION,
    }
    .publish(env);
    Ok(())
}
