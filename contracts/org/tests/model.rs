//! Tests of the reference accounting model. Task: C-17.
//!
//! The model lives in `common/model.rs` so later tasks can compare the real
//! contract with it. These tests check the model against ARCHITECTURE.md
//! section 5.4 on its own: a canonical case, each edge case, random action
//! sequences, and a deliberate break that proves the check can fail.
//!
//! To see the check fail on purpose, run:
//! `cargo test --test model -- --ignored show_deliberate_break`

#[path = "common/model.rs"]
mod model;

use model::{Model, ModelError, OrderStatus, Violation};
use proptest::prelude::*;

const CASES: u32 = 1_000;
const MIN_ACTIONS: usize = 50;
const MAX_ACTIONS: usize = 150;

fn check(model: &Model) {
    assert_eq!(model.check_invariants(), Ok(()));
}

/// Deposit 1,000, allocate 1,000, reserve 500 (10 x 50). Returns the order id.
fn canonical_until_reserve() -> (Model, u32) {
    let mut model = Model::default();
    model.deposit(1_000).unwrap();
    let budget = model.create_budget();
    model.allocate(budget, 1_000).unwrap();
    let order = model.reserve(budget, 500).unwrap();
    check(&model);
    (model, order)
}

/// The result that must never change: allocate 1,000, order 10 x 50,
/// accept 8, close. Available 600, reserved 0, spent 400.
#[test]
fn canonical_case() {
    let (mut model, order) = canonical_until_reserve();
    model.pay(order, 400).unwrap();
    check(&model);
    model.release(order).unwrap();
    check(&model);

    let budget = &model.budgets[&0];
    assert_eq!(budget.available, 600);
    assert_eq!(budget.reserved, 0);
    assert_eq!(budget.spent, 400);
    assert_eq!(budget.allocated, 1_000);
    assert_eq!(model.treasury.custody, 600);
    assert_eq!(model.treasury.unallocated, 0);
    assert_eq!(model.orders[&order].status, OrderStatus::Closed);
}

#[test]
fn reserve_fails_when_budget_is_short() {
    let (mut model, _) = canonical_until_reserve();
    let before = model.clone();
    assert_eq!(
        model.reserve(0, 501),
        Err(ModelError::InsufficientAvailable)
    );
    assert_eq!(model, before);
    assert_eq!(model.reserve(0, 0), Err(ModelError::AmountNotPositive));
    assert_eq!(model.reserve(7, 1), Err(ModelError::UnknownBudget));
    assert_eq!(model, before);
}

#[test]
fn pay_cannot_exceed_unpaid_total() {
    let (mut model, order) = canonical_until_reserve();
    model.pay(order, 300).unwrap();
    let before = model.clone();
    assert_eq!(model.pay(order, 201), Err(ModelError::PayExceedsUnpaid));
    assert_eq!(model, before);
    model.pay(order, 200).unwrap();
    check(&model);
    assert_eq!(model.budgets[&0].reserved, 0);
    assert_eq!(model.pay(order, 1), Err(ModelError::PayExceedsUnpaid));
}

#[test]
fn closed_order_takes_no_payment_and_no_second_release() {
    let (mut model, order) = canonical_until_reserve();
    model.release(order).unwrap();
    let before = model.clone();
    assert_eq!(model.pay(order, 1), Err(ModelError::OrderNotOpen));
    assert_eq!(model.release(order), Err(ModelError::OrderNotOpen));
    assert_eq!(model, before);
    assert_eq!(model.budgets[&0].available, 1_000);
}

#[test]
fn refund_after_close_returns_money_to_the_same_budget() {
    let (mut model, order) = canonical_until_reserve();
    model.pay(order, 400).unwrap();
    model.release(order).unwrap();
    model.refund(order, 150).unwrap();
    check(&model);

    let budget = &model.budgets[&0];
    assert_eq!(budget.available, 750);
    assert_eq!(budget.spent, 250);
    assert_eq!(budget.reserved, 0);
    assert_eq!(model.treasury.custody, 750);
    assert_eq!(model.orders[&order].status, OrderStatus::Closed);

    let before = model.clone();
    assert_eq!(model.refund(order, 251), Err(ModelError::RefundExceedsPaid));
    assert_eq!(model, before);
    model.refund(order, 250).unwrap();
    check(&model);
    assert_eq!(model.budgets[&0].spent, 0);
    assert_eq!(model.refund(order, 1), Err(ModelError::RefundExceedsPaid));
}

#[test]
fn refund_on_open_order_keeps_reserved_unchanged() {
    let (mut model, order) = canonical_until_reserve();
    model.pay(order, 100).unwrap();
    model.refund(order, 40).unwrap();
    check(&model);
    let budget = &model.budgets[&0];
    assert_eq!(budget.reserved, 400);
    assert_eq!(budget.spent, 60);
    assert_eq!(budget.available, 540);
}

