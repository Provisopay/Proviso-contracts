//! Approve or reject a pending order. Task: C-09.
//!
//! The final approval reserves the whole total or the call fails and
//! changes nothing, including the approval itself.

use soroban_sdk::{Address, Env};

use crate::errors::Error;
use crate::events::{PoApproved, PoRejected, PoReserved, EVENT_VERSION};
use crate::order::{now, require_status};
use crate::roles;
use crate::storage;
use crate::types::PoStatus;

pub fn approve(env: &Env, caller: &Address, po_id: u64) -> Result<(), Error> {
    // Authorize.
    caller.require_auth();
    let mut po = storage::po(env, po_id)?;
    roles::check_approver(env, &po, caller)?;

    // Validate.
    if storage::config(env)?.frozen {
        return Err(Error::Frozen);
    }
    require_status(&po, PoStatus::Pending)?;
    if now(env) >= po.approval_expires_at {
        return Err(Error::ApprovalExpired);
    }
    if po.approvals.contains(caller) {
        return Err(Error::AlreadyApproved);
    }

    // Record the approval. Only approvers who still hold the role count.
    po.approvals.push_back(caller.clone());
    let live = roles::live_approvals(env, &po);
    if live < po.approvals_needed {
        storage::set_po(env, &po);
        PoApproved {
            po_id,
            approver: caller.clone(),
            version: EVENT_VERSION,
        }
        .publish(env);
        return Ok(());
    }

    // Final approval: reserve everything or fail.
    let mut budget = storage::budget(env, po.budget_id)?;
    if !budget.active {
        return Err(Error::BudgetInactive);
    }
    if budget.available < po.total {
        return Err(Error::InsufficientBudget);
    }
    budget.available = budget
        .available
        .checked_sub(po.total)
        .ok_or(Error::Overflow)?;
    budget.reserved = budget
        .reserved
        .checked_add(po.total)
        .ok_or(Error::Overflow)?;
    po.status = PoStatus::Approved;

    // Write, then emit.
    storage::set_po(env, &po);
    storage::set_budget(env, &budget);
    PoApproved {
        po_id,
        approver: caller.clone(),
        version: EVENT_VERSION,
    }
    .publish(env);
    PoReserved {
        po_id,
        budget_id: po.budget_id,
        amount: po.total,
        available: budget.available,
        reserved: budget.reserved,
        version: EVENT_VERSION,
    }
    .publish(env);
    Ok(())
}

/// Any eligible approver ends a Pending order. Nothing was reserved.
pub fn reject(env: &Env, caller: &Address, po_id: u64) -> Result<(), Error> {
    caller.require_auth();
    let mut po = storage::po(env, po_id)?;
    roles::check_approver(env, &po, caller)?;
    require_status(&po, PoStatus::Pending)?;

    po.status = PoStatus::Rejected;
    storage::set_po(env, &po);
    PoRejected {
        po_id,
        approver: caller.clone(),
        version: EVENT_VERSION,
    }
    .publish(env);
    Ok(())
}
