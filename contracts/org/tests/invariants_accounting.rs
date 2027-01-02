//! Random action sequences on the contract and the reference model.
//! Task: C-17.
//!
//! Every action runs on the real contract first. If the contract accepts
//! it, the same action runs on the model in `common/model.rs`, which must
//! accept it too, and every balance must then agree. If the contract refuses
//! it, the model must refuse it as well, or the refusal must come from a rule
//! the model does not know (time, roles, order state). After each action
//! both sides check every equation of ARCHITECTURE.md section 5.4.
//!
//! A failing case prints the action list, so it can be replayed by hand.

mod common;

use common::model::{Model, ModelError, OrderStatus};
use common::{Fixture, DEADLINE_SECS, INSPECTION_SECS};
use proptest::prelude::*;
use proviso_org::errors::Error;
use proviso_org::types::{PoStatus, DAY_SECS};
use soroban_sdk::testutils::Address as _;
use soroban_sdk::Address;

const CASES: u32 = 48;
const MIN_ACTIONS: usize = 20;
const MAX_ACTIONS: usize = 60;

#[derive(Debug, Clone)]
enum Action {
    Deposit(i128),
    CreateBudget,
    Allocate(usize, i128),
    Deallocate(usize, i128),
    /// Submit, approve twice and acknowledge an order of `quantity` x `price`.
    NewOrder(usize, u64, i128),
    /// Deliver what remains and accept `accepted` of it.
    Pay(usize, u64),
    /// Seller closes.
    Close(usize),
    Refund(usize, i128),
    Withdraw(i128),
    /// Tokens sent straight to the contract, then reconciled.
    DirectTransfer(i128),
    Advance(u64),
}

fn action() -> impl Strategy<Value = Action> {
    prop_oneof![
        3 => (1..500i128).prop_map(Action::Deposit),
        1 => Just(Action::CreateBudget),
        3 => (0..4usize, 1..500i128).prop_map(|(b, a)| Action::Allocate(b, a)),
        2 => (0..4usize, 1..500i128).prop_map(|(b, a)| Action::Deallocate(b, a)),
        3 => (0..4usize, 1..10u64, 1..60i128).prop_map(|(b, q, p)| Action::NewOrder(b, q, p)),
        4 => (0..8usize, 0..10u64).prop_map(|(o, k)| Action::Pay(o, k)),
        2 => (0..8usize).prop_map(Action::Close),
        2 => (0..8usize, 1..300i128).prop_map(|(o, a)| Action::Refund(o, a)),
        1 => (1..300i128).prop_map(Action::Withdraw),
        1 => (1..100i128).prop_map(Action::DirectTransfer),
        2 => (1..10u64).prop_map(|d| Action::Advance(d * DAY_SECS)),
    ]
}

/// Tracks which contract entries the model knows about.
struct Run {
    f: Fixture,
    model: Model,
    /// model budget id -> contract budget id
    budgets: Vec<u32>,
    /// model order id -> contract order id
    orders: Vec<u64>,
    outsider: Address,
}

impl Run {
    fn new() -> Self {
        let f = Fixture::bare();
        f.client()
            .set_member(&f.admin, &f.finance, &proviso_org::types::role::FINANCE);
        f.client()
            .set_member(&f.admin, &f.requester, &proviso_org::types::role::REQUESTER);
        f.client()
            .set_member(&f.admin, &f.approver1, &proviso_org::types::role::APPROVER);
        f.client()
            .set_member(&f.admin, &f.approver2, &proviso_org::types::role::APPROVER);
        f.client()
            .set_member(&f.admin, &f.receiver, &proviso_org::types::role::RECEIVER);
        let outsider = Address::generate(&f.env);
        Run {
            f,
            model: Model::default(),
            budgets: Vec::new(),
            orders: Vec::new(),
            outsider,
        }
    }

    fn budget(&self, idx: usize) -> Option<(u32, u32)> {
        if self.budgets.is_empty() {
            return None;
        }
        let m = (idx % self.budgets.len()) as u32;
        Some((m, self.budgets[m as usize]))
    }

    fn order(&self, idx: usize) -> Option<(u32, u64)> {
        if self.orders.is_empty() {
            return None;
        }
        let m = (idx % self.orders.len()) as u32;
        Some((m, self.orders[m as usize]))
    }