#[test]
fn several_orders_on_one_budget() {
    let mut model = Model::default();
    model.deposit(1_000).unwrap();
    let budget = model.create_budget();
    model.allocate(budget, 1_000).unwrap();
    let a = model.reserve(budget, 300).unwrap();
    let b = model.reserve(budget, 300).unwrap();
    let c = model.reserve(budget, 300).unwrap();
    assert_eq!(
        model.reserve(budget, 101),
        Err(ModelError::InsufficientAvailable)
    );
    check(&model);
    assert_eq!(model.budgets[&budget].reserved, 900);

    model.pay(a, 300).unwrap();
    model.pay(b, 100).unwrap();
    model.release(b).unwrap();
    model.release(c).unwrap();
    model.refund(a, 50).unwrap();
    check(&model);

    let budget = &model.budgets[&budget];
    assert_eq!(budget.reserved, 0);
    assert_eq!(budget.spent, 350);
    assert_eq!(budget.available, 650);
    assert_eq!(budget.allocated, 1_000);
    assert_eq!(model.treasury.custody, 650);
}

#[test]
fn deallocate_and_withdraw_move_only_free_money() {
    let (mut model, _) = canonical_until_reserve();
    let before = model.clone();
    assert_eq!(
        model.deallocate(0, 501),
        Err(ModelError::InsufficientAvailable)
    );
    assert_eq!(model.withdraw(1), Err(ModelError::InsufficientUnallocated));
    assert_eq!(model, before);

    model.deallocate(0, 500).unwrap();
    check(&model);
    assert_eq!(model.budgets[&0].allocated, 500);
    assert_eq!(model.treasury.unallocated, 500);
    model.withdraw(500).unwrap();
    check(&model);
    assert_eq!(model.treasury.unallocated, 0);
    assert_eq!(model.treasury.custody, 500);
}

#[test]
fn amounts_near_the_limit_overflow_safely() {
    let mut model = Model::default();
    model.deposit(i128::MAX).unwrap();
    let before = model.clone();
    assert_eq!(model.deposit(1), Err(ModelError::Overflow));
    assert_eq!(model, before);

    let budget = model.create_budget();
    model.allocate(budget, i128::MAX).unwrap();
    check(&model);
    let order = model.reserve(budget, i128::MAX).unwrap();
    model.pay(order, i128::MAX).unwrap();
    check(&model);
    assert_eq!(model.treasury.custody, 0);
    model.refund(order, i128::MAX).unwrap();
    check(&model);
    assert_eq!(model.budgets[&budget].available, i128::MAX);
    assert_eq!(model.budgets[&budget].spent, 0);

    assert_eq!(model.deposit(i128::MIN), Err(ModelError::AmountNotPositive));
    assert_eq!(model.withdraw(-1), Err(ModelError::AmountNotPositive));
    check(&model);
}

/// Breaking a rule must make the check fail: spent without leaving reserved,
/// which is what a double payment would look like.
#[test]
fn direct_mutation_is_caught() {
    let (mut model, order) = canonical_until_reserve();
    model.pay(order, 400).unwrap();
    model.release(order).unwrap();
    check(&model);

    let mut broken = model.clone();
    broken.budgets.get_mut(&0).unwrap().spent = 450;
    assert_eq!(
        broken.check_invariants(),
        Err(Violation::BudgetAllocated {
            budget: 0,
            allocated: 1_000,
            expected: 1_050,
        })
    );

    let mut broken = model.clone();
    broken.treasury.custody = 601;
    assert_eq!(
        broken.check_invariants(),
        Err(Violation::Custody {
            custody: 601,
            expected: 600,
        })
    );

    let mut broken = model.clone();
    broken.orders.get_mut(&order).unwrap().status = OrderStatus::Open;
    assert_eq!(
        broken.check_invariants(),
        Err(Violation::BudgetReserved {
            budget: 0,
            reserved: 0,
            expected: 100,
        })
    );

    let mut broken = model;
    broken.orders.get_mut(&order).unwrap().refunded = 1;
    assert_eq!(
        broken.check_invariants(),
        Err(Violation::BudgetSpent {
            budget: 0,
            spent: 400,
            expected: 399,
        })
    );
}

/// Deliberate break for the pull request. Ignored so the normal run stays
/// green; run with `--ignored` to see the failure the check reports.
#[test]
#[ignore = "deliberate break: run with --ignored to watch check_invariants fail"]
fn show_deliberate_break() {
    let (mut model, order) = canonical_until_reserve();
    model.pay(order, 400).unwrap();
    model.release(order).unwrap();
    // Pay the seller a second time without touching reserved.
    model.treasury.custody = model.treasury.custody.checked_sub(400).unwrap();
    model.budgets.get_mut(&0).unwrap().spent = 800;
    model
        .check_invariants()
        .expect("breaking a rule on purpose must fail");
}

