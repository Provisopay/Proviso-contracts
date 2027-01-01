//! Reference model of the accounting rules. Task: C-17.
//!
//! A plain Rust copy of ARCHITECTURE.md section 5.4, written apart from the
//! contract so random tests have an independent answer to compare with. It
//! has no Soroban storage, no roles, no time windows and no token transfers.
//!
//! Every action checks each value before writing any, so a failed action
//! returns a numbered error and leaves the state exactly as it was.
//! All arithmetic is checked `i128` (Constraints M6, M7).

use std::collections::BTreeMap;

pub type BudgetId = u32;
pub type OrderId = u32;

/// Numbered errors. Numbers are never reused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModelError {
    /// A checked operation overflowed `i128`.
    Overflow = 1,
    /// An amount was zero or below.
    AmountNotPositive = 2,
    /// The budget does not exist.
    UnknownBudget = 3,
    /// The order does not exist.
    UnknownOrder = 4,
    /// `unallocated` is smaller than the amount.
    InsufficientUnallocated = 5,
    /// `available` is smaller than the amount.
    InsufficientAvailable = 6,
    /// The order is already closed.
    OrderNotOpen = 7,
    /// A payment would exceed `total - paid`.
    PayExceedsUnpaid = 8,
    /// A refund would exceed `paid - refunded`.
    RefundExceedsPaid = 9,
}

