//! Data models. Design: ARCHITECTURE.md section 5.3. Task: C-05.
//!
//! Draft until the interface is frozen in C-03.
//! Amounts are `i128` in the token's smallest unit. Times are ledger seconds.

use soroban_sdk::{contracttype, Address, BytesN, Vec};

pub const MAX_LINES: u32 = 10;
pub const MAX_TIERS: u32 = 3;
pub const MAX_APPROVALS: u32 = 5;
pub const DAY_SECS: u64 = 86_400;
pub const MIN_WINDOW_SECS: u64 = DAY_SECS;
pub const MAX_WINDOW_SECS: u64 = 30 * DAY_SECS;
pub const MAX_DEADLINE_SECS: u64 = 365 * DAY_SECS;

/// Role bits. A member can hold more than one.
pub mod role {
    pub const ADMIN: u32 = 1;
    pub const FINANCE: u32 = 1 << 1;
    pub const REQUESTER: u32 = 1 << 2;
    pub const APPROVER: u32 = 1 << 3;
    pub const RECEIVER: u32 = 1 << 4;
    pub const ALL: u32 = ADMIN | FINANCE | REQUESTER | APPROVER | RECEIVER;
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Tier {
    /// Highest order total this tier covers.
    pub max_amount: i128,
    pub approvals: u32,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Config {
    pub token: Address,
    /// Ascending by `max_amount`.
    pub tiers: Vec<Tier>,
    pub inspection_secs: u64,
    pub contest_secs: u64,
    /// Blocks new activity only. Never blocks settlement.
    pub frozen: bool,
}

#[contracttype]
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Treasury {
    pub unallocated: i128,
    /// unallocated + sum(available + reserved) over all budgets.
    pub custody: i128,
}

/// Invariant: allocated == available + reserved + spent.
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
    /// Starts as `seller`. Only the seller can change it.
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
    /// One entry per order line, in the same order.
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
pub struct Withdrawal {
    pub id: u64,
    pub to: Address,
    pub amount: i128,
    pub requested_by: Address,
    pub done: bool,
}