#[derive(Debug, Clone)]
enum Action {
    Deposit(i128),
    CreateBudget,
    Allocate { budget: u8, amount: i128 },
    Deallocate { budget: u8, amount: i128 },
    Reserve { budget: u8, total: i128 },
    Pay { order: u8, amount: i128 },
    PayAll { order: u8 },
    Release { order: u8 },
    Refund { order: u8, amount: i128 },
    RefundAll { order: u8 },
    Withdraw(i128),
}

/// Mostly small amounts so sequences progress, plus amounts near the `i128`
/// limit for the overflow paths and a few invalid ones for the error paths.
fn amount() -> impl Strategy<Value = i128> {
    prop_oneof![
        6 => 1i128..=1_000,
        1 => 1i128..=1_000_000_000_000,
        2 => (i128::MAX - 1_000)..=i128::MAX,
        1 => prop_oneof![Just(0i128), Just(-1i128), Just(i128::MIN)],
    ]
}

fn action() -> impl Strategy<Value = Action> {
    prop_oneof![
        3 => amount().prop_map(Action::Deposit),
        1 => Just(Action::CreateBudget),
        3 => (any::<u8>(), amount()).prop_map(|(budget, amount)| Action::Allocate { budget, amount }),
        1 => (any::<u8>(), amount()).prop_map(|(budget, amount)| Action::Deallocate { budget, amount }),
        3 => (any::<u8>(), amount()).prop_map(|(budget, total)| Action::Reserve { budget, total }),
        3 => (any::<u8>(), amount()).prop_map(|(order, amount)| Action::Pay { order, amount }),
        1 => any::<u8>().prop_map(|order| Action::PayAll { order }),
        2 => any::<u8>().prop_map(|order| Action::Release { order }),
        2 => (any::<u8>(), amount()).prop_map(|(order, amount)| Action::Refund { order, amount }),
        1 => any::<u8>().prop_map(|order| Action::RefundAll { order }),
        1 => amount().prop_map(Action::Withdraw),
    ]
}

/// Picks an existing id most of the time; an unknown one when there are none.
fn pick(count: usize, raw: u8) -> u32 {
    match u32::try_from(count) {
        Ok(n) if n > 0 => u32::from(raw) % n,
        _ => u32::MAX,
    }
}

fn apply(model: &mut Model, action: &Action) -> Result<(), ModelError> {
    let budgets = model.budgets.len();
    let orders = model.orders.len();
    match *action {
        Action::Deposit(amount) => model.deposit(amount),
        Action::CreateBudget => {
            model.create_budget();
            Ok(())
        }
        Action::Allocate { budget, amount } => model.allocate(pick(budgets, budget), amount),
        Action::Deallocate { budget, amount } => model.deallocate(pick(budgets, budget), amount),
        Action::Reserve { budget, total } => {
            model.reserve(pick(budgets, budget), total).map(|_| ())
        }
        Action::Pay { order, amount } => model.pay(pick(orders, order), amount),
        Action::PayAll { order } => {
            let id = pick(orders, order);
            let order = model.orders.get(&id).ok_or(ModelError::UnknownOrder)?;
            let unpaid = order
                .total
                .checked_sub(order.paid)
                .ok_or(ModelError::Overflow)?;
            model.pay(id, unpaid)
        }
        Action::Release { order } => model.release(pick(orders, order)),
        Action::Refund { order, amount } => model.refund(pick(orders, order), amount),
        Action::RefundAll { order } => {
            let id = pick(orders, order);
            let order = model.orders.get(&id).ok_or(ModelError::UnknownOrder)?;
            let refundable = order
                .paid
                .checked_sub(order.refunded)
                .ok_or(ModelError::Overflow)?;
            model.refund(id, refundable)
        }
        Action::Withdraw(amount) => model.withdraw(amount),
    }
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: CASES,
        // Do not write proptest-regressions files into the repository.
        failure_persistence: None,
        ..ProptestConfig::default()
    })]

    /// Random sequences keep every equation in section 5.4 true after every
    /// step, and a failed action never changes the state.
    #[test]
    fn random_sequences_keep_every_equation(
        actions in prop::collection::vec(action(), MIN_ACTIONS..=MAX_ACTIONS)
    ) {
        let mut model = Model::default();
        for (step, action) in actions.iter().enumerate() {
            let before = model.clone();
            match apply(&mut model, action) {
                Ok(()) => {}
                Err(error) => prop_assert_eq!(
                    &model, &before,
                    "step {} {:?} failed with {:?} but changed state", step, action, error
                ),
            }
            let result = model.check_invariants();
            prop_assert_eq!(result, Ok(()), "step {} {:?} broke an equation", step, action);
        }
    }
}
