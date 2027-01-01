//! Create, allocate, deallocate and activate budgets. Design: section 5.4.
//! Task: C-08.
//!
//! Invariant kept by every function here: allocated == available + reserved + spent.

pub mod allocate;
pub mod manage;

use soroban_sdk::Env;

use crate::events::{BudgetChanged, EVENT_VERSION};
use crate::types::Budget;

/// Emit the budget's resulting balances.
pub fn emit_changed(env: &Env, budget: &Budget) {
    BudgetChanged {
        budget_id: budget.id,
        allocated: budget.allocated,
        available: budget.available,
        reserved: budget.reserved,
        spent: budget.spent,
        active: budget.active,
        version: EVENT_VERSION,
    }
    .publish(env);
}
