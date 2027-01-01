//! Contract events. Design: ARCHITECTURE.md section 5.10. Task: C-05.
//!
//! `version` is the event schema version. Money events carry resulting balances.

use soroban_sdk::{contractevent, Address, BytesN, Vec};

pub const EVENT_VERSION: u32 = 1;

#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OrgInitialized {
    pub token: Address,
    pub version: u32,
}

#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Deposited {
    #[topic]
    pub from: Address,
    pub amount: i128,
    pub unallocated: i128,
    pub version: u32,
}

#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BudgetCreated {
    #[topic]
    pub budget_id: u32,
    pub name_hash: BytesN<32>,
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
pub struct WithdrawalRequested {
    #[topic]
    pub withdrawal_id: u64,
    pub to: Address,
    pub amount: i128,
    pub version: u32,
}

#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Withdrawn {
    #[topic]
    pub withdrawal_id: u64,
    pub to: Address,
    pub amount: i128,
    pub unallocated: i128,
    pub version: u32,
}

#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MemberSet {
    #[topic]
    pub member: Address,
    pub roles: u32,
    pub version: u32,
}

#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ConfigSet {
    pub inspection_secs: u64,
    pub contest_secs: u64,
    pub version: u32,
}

#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FrozenSet {
    pub frozen: bool,
    pub version: u32,
}

#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PoSubmitted {
    #[topic]
    pub po_id: u64,
    #[topic]
    pub budget_id: u32,
    pub requester: Address,
    pub seller: Address,
    pub total: i128,
    pub metadata_hash: BytesN<32>,
    pub version: u32,
}

#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PoApproved {
    #[topic]
    pub po_id: u64,
    #[topic]
    pub approver: Address,
    pub version: u32,
}

#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PoReserved {
    #[topic]
    pub po_id: u64,
    #[topic]
    pub budget_id: u32,
    pub amount: i128,
    pub available: i128,
    pub reserved: i128,
    pub version: u32,
}

#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PoRejected {
    #[topic]
    pub po_id: u64,
    pub approver: Address,
    pub version: u32,
}

#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PoCancelled {
    #[topic]
    pub po_id: u64,
    #[topic]
    pub budget_id: u32,
    pub released: i128,
    pub available: i128,
    pub reserved: i128,
    pub version: u32,
}

#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PoAcknowledged {
    #[topic]
    pub po_id: u64,
    pub version: u32,
}

#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PayoutSet {
    #[topic]
    pub po_id: u64,
    pub payout: Address,
    pub version: u32,
}

#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DeadlineExtended {
    #[topic]
    pub po_id: u64,
    pub deadline: u64,
    pub version: u32,
}

#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DeliverySubmitted {
    #[topic]
    pub po_id: u64,
    #[topic]
    pub number: u32,
    pub claimed: Vec<u64>,
    pub evidence_hash: BytesN<32>,
    pub version: u32,
}

#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DeliveryReviewed {
    #[topic]
    pub po_id: u64,
    #[topic]
    pub number: u32,
    /// Total accepted per line for this delivery, not the increase.
    pub accepted: Vec<u64>,
    pub version: u32,
}

#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DeliveryEscalated {
    #[topic]
    pub po_id: u64,
    #[topic]
    pub number: u32,
    pub version: u32,
}

#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DeliveryResolved {
    #[topic]
    pub po_id: u64,
    #[topic]
    pub number: u32,
    /// Total accepted per line for this delivery, not the increase.
    pub accepted: Vec<u64>,
    pub version: u32,
}

/// Admin accepted more of an escalated claim. Final if every line equals its claim.
#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AcceptanceRaised {
    #[topic]
    pub po_id: u64,
    #[topic]
    pub number: u32,
    /// Total accepted per line for this delivery, not the increase.
    pub accepted: Vec<u64>,
    pub version: u32,
}

#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DisputeDropped {
    #[topic]
    pub po_id: u64,
    #[topic]
    pub number: u32,
    pub version: u32,
}

#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PaymentMade {
    #[topic]
    pub po_id: u64,
    #[topic]
    pub budget_id: u32,
    /// Delivery this payment is for.
    pub number: u32,
    pub to: Address,
    pub amount: i128,
    pub reserved: i128,
    pub spent: i128,
    pub version: u32,
}

#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Refunded {
    #[topic]
    pub po_id: u64,
    #[topic]
    pub budget_id: u32,
    pub amount: i128,
    pub available: i128,
    pub spent: i128,
    pub version: u32,
}

#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ArbiterProposed {
    #[topic]
    pub po_id: u64,
    pub arbiter: Address,
    pub version: u32,
}

#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ArbiterReplaced {
    #[topic]
    pub po_id: u64,
    pub arbiter: Address,
    pub version: u32,
}

#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ReceiverReassigned {
    #[topic]
    pub po_id: u64,
    pub receiver: Address,
    pub version: u32,
}

#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PoClosed {
    #[topic]
    pub po_id: u64,
    #[topic]
    pub budget_id: u32,
    pub released: i128,
    pub available: i128,
    pub reserved: i128,
    pub version: u32,
}

#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Reconciled {
    pub surplus: i128,
    pub unallocated: i128,
    pub version: u32,
}