    fn compare(&self) {
        let f = &self.f;
        let t = f.client().treasury();
        assert_eq!(
            (t.unallocated, t.custody),
            (self.model.treasury.unallocated, self.model.treasury.custody),
            "treasury differs"
        );
        for (m, &c) in self.budgets.iter().enumerate() {
            let mb = &self.model.budgets[&(m as u32)];
            let cb = f.budget_by(c);
            assert_eq!(
                (cb.allocated, cb.available, cb.reserved, cb.spent),
                (mb.allocated, mb.available, mb.reserved, mb.spent),
                "budget {c} differs"
            );
        }
        for (m, &c) in self.orders.iter().enumerate() {
            let mo = &self.model.orders[&(m as u32)];
            let co = f.po(c);
            assert_eq!(
                (co.total, co.paid, co.refunded),
                (mo.total, mo.paid, mo.refunded),
                "order {c} differs"
            );
            let open = matches!(co.status, PoStatus::Approved | PoStatus::Active);
            assert_eq!(
                open,
                mo.status == OrderStatus::Open,
                "order {c} open state differs"
            );
        }
        f.check_invariants();
        assert_eq!(self.model.check_invariants(), Ok(()));
    }

    fn apply(&mut self, action: &Action) {
        let c = self.f.client();
        match *action {
            Action::Deposit(amount) => {
                c.deposit(&self.f.finance, &amount);
                self.model.deposit(amount).unwrap();
            }
            Action::CreateBudget => {
                let id =
                    c.create_budget(&self.f.finance, &self.f.hash(self.budgets.len() as u8 + 1));
                let m = self.model.create_budget();
                assert_eq!(m as usize, self.budgets.len());
                self.budgets.push(id);
            }
            Action::Allocate(b, amount) => {
                let Some((m, cid)) = self.budget(b) else {
                    return;
                };
                let result = common::outcome(c.try_allocate(&self.f.finance, &cid, &amount));
                let expected = self.model.allocate(m, amount);
                match (result, expected) {
                    (Ok(()), Ok(())) => {}
                    (
                        Err(Error::InsufficientUnallocated),
                        Err(ModelError::InsufficientUnallocated),
                    ) => {}
                    (r, e) => panic!("allocate: contract {r:?}, model {e:?}"),
                }
            }
            Action::Deallocate(b, amount) => {
                let Some((m, cid)) = self.budget(b) else {
                    return;
                };
                let result = common::outcome(c.try_deallocate(&self.f.finance, &cid, &amount));
                let expected = self.model.deallocate(m, amount);
                match (result, expected) {
                    (Ok(()), Ok(())) => {}
                    (Err(Error::InsufficientBudget), Err(ModelError::InsufficientAvailable)) => {}
                    (r, e) => panic!("deallocate: contract {r:?}, model {e:?}"),
                }
            }
            Action::NewOrder(b, quantity, price) => {
                let Some((m, cid)) = self.budget(b) else {
                    return;
                };
                let mut input = self.f.po_input(&[(quantity, price)]);
                input.budget_id = cid;
                let po = c.submit_po(&self.f.requester, &input);
                c.approve_po(&self.f.approver1, &po);
                let result = common::outcome(c.try_approve_po(&self.f.approver2, &po));
                let total = i128::from(quantity) * price;
                let expected = self.model.reserve(m, total);
                match (result, expected) {
                    (Ok(()), Ok(mo)) => {
                        assert_eq!(mo as usize, self.orders.len());
                        c.acknowledge_po(&self.f.seller, &po);
                        self.orders.push(po);
                    }
                    (Err(Error::InsufficientBudget), Err(ModelError::InsufficientAvailable)) => {
                        // The order stays Pending and holds nothing.
                        c.cancel_po(&self.f.finance, &po);
                    }
                    (r, e) => panic!("reserve: contract {r:?}, model {e:?}"),
                }
            }
            Action::Pay(o, accepted) => {
                let Some((m, po)) = self.order(o) else { return };
                let p = self.f.po(po);
                if p.status != PoStatus::Active {
                    assert_ne!(self.model.orders[&m].status, OrderStatus::Open);
                    return;
                }
                let line = p.lines.get(0).unwrap();
                let remaining = line.quantity - line.accepted;
                if remaining == 0 {
                    return;
                }
                let accepted = accepted.min(remaining);
                if self.f.now() >= p.delivery_deadline {
                    c.extend_deadline(&self.f.finance, &po, &(self.f.now() + DEADLINE_SECS));
                }
                self.f.deliver(po, &[remaining]);
                self.f.review(po, &[accepted]);
                let amount = i128::from(accepted) * line.unit_price;
                if amount > 0 {
                    self.model.pay(m, amount).unwrap();
                }
                if self.f.po(po).status == PoStatus::Closed {
                    // Every line accepted: the contract closed it by itself.
                    self.model.release(m).unwrap();
                }
            }
            Action::Close(o) => {
                let Some((m, po)) = self.order(o) else { return };
                let result = common::outcome(c.try_seller_close(&self.f.seller, &po));
                let expected = self.model.release(m);
                match (result, expected) {
                    (Ok(()), Ok(())) => {}
                    (Err(Error::WrongPoStatus), Err(ModelError::OrderNotOpen)) => {}
                    (r, e) => panic!("close: contract {r:?}, model {e:?}"),
                }
            }
            Action::Refund(o, amount) => {
                let Some((m, po)) = self.order(o) else { return };
                let result = common::outcome(c.try_refund(&self.f.seller, &po, &amount));
                let expected = self.model.refund(m, amount);
                match (result, expected) {
                    (Ok(()), Ok(())) => {}
                    (Err(Error::RefundTooLarge), Err(ModelError::RefundExceedsPaid)) => {}
                    (r, e) => panic!("refund: contract {r:?}, model {e:?}"),
                }
            }
            Action::Withdraw(amount) => {
                let id = c.request_withdrawal(&self.f.finance, &self.outsider, &amount);
                let result = common::outcome(c.try_approve_withdrawal(&self.f.admin, &id));
                let expected = self.model.withdraw(amount);
                match (result, expected) {
                    (Ok(()), Ok(())) => {}
                    (
                        Err(Error::InsufficientUnallocated),
                        Err(ModelError::InsufficientUnallocated),
                    ) => {}
                    (r, e) => panic!("withdraw: contract {r:?}, model {e:?}"),
                }
            }
            Action::DirectTransfer(amount) => {
                self.f
                    .token_client()
                    .transfer(&self.f.finance, &self.f.contract, &amount);
                assert_eq!(c.reconcile(), amount);
                self.model.deposit(amount).unwrap();
            }
            Action::Advance(secs) => {
                self.f.advance(secs);
            }
        }
    }
}

