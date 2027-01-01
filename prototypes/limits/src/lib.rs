//! Throwaway contract for ROADMAP task C-02: measure a 10-line, 5-approval order.
//!
//! It stores an order and a delivery with the same shapes as
//! `contracts/org/src/types.rs`, so the entry sizes and the storage work per
//! call match what the real contract will do. It has just enough logic to make
//! the measured calls touch the same entries in the same way:
//!
//! - `submit`: one instance read, one budget read, one order write, one event
//! - `approve`: the final approval moves budget money to reserved
//! - `deliver`: one delivery write, one order write
//! - `review`: accept every claimed unit, pay the seller with a token transfer
//!
//! It has no roles, no windows, no deadlines and no business rules beyond
//! the size limits. **Never deploy it.**

#![no_std]

use soroban_sdk::{
    contract, contracterror, contractevent, contractimpl, contracttype, token, Address, BytesN,
    Env, Vec,
};

pub const MAX_LINES: u32 = 10;
pub const MAX_APPROVALS: u32 = 5;

/// Persistent entries are bumped by about 30 days when less than about
/// 7 days remain. Same order of magnitude as the real contract will use.
const LEDGERS_PER_DAY: u32 = 17_280;
const TTL_THRESHOLD: u32 = 7 * LEDGERS_PER_DAY;
const TTL_EXTEND_TO: u32 = 30 * LEDGERS_PER_DAY;

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum Error {
    BadLines = 1,
    Overflow = 2,
    NotFound = 3,
    WrongState = 4,
    AlreadyApproved = 5,
    BadQuantity = 6,
    Insufficient = 7,
}

// --- Shapes copied from contracts/org/src/types.rs -------------------------