/// One broken equation from section 5.4, with the numbers that broke it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Violation {
    Negative {
        what: &'static str,
        id: Option<u32>,
        value: i128,
    },
    SumOverflow {
        what: &'static str,
    },
    /// `allocated != available + reserved + spent`.
    BudgetAllocated {
        budget: BudgetId,
        allocated: i128,
        expected: i128,
    },
    /// `reserved != sum(total - paid)` over open orders.
    BudgetReserved {
        budget: BudgetId,
        reserved: i128,
        expected: i128,
    },
    /// `spent != sum(paid - refunded)` over all orders.
    BudgetSpent {
        budget: BudgetId,
        spent: i128,
        expected: i128,
    },
    /// `custody != unallocated + sum(available + reserved)`.
    Custody {
        custody: i128,
        expected: i128,
    },
    OrderBudgetMissing {
        order: OrderId,
        budget: BudgetId,
    },
    /// `paid > total`.
    OrderPaidOverTotal {
        order: OrderId,
    },
    /// `refunded > paid`.
    OrderRefundedOverPaid {
        order: OrderId,
    },
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Treasury {
    pub unallocated: i128,
    pub custody: i128,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Budget {
    pub allocated: i128,
    pub available: i128,
    pub reserved: i128,
    pub spent: i128,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OrderStatus {
    /// Approved or Active in the contract: its unpaid total is reserved.
    Open,
    /// Closed or Cancelled: nothing is reserved, payments stay.
    Closed,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Order {
    pub budget_id: BudgetId,
    pub total: i128,
    pub paid: i128,
    pub refunded: i128,
    pub status: OrderStatus,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Model {
    pub treasury: Treasury,
    pub budgets: BTreeMap<BudgetId, Budget>,
    pub orders: BTreeMap<OrderId, Order>,
}

fn add(a: i128, b: i128) -> Result<i128, ModelError> {
    a.checked_add(b).ok_or(ModelError::Overflow)
}

fn sub(a: i128, b: i128) -> Result<i128, ModelError> {
    a.checked_sub(b).ok_or(ModelError::Overflow)
}

fn positive(amount: i128) -> Result<(), ModelError> {
    if amount > 0 {
        Ok(())
    } else {
        Err(ModelError::AmountNotPositive)
    }
}

impl Model {
    /// Deposit x: unallocated +x, custody +x.
    pub fn deposit(&mut self, amount: i128) -> Result<(), ModelError> {
        positive(amount)?;
        let unallocated = add(self.treasury.unallocated, amount)?;
        let custody = add(self.treasury.custody, amount)?;
        self.treasury.unallocated = unallocated;
        self.treasury.custody = custody;
        Ok(())
    }

    /// A new empty budget. Ids are dense, starting at zero.
    pub fn create_budget(&mut self) -> BudgetId {
        let id = self.budgets.len() as BudgetId;
        self.budgets.insert(id, Budget::default());
        id
    }

    /// Allocate x: unallocated -x, available +x, allocated +x.
    pub fn allocate(&mut self, budget_id: BudgetId, amount: i128) -> Result<(), ModelError> {
        positive(amount)?;
        let budget = self
            .budgets
            .get(&budget_id)
            .ok_or(ModelError::UnknownBudget)?;
        if self.treasury.unallocated < amount {
            return Err(ModelError::InsufficientUnallocated);
        }
        let unallocated = sub(self.treasury.unallocated, amount)?;
        let available = add(budget.available, amount)?;
        let allocated = add(budget.allocated, amount)?;
        let budget = self.budget_mut(budget_id)?;
        budget.available = available;
        budget.allocated = allocated;
        self.treasury.unallocated = unallocated;
        Ok(())
    }

    /// Deallocate x: unallocated +x, available -x, allocated -x.
    pub fn deallocate(&mut self, budget_id: BudgetId, amount: i128) -> Result<(), ModelError> {
        positive(amount)?;
        let budget = self
            .budgets
            .get(&budget_id)
            .ok_or(ModelError::UnknownBudget)?;
        if budget.available < amount {
            return Err(ModelError::InsufficientAvailable);
        }
        let unallocated = add(self.treasury.unallocated, amount)?;
        let available = sub(budget.available, amount)?;
        let allocated = sub(budget.allocated, amount)?;
        let budget = self.budget_mut(budget_id)?;
        budget.available = available;
        budget.allocated = allocated;
        self.treasury.unallocated = unallocated;
        Ok(())
    }

    /// Reserve (final approval): creates an open order, available -total,
    /// reserved +total. Fails if the budget is short.
    pub fn reserve(&mut self, budget_id: BudgetId, total: i128) -> Result<OrderId, ModelError> {
        positive(total)?;
        let budget = self
            .budgets
            .get(&budget_id)
            .ok_or(ModelError::UnknownBudget)?;
        if budget.available < total {
            return Err(ModelError::InsufficientAvailable);
        }
        let available = sub(budget.available, total)?;
        let reserved = add(budget.reserved, total)?;
        let order_id = self.orders.len() as OrderId;
        let budget = self.budget_mut(budget_id)?;
        budget.available = available;
        budget.reserved = reserved;
        self.orders.insert(
            order_id,
            Order {
                budget_id,
                total,
                paid: 0,
                refunded: 0,
                status: OrderStatus::Open,
            },
        );
        Ok(order_id)
    }

    /// Pay x: reserved -x, spent +x, custody -x, order paid +x.
    /// Cannot exceed `total - paid`. The order must be open.
    pub fn pay(&mut self, order_id: OrderId, amount: i128) -> Result<(), ModelError> {
        positive(amount)?;
        let order = self.orders.get(&order_id).ok_or(ModelError::UnknownOrder)?;
        if order.status != OrderStatus::Open {
            return Err(ModelError::OrderNotOpen);
        }
        let unpaid = sub(order.total, order.paid)?;
        if amount > unpaid {
            return Err(ModelError::PayExceedsUnpaid);
        }
        let budget_id = order.budget_id;
        let budget = self
            .budgets
            .get(&budget_id)
            .ok_or(ModelError::UnknownBudget)?;
        let reserved = sub(budget.reserved, amount)?;
        let spent = add(budget.spent, amount)?;
        let custody = sub(self.treasury.custody, amount)?;
        let paid = add(order.paid, amount)?;
        let budget = self.budget_mut(budget_id)?;
        budget.reserved = reserved;
        budget.spent = spent;
        self.treasury.custody = custody;
        self.order_mut(order_id)?.paid = paid;
        Ok(())
    }

    /// Cancel or close: unpaid reserved returns to available and the order
    /// closes. Payments already made stay.
    pub fn release(&mut self, order_id: OrderId) -> Result<(), ModelError> {
        let order = self.orders.get(&order_id).ok_or(ModelError::UnknownOrder)?;
        if order.status != OrderStatus::Open {
            return Err(ModelError::OrderNotOpen);
        }
        let unpaid = sub(order.total, order.paid)?;
        let budget_id = order.budget_id;
        let budget = self
            .budgets
            .get(&budget_id)
            .ok_or(ModelError::UnknownBudget)?;
        let reserved = sub(budget.reserved, unpaid)?;
        let available = add(budget.available, unpaid)?;
        let budget = self.budget_mut(budget_id)?;
        budget.reserved = reserved;
        budget.available = available;
        self.order_mut(order_id)?.status = OrderStatus::Closed;
        Ok(())
    }

    /// Refund x: available +x, spent -x, custody +x, order refunded +x.
    /// Cannot exceed `paid - refunded`. Allowed after close; never reopens.
    pub fn refund(&mut self, order_id: OrderId, amount: i128) -> Result<(), ModelError> {
        positive(amount)?;
        let order = self.orders.get(&order_id).ok_or(ModelError::UnknownOrder)?;
        let refundable = sub(order.paid, order.refunded)?;
        if amount > refundable {
            return Err(ModelError::RefundExceedsPaid);
        }
        let budget_id = order.budget_id;
        let budget = self
            .budgets
            .get(&budget_id)
            .ok_or(ModelError::UnknownBudget)?;
        let available = add(budget.available, amount)?;
        let spent = sub(budget.spent, amount)?;
        let custody = add(self.treasury.custody, amount)?;
        let refunded = add(order.refunded, amount)?;
        let budget = self.budget_mut(budget_id)?;
        budget.available = available;
        budget.spent = spent;
        self.treasury.custody = custody;
        self.order_mut(order_id)?.refunded = refunded;
        Ok(())
    }

    /// Withdraw x: unallocated -x, custody -x.
    pub fn withdraw(&mut self, amount: i128) -> Result<(), ModelError> {
        positive(amount)?;
        if self.treasury.unallocated < amount {
            return Err(ModelError::InsufficientUnallocated);
        }
        let unallocated = sub(self.treasury.unallocated, amount)?;
        let custody = sub(self.treasury.custody, amount)?;
        self.treasury.unallocated = unallocated;
        self.treasury.custody = custody;
        Ok(())
    }

    /// Every equation in ARCHITECTURE.md section 5.4, plus `>= 0` on every value.
    pub fn check_invariants(&self) -> Result<(), Violation> {
        let t = &self.treasury;
        non_negative("unallocated", None, t.unallocated)?;
        non_negative("custody", None, t.custody)?;

        let mut custody_expected = t.unallocated;
        for (&id, budget) in &self.budgets {
            non_negative("allocated", Some(id), budget.allocated)?;
            non_negative("available", Some(id), budget.available)?;
            non_negative("reserved", Some(id), budget.reserved)?;
            non_negative("spent", Some(id), budget.spent)?;

            let expected = sum3(budget.available, budget.reserved, budget.spent, "allocated")?;
            if budget.allocated != expected {
                return Err(Violation::BudgetAllocated {
                    budget: id,
                    allocated: budget.allocated,
                    expected,
                });
            }

            let mut reserved_expected: i128 = 0;
            let mut spent_expected: i128 = 0;
            for order in self.orders.values().filter(|o| o.budget_id == id) {
                if order.status == OrderStatus::Open {
                    let unpaid = sub(order.total, order.paid)
                        .map_err(|_| Violation::SumOverflow { what: "reserved" })?;
                    reserved_expected = add(reserved_expected, unpaid)
                        .map_err(|_| Violation::SumOverflow { what: "reserved" })?;
                }
                let net = sub(order.paid, order.refunded)
                    .map_err(|_| Violation::SumOverflow { what: "spent" })?;
                spent_expected = add(spent_expected, net)
                    .map_err(|_| Violation::SumOverflow { what: "spent" })?;
            }
            if budget.reserved != reserved_expected {
                return Err(Violation::BudgetReserved {
                    budget: id,
                    reserved: budget.reserved,
                    expected: reserved_expected,
                });
            }
            if budget.spent != spent_expected {
                return Err(Violation::BudgetSpent {
                    budget: id,
                    spent: budget.spent,
                    expected: spent_expected,
                });
            }

            let held = add(budget.available, budget.reserved)
                .map_err(|_| Violation::SumOverflow { what: "custody" })?;
            custody_expected = add(custody_expected, held)
                .map_err(|_| Violation::SumOverflow { what: "custody" })?;
        }
        if t.custody != custody_expected {
            return Err(Violation::Custody {
                custody: t.custody,
                expected: custody_expected,
            });
        }

        for (&id, order) in &self.orders {
            non_negative("total", Some(id), order.total)?;
            non_negative("paid", Some(id), order.paid)?;
            non_negative("refunded", Some(id), order.refunded)?;
            if !self.budgets.contains_key(&order.budget_id) {
                return Err(Violation::OrderBudgetMissing {
                    order: id,
                    budget: order.budget_id,
                });
            }
            if order.paid > order.total {
                return Err(Violation::OrderPaidOverTotal { order: id });
            }
            if order.refunded > order.paid {
                return Err(Violation::OrderRefundedOverPaid { order: id });
            }
        }
        Ok(())
    }

    fn budget_mut(&mut self, id: BudgetId) -> Result<&mut Budget, ModelError> {
        self.budgets.get_mut(&id).ok_or(ModelError::UnknownBudget)
    }

    fn order_mut(&mut self, id: OrderId) -> Result<&mut Order, ModelError> {
        self.orders.get_mut(&id).ok_or(ModelError::UnknownOrder)
    }
}

fn non_negative(what: &'static str, id: Option<u32>, value: i128) -> Result<(), Violation> {
    if value < 0 {
        Err(Violation::Negative { what, id, value })
    } else {
        Ok(())
    }
}

fn sum3(a: i128, b: i128, c: i128, what: &'static str) -> Result<i128, Violation> {
    add(a, b)
        .and_then(|ab| add(ab, c))
        .map_err(|_| Violation::SumOverflow { what })
}
