//! The only code that pays a seller, plus refunds. Design: section 5.9.
//! Tasks: C-11, C-14.
//!
//! `pay_accepted()` is the single path for item payments. Review, resolve
//! and raised acceptance all call it with the new accepted totals per line.

pub mod refund;

use soroban_sdk::{token, Address, Env, Vec};

use crate::errors::Error;
use crate::events::{PaymentMade, EVENT_VERSION};
use crate::storage;
use crate::types::{Delivery, Line, PurchaseOrder};

/// Client for the organization's token.
pub fn token_client(env: &Env) -> Result<token::TokenClient<'_>, Error> {
    let config = storage::config(env)?;
    Ok(token::TokenClient::new(env, &config.token))
}

/// Move tokens out of the contract. Fails if the contract would pay itself.
pub fn transfer_out(env: &Env, to: &Address, amount: i128) -> Result<(), Error> {
    let contract = env.current_contract_address();
    if *to == contract {
        return Err(Error::InvalidAddress);
    }
    token_client(env)?.transfer(&contract, to, &amount);
    Ok(())
}

/// Move tokens into the contract from `from`, who must have authorized it.
pub fn transfer_in(env: &Env, from: &Address, amount: i128) -> Result<(), Error> {
    let contract = env.current_contract_address();
    if *from == contract {
        return Err(Error::InvalidAddress);
    }
    token_client(env)?.transfer(from, &contract, &amount);
    Ok(())
}

/// Pay the seller for newly accepted items of one delivery.
///
/// `new_accepted` holds the accepted total per line for this delivery. Each
/// value must be at least what was already accepted on the delivery and at
/// most what it claimed. Only the increase is paid:
/// `sum((new - old) * unit_price)`.
///
/// The caller sets the delivery's new status and hashes first. This function
/// then writes the order, the delivery, the budget and the treasury, moves
/// the tokens, and emits `payment_made`. The caller emits its own event
/// afterwards. Nothing is transferred or emitted when the increase is zero.
pub fn pay_accepted(
    env: &Env,
    po: &mut PurchaseOrder,
    delivery: &mut Delivery,
    new_accepted: &Vec<u64>,
) -> Result<i128, Error> {
    // Validate and calculate.
    let lines_len = po.lines.len();
    if new_accepted.len() != lines_len || delivery.claimed.len() != lines_len {
        return Err(Error::InvalidQuantities);
    }
    let mut amount: i128 = 0;
    let mut lines: Vec<Line> = Vec::new(env);
    for i in 0..lines_len {
        let line = po.lines.get(i).ok_or(Error::InvalidQuantities)?;
        let old = delivery.accepted.get(i).ok_or(Error::InvalidQuantities)?;
        let new = new_accepted.get(i).ok_or(Error::InvalidQuantities)?;
        let claimed = delivery.claimed.get(i).ok_or(Error::InvalidQuantities)?;
        if new < old || new > claimed {
            return Err(Error::InvalidQuantities);
        }
        let increase = new.checked_sub(old).ok_or(Error::Overflow)?;
        let accepted = line
            .accepted
            .checked_add(increase)
            .ok_or(Error::Overflow)?;
        if accepted > line.quantity {
            return Err(Error::InvalidQuantities);
        }
        let pay = i128::from(increase)
            .checked_mul(line.unit_price)
            .ok_or(Error::Overflow)?;
        amount = amount.checked_add(pay).ok_or(Error::Overflow)?;
        lines.push_back(Line {
            quantity: line.quantity,
            unit_price: line.unit_price,
            accepted,
        });
    }

    let mut budget = storage::budget(env, po.budget_id)?;
    let mut treasury = storage::treasury(env);
    if budget.reserved < amount {
        return Err(Error::InsufficientBudget);
    }
    budget.reserved = budget.reserved.checked_sub(amount).ok_or(Error::Overflow)?;
    budget.spent = budget.spent.checked_add(amount).ok_or(Error::Overflow)?;
    treasury.custody = treasury.custody.checked_sub(amount).ok_or(Error::Overflow)?;
    po.paid = po.paid.checked_add(amount).ok_or(Error::Overflow)?;
    if po.paid > po.total {
        return Err(Error::Overflow);
    }
    po.lines = lines;
    delivery.accepted = new_accepted.clone();

    // Write state.
    storage::set_po(env, po);
    storage::set_delivery(env, delivery);
    storage::set_budget(env, &budget);
    storage::set_treasury(env, &treasury);

    // Transfer, then emit.
    if amount > 0 {
        transfer_out(env, &po.payout, amount)?;
        PaymentMade {
            po_id: po.id,
            budget_id: po.budget_id,
            number: delivery.number,
            to: po.payout.clone(),
            amount,
            reserved: budget.reserved,
            spent: budget.spent,
            version: EVENT_VERSION,
        }
        .publish(env);
    }
    Ok(amount)
}