#[contracttype]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum PoStatus {
    Pending = 0,
    Approved = 1,
    Active = 2,
    Closed = 3,
    Rejected = 4,
    Cancelled = 5,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Line {
    pub quantity: u64,
    pub unit_price: i128,
    pub accepted: u64,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LineInput {
    pub quantity: u64,
    pub unit_price: i128,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PurchaseOrder {
    pub id: u64,
    pub budget_id: u32,
    pub requester: Address,
    pub receiver: Address,
    pub seller: Address,
    pub payout: Address,
    pub arbiter: Address,
    pub pending_arbiter: Option<Address>,
    pub lines: Vec<Line>,
    pub total: i128,
    pub paid: i128,
    pub refunded: i128,
    pub approvals_needed: u32,
    pub approvals: Vec<Address>,
    pub approval_expires_at: u64,
    pub delivery_deadline: u64,
    pub inspection_secs: u64,
    pub contest_secs: u64,
    pub metadata_hash: BytesN<32>,
    pub status: PoStatus,
    pub delivery_count: u32,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PoInput {
    pub budget_id: u32,
    pub receiver: Address,
    pub seller: Address,
    pub arbiter: Address,
    pub lines: Vec<LineInput>,
    pub approval_expires_at: u64,
    pub delivery_deadline: u64,
    pub metadata_hash: BytesN<32>,
}

#[contracttype]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum DeliveryStatus {
    Submitted = 0,
    Contestable = 1,
    Escalated = 2,
    Final = 3,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Delivery {
    pub po_id: u64,
    pub number: u32,
    pub claimed: Vec<u64>,
    pub accepted: Vec<u64>,
    pub evidence_hash: BytesN<32>,
    pub review_hash: Option<BytesN<32>>,
    pub inspection_ends_at: u64,
    pub contest_ends_at: Option<u64>,
    pub status: DeliveryStatus,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Budget {
    pub id: u32,
    pub name_hash: BytesN<32>,
    pub allocated: i128,
    pub available: i128,
    pub reserved: i128,
    pub spent: i128,
    pub active: bool,
}

#[contracttype]
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Treasury {
    pub unallocated: i128,
    pub custody: i128,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Config {
    pub token: Address,
    pub approvals_needed: u32,
    pub inspection_secs: u64,
    pub contest_secs: u64,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DataKey {
    Config,
    Treasury,
    NextPoId,
    Budget(u32),
    Po(u64),
    Delivery(u64, u32),
}

// --- Events with the shapes the real contract uses (money events carry
// resulting balances) -------------------------------------------------------

#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PoSubmitted {
    #[topic]
    pub po_id: u64,
    pub budget_id: u32,
    pub requester: Address,
    pub total: i128,
    pub version: u32,
}

#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PoApproved {
    #[topic]
    pub po_id: u64,
    pub approver: Address,
    pub approvals: u32,
    pub approvals_needed: u32,
    pub version: u32,
}

#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BudgetChanged {
    #[topic]
    pub budget_id: u32,
    pub allocated: i128,
    pub available: i128,
    pub reserved: i128,
    pub spent: i128,
    pub active: bool,
    pub version: u32,
}

#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DeliverySubmitted {
    #[topic]
    pub po_id: u64,
    #[topic]
    pub number: u32,
    pub evidence_hash: BytesN<32>,
    pub inspection_ends_at: u64,
    pub version: u32,
}

#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ItemsPaid {
    #[topic]
    pub po_id: u64,
    #[topic]
    pub number: u32,
    pub payout: Address,
    pub amount: i128,
    pub paid: i128,
    pub version: u32,
}

const VERSION: u32 = 1;

#[contract]
pub struct LimitsPrototype;

#[contractimpl]
impl LimitsPrototype {
    /// One budget with `available` money, funded from the token balance the
    /// test mints to this contract.
    pub fn __constructor(
        env: Env,
        token: Address,
        approvals_needed: u32,
        inspection_secs: u64,
        contest_secs: u64,
        budget_available: i128,
    ) {
        let instance = env.storage().instance();
        instance.set(
            &DataKey::Config,
            &Config {
                token,
                approvals_needed,
                inspection_secs,
                contest_secs,
            },
        );
        instance.set(
            &DataKey::Treasury,
            &Treasury {
                unallocated: 0,
                custody: budget_available,
            },
        );
        instance.set(&DataKey::NextPoId, &1u64);
        let budget = Budget {
            id: 1,
            name_hash: BytesN::from_array(&env, &[7u8; 32]),
            allocated: budget_available,
            available: budget_available,
            reserved: 0,
            spent: 0,
            active: true,
        };
        write_budget(&env, &budget);
    }

    pub fn submit(env: Env, requester: Address, input: PoInput) -> Result<u64, Error> {
        requester.require_auth();
        let n = input.lines.len();
        if n == 0 || n > MAX_LINES {
            return Err(Error::BadLines);
        }
        let config: Config = env
            .storage()
            .instance()
            .get(&DataKey::Config)
            .ok_or(Error::NotFound)?;
        let budget = read_budget(&env, input.budget_id)?;

        let mut lines: Vec<Line> = Vec::new(&env);
        let mut total: i128 = 0;
        for line in input.lines.iter() {
            if line.quantity == 0 || line.unit_price <= 0 {
                return Err(Error::BadQuantity);
            }
            let amount = i128::from(line.quantity)
                .checked_mul(line.unit_price)
                .ok_or(Error::Overflow)?;
            total = total.checked_add(amount).ok_or(Error::Overflow)?;
            lines.push_back(Line {
                quantity: line.quantity,
                unit_price: line.unit_price,
                accepted: 0,
            });
        }
        if total > budget.available {
            return Err(Error::Insufficient);
        }

        let id: u64 = env
            .storage()
            .instance()
            .get(&DataKey::NextPoId)
            .unwrap_or(1u64);
        env.storage().instance().set(
            &DataKey::NextPoId,
            &id.checked_add(1).ok_or(Error::Overflow)?,
        );

        let po = PurchaseOrder {
            id,
            budget_id: input.budget_id,
            requester: requester.clone(),
            receiver: input.receiver,
            seller: input.seller.clone(),
            payout: input.seller,
            arbiter: input.arbiter,
            pending_arbiter: None,
            lines,
            total,
            paid: 0,
            refunded: 0,
            approvals_needed: config.approvals_needed,
            approvals: Vec::new(&env),
            approval_expires_at: input.approval_expires_at,
            delivery_deadline: input.delivery_deadline,
            inspection_secs: config.inspection_secs,
            contest_secs: config.contest_secs,
            metadata_hash: input.metadata_hash,
            status: PoStatus::Pending,
            delivery_count: 0,
        };
        write_po(&env, &po);
        PoSubmitted {
            po_id: id,
            budget_id: po.budget_id,
            requester,
            total,
            version: VERSION,
        }
        .publish(&env);
        Ok(id)
    }

    /// The final approval reserves the total.
    pub fn approve(env: Env, approver: Address, po_id: u64) -> Result<PoStatus, Error> {
        approver.require_auth();
        let mut po = read_po(&env, po_id)?;
        if po.status != PoStatus::Pending {
            return Err(Error::WrongState);
        }
        if po.approvals.contains(&approver) || po.requester == approver {
            return Err(Error::AlreadyApproved);
        }
        po.approvals.push_back(approver.clone());
        let count = po.approvals.len();
        if count >= po.approvals_needed {
            let mut budget = read_budget(&env, po.budget_id)?;
            if budget.available < po.total {
                return Err(Error::Insufficient);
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
            write_budget(&env, &budget);
            write_po(&env, &po);
            PoApproved {
                po_id,
                approver,
                approvals: count,
                approvals_needed: po.approvals_needed,
                version: VERSION,
            }
            .publish(&env);
            budget_changed(&env, &budget);
        } else {
            write_po(&env, &po);
            PoApproved {
                po_id,
                approver,
                approvals: count,
                approvals_needed: po.approvals_needed,
                version: VERSION,
            }
            .publish(&env);
        }
        Ok(po.status)
    }

    /// Seller claims units per line. Moves the order to Active.
    pub fn deliver(
        env: Env,
        seller: Address,
        po_id: u64,
        claimed: Vec<u64>,
        evidence_hash: BytesN<32>,
    ) -> Result<u32, Error> {
        seller.require_auth();
        let mut po = read_po(&env, po_id)?;
        if po.status != PoStatus::Approved && po.status != PoStatus::Active {
            return Err(Error::WrongState);
        }
        if claimed.len() != po.lines.len() {
            return Err(Error::BadLines);
        }
        for (i, line) in po.lines.iter().enumerate() {
            let c = claimed.get(i as u32).ok_or(Error::BadLines)?;
            let after = line.accepted.checked_add(c).ok_or(Error::Overflow)?;
            if after > line.quantity {
                return Err(Error::BadQuantity);
            }
        }
        let number = po.delivery_count.checked_add(1).ok_or(Error::Overflow)?;
        let now = env.ledger().timestamp();
        let inspection_ends_at = now.checked_add(po.inspection_secs).ok_or(Error::Overflow)?;
        let mut accepted: Vec<u64> = Vec::new(&env);
        for _ in 0..claimed.len() {
            accepted.push_back(0);
        }
        let delivery = Delivery {
            po_id,
            number,
            claimed,
            accepted,
            evidence_hash: evidence_hash.clone(),
            review_hash: None,
            inspection_ends_at,
            contest_ends_at: None,
            status: DeliveryStatus::Submitted,
        };
        po.delivery_count = number;
        po.status = PoStatus::Active;
        write_delivery(&env, &delivery);
        write_po(&env, &po);
        DeliverySubmitted {
            po_id,
            number,
            evidence_hash,
            inspection_ends_at,
            version: VERSION,
        }
        .publish(&env);
        Ok(number)
    }

    /// Receiver accepts units per line. Accepted units are paid at once:
    /// reserved → spent, token transfer to the payout address, event.
    pub fn review(
        env: Env,
        receiver: Address,
        po_id: u64,
        number: u32,
        accepted: Vec<u64>,
        review_hash: BytesN<32>,
    ) -> Result<i128, Error> {
        receiver.require_auth();
        let mut po = read_po(&env, po_id)?;
        let mut delivery = read_delivery(&env, po_id, number)?;
        if po.status != PoStatus::Active || delivery.status != DeliveryStatus::Submitted {
            return Err(Error::WrongState);
        }
        if accepted.len() != po.lines.len() {
            return Err(Error::BadLines);
        }
        let mut amount: i128 = 0;
        let mut lines: Vec<Line> = Vec::new(&env);
        let mut all_accepted = true;
        for (i, line) in po.lines.iter().enumerate() {
            let idx = i as u32;
            let a = accepted.get(idx).ok_or(Error::BadLines)?;
            let c = delivery.claimed.get(idx).ok_or(Error::BadLines)?;
            if a > c {
                return Err(Error::BadQuantity);
            }
            if a < c {
                all_accepted = false;
            }
            let new_accepted = line.accepted.checked_add(a).ok_or(Error::Overflow)?;
            if new_accepted > line.quantity {
                return Err(Error::BadQuantity);
            }
            let pay = i128::from(a)
                .checked_mul(line.unit_price)
                .ok_or(Error::Overflow)?;
            amount = amount.checked_add(pay).ok_or(Error::Overflow)?;
            lines.push_back(Line {
                quantity: line.quantity,
                unit_price: line.unit_price,
                accepted: new_accepted,
            });
        }
        let mut budget = read_budget(&env, po.budget_id)?;
        if budget.reserved < amount {
            return Err(Error::Insufficient);
        }
        budget.reserved = budget.reserved.checked_sub(amount).ok_or(Error::Overflow)?;
        budget.spent = budget.spent.checked_add(amount).ok_or(Error::Overflow)?;
        let mut treasury: Treasury = env
            .storage()
            .instance()
            .get(&DataKey::Treasury)
            .unwrap_or_default();
        treasury.custody = treasury
            .custody
            .checked_sub(amount)
            .ok_or(Error::Overflow)?;

        po.lines = lines;
        po.paid = po.paid.checked_add(amount).ok_or(Error::Overflow)?;
        delivery.accepted = accepted;
        delivery.review_hash = Some(review_hash);
        if all_accepted {
            delivery.status = DeliveryStatus::Final;
        } else {
            delivery.status = DeliveryStatus::Contestable;
            delivery.contest_ends_at = Some(
                env.ledger()
                    .timestamp()
                    .checked_add(po.contest_secs)
                    .ok_or(Error::Overflow)?,
            );
        }

        // Write state, then transfer, then emit.
        env.storage().instance().set(&DataKey::Treasury, &treasury);
        write_budget(&env, &budget);
        write_po(&env, &po);
        write_delivery(&env, &delivery);

        if amount > 0 {
            let config: Config = env
                .storage()
                .instance()
                .get(&DataKey::Config)
                .ok_or(Error::NotFound)?;
            token::TokenClient::new(&env, &config.token).transfer(
                &env.current_contract_address(),
                &po.payout,
                &amount,
            );
        }

        ItemsPaid {
            po_id,
            number,
            payout: po.payout.clone(),
            amount,
            paid: po.paid,
            version: VERSION,
        }
        .publish(&env);
        budget_changed(&env, &budget);
        Ok(amount)
    }

    pub fn get_po(env: Env, po_id: u64) -> Result<PurchaseOrder, Error> {
        read_po(&env, po_id)
    }

    pub fn get_delivery(env: Env, po_id: u64, number: u32) -> Result<Delivery, Error> {
        read_delivery(&env, po_id, number)
    }

    pub fn get_budget(env: Env, budget_id: u32) -> Result<Budget, Error> {
        read_budget(&env, budget_id)
    }
}

fn budget_changed(env: &Env, budget: &Budget) {
    BudgetChanged {
        budget_id: budget.id,
        allocated: budget.allocated,
        available: budget.available,
        reserved: budget.reserved,
        spent: budget.spent,
        active: budget.active,
        version: VERSION,
    }
    .publish(env);
}

fn read_po(env: &Env, po_id: u64) -> Result<PurchaseOrder, Error> {
    env.storage()
        .persistent()
        .get(&DataKey::Po(po_id))
        .ok_or(Error::NotFound)
}

fn write_po(env: &Env, po: &PurchaseOrder) {
    let key = DataKey::Po(po.id);
    env.storage().persistent().set(&key, po);
    env.storage()
        .persistent()
        .extend_ttl(&key, TTL_THRESHOLD, TTL_EXTEND_TO);
}

fn read_delivery(env: &Env, po_id: u64, number: u32) -> Result<Delivery, Error> {
    env.storage()
        .persistent()
        .get(&DataKey::Delivery(po_id, number))
        .ok_or(Error::NotFound)
}

fn write_delivery(env: &Env, delivery: &Delivery) {
    let key = DataKey::Delivery(delivery.po_id, delivery.number);
    env.storage().persistent().set(&key, delivery);
    env.storage()
        .persistent()
        .extend_ttl(&key, TTL_THRESHOLD, TTL_EXTEND_TO);
}

fn read_budget(env: &Env, budget_id: u32) -> Result<Budget, Error> {
    env.storage()
        .persistent()
        .get(&DataKey::Budget(budget_id))
        .ok_or(Error::NotFound)
}

fn write_budget(env: &Env, budget: &Budget) {
    let key = DataKey::Budget(budget.id);
    env.storage().persistent().set(&key, budget);
    env.storage()
        .persistent()
        .extend_ttl(&key, TTL_THRESHOLD, TTL_EXTEND_TO);
}