fn run(actions: &[Action]) {
    let mut run = Run::new();
    // Always start with a budget so early actions have somewhere to go.
    run.apply(&Action::CreateBudget);
    for (i, action) in actions.iter().enumerate() {
        run.apply(action);
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| run.compare()));
        if let Err(e) = result {
            eprintln!("failed after action {i}: {action:?}\nsequence: {actions:?}");
            std::panic::resume_unwind(e);
        }
    }
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: CASES,
        max_shrink_iters: 200,
        ..ProptestConfig::default()
    })]

    #[test]
    fn contract_and_model_agree(actions in prop::collection::vec(action(), MIN_ACTIONS..MAX_ACTIONS)) {
        run(&actions);
    }
}

/// Several budgets and orders at once, time moving, and a direct transfer.
#[test]
fn mixed_sequence() {
    run(&[
        Action::Deposit(400),
        Action::CreateBudget,
        Action::CreateBudget,
        Action::Allocate(0, 150),
        Action::Allocate(1, 150),
        Action::Allocate(2, 100),
        Action::NewOrder(0, 3, 40),
        Action::NewOrder(1, 2, 50),
        Action::NewOrder(2, 5, 30),
        Action::Pay(0, 2),
        Action::Advance(3 * DAY_SECS),
        Action::Pay(1, 2),
        Action::DirectTransfer(25),
        Action::Refund(1, 30),
        Action::Advance(40 * DAY_SECS),
        Action::Pay(2, 1),
        Action::Close(0),
        Action::Close(2),
        Action::Deallocate(0, 30),
        Action::Withdraw(50),
        Action::Refund(0, 80),
    ]);
}

/// The canonical case, checked against the model.
#[test]
fn canonical_case_matches_the_model() {
    let mut run = Run::new();
    run.apply(&Action::Deposit(1_000));
    run.apply(&Action::CreateBudget);
    run.apply(&Action::Allocate(0, 1_000));
    run.apply(&Action::NewOrder(0, 10, 50));
    run.apply(&Action::Pay(0, 8));
    run.apply(&Action::Advance(DEADLINE_SECS));
    run.f.client().close_po(&run.f.finance, &run.orders[0]);
    run.model.release(0).unwrap();
    run.compare();
    let b = run.f.budget_by(run.budgets[0]);
    assert_eq!((b.available, b.reserved, b.spent), (600, 0, 400));
    let _ = INSPECTION_SECS;
}
