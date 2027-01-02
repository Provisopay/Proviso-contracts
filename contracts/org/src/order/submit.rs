//! Submit an order. Task: C-09.
//!
//! Nothing is reserved here. Terms are fixed at submission: lines, total,
//! approvals needed, windows and the parties.

use soroban_sdk::{Address, Env, Vec};

use crate::errors::Error;
use crate::events::{PoSubmitted, EVENT_VERSION};
use crate::order::now;
use crate::roles;
use crate::storage;
use crate::types::{
    role, Line, LineInput, PoInput, PoStatus, PurchaseOrder, Tier, MAX_DEADLINE_SECS, MAX_LINES,
};

/// The total of the lines, checked.
pub fn total_of(lines: &Vec<LineInput>) -> Result<i128, Error> {
    if lines.is_empty() || lines.len() > MAX_LINES {
        return Err(Error::InvalidLines);
    }
    let mut total: i128 = 0;
    for line in lines.iter() {
        if line.quantity == 0 || line.unit_price <= 0 {
            return Err(Error::InvalidLines);
        }
        let amount = i128::from(line.quantity)
            .checked_mul(line.unit_price)
            .ok_or(Error::Overflow)?;
        total = total.checked_add(amount).ok_or(Error::Overflow)?;
    }
    Ok(total)
}

/// Approvals needed for a total: the first tier that covers it. Above the
/// top tier the order cannot be placed.
pub fn approvals_for(tiers: &Vec<Tier>, total: i128) -> Result<u32, Error> {
    for tier in tiers.iter() {
        if total <= tier.max_amount {
            return Ok(tier.approvals);
        }
    }
    Err(Error::AboveTopTier)
}

/// `now < approval_expires_at < delivery_deadline <= now + 365 days`.
pub fn validate_times(
    env: &Env,
    approval_expires_at: u64,
    delivery_deadline: u64,
) -> Result<(), Error> {
    let now = now(env);
    let latest = now.checked_add(MAX_DEADLINE_SECS).ok_or(Error::Overflow)?;
    if approval_expires_at <= now
        || delivery_deadline <= approval_expires_at
        || delivery_deadline > latest
    {
        return Err(Error::InvalidTime);
    }
    Ok(())
}

pub fn submit(env: &Env, caller: &Address, input: &PoInput) -> Result<u64, Error> {
    // Authorize.
    caller.require_auth();
    roles::require_role(env, caller, role::REQUESTER)?;

    // Validate.
    let config = storage::config(env)?;
    if config.frozen {
        return Err(Error::Frozen);
    }
    let budget = storage::budget(env, input.budget_id)?;
    if !budget.active {
        return Err(Error::BudgetInactive);
    }
    let total = total_of(&input.lines)?;
    let approvals_needed = approvals_for(&config.tiers, total)?;
    validate_times(env, input.approval_expires_at, input.delivery_deadline)?;
    roles::check_outside_parties(env, &input.seller, &input.arbiter)?;
    roles::require_role(env, &input.receiver, role::RECEIVER)?;
    if input.receiver == *caller {
        return Err(Error::RoleConflict);
    }

    // Calculate.
    let id = storage::next_po_id(env)?;
    let mut lines: Vec<Line> = Vec::new(env);
    for line in input.lines.iter() {
        lines.push_back(Line {
            quantity: line.quantity,
            unit_price: line.unit_price,
            accepted: 0,
        });
    }
    let po = PurchaseOrder {
        id,
        budget_id: input.budget_id,
        requester: caller.clone(),
        receiver: input.receiver.clone(),
        seller: input.seller.clone(),
        payout: input.seller.clone(),
        arbiter: input.arbiter.clone(),
        pending_arbiter: None,
        lines,
        total,
        paid: 0,
        refunded: 0,
        approvals_needed,
        approvals: Vec::new(env),
        approval_expires_at: input.approval_expires_at,
        delivery_deadline: input.delivery_deadline,
        inspection_secs: config.inspection_secs,
        contest_secs: config.contest_secs,
        metadata_hash: input.metadata_hash.clone(),
        status: PoStatus::Pending,
        delivery_count: 0,
    };

    // Write, then emit.
    storage::set_po(env, &po);
    PoSubmitted {
        po_id: id,
        budget_id: input.budget_id,
        requester: caller.clone(),
        seller: input.seller.clone(),
        total,
        metadata_hash: input.metadata_hash.clone(),
        version: EVENT_VERSION,
    }
    .publish(env);
    Ok(id)
}
