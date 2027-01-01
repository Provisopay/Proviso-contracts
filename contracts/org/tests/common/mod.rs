//! Shared test setup. Task: C-05.
//!
//! One fixture registers the contract and a Stellar asset contract as the
//! organization's token, adds the five member roles, deposits and allocates
//! a first budget. Every helper reads the contract back instead of trusting
//! return values, and `check_invariants` recomputes every equation of
//! ARCHITECTURE.md section 5.4 from the views.

#![allow(dead_code)]

pub mod json;
pub mod model;
pub mod scenario;

use proviso_org::errors::Error;
use proviso_org::types::{
    role, Budget, DeliveryStatus, LineInput, PoInput, PoStatus, PurchaseOrder, Tier, DAY_SECS,
};
use proviso_org::{OrgContract, OrgContractClient};
use soroban_sdk::testutils::{Address as _, Ledger as _};
use soroban_sdk::token::{StellarAssetClient, TokenClient};
use soroban_sdk::{vec, Address, BytesN, Env, Vec};

/// Timestamp of the first ledger in every test: 2026-01-01 00:00:00 UTC.
pub const START: u64 = 1_767_225_600;
pub const INSPECTION_SECS: u64 = 7 * DAY_SECS;
pub const CONTEST_SECS: u64 = 7 * DAY_SECS;
pub const APPROVAL_SECS: u64 = 7 * DAY_SECS;
pub const DEADLINE_SECS: u64 = 30 * DAY_SECS;
pub const TIER_MAX: i128 = 2_000;
pub const START_ALLOCATED: i128 = 1_000;
/// Minted to the depositor, so deposits of any test size succeed.
pub const MINTED: i128 = 1_000_000_000;

/// The outcome of a `try_` call, flattened to the contract error.
pub type Outcome<T> = Result<T, Error>;

pub struct Fixture {
    pub env: Env,
    pub contract: Address,
    pub token: Address,
    pub issuer: Address,
    pub admin: Address,
    pub finance: Address,
    pub requester: Address,
    pub approver1: Address,
    pub approver2: Address,
    pub receiver: Address,
    pub seller: Address,
    pub arbiter: Address,
    pub seller_payout: Address,
    pub budget_id: u32,
}

impl Fixture {
    /// Deploys the contract with one tier (2,000 needs 2 approvals), adds
    /// members, deposits 1,000 from Finance and allocates it to budget 1.
    pub fn new() -> Self {
        let f = Self::bare();
        f.client().set_member(&f.admin, &f.finance, &role::FINANCE);
        f.client()
            .set_member(&f.admin, &f.requester, &role::REQUESTER);
        f.client()
            .set_member(&f.admin, &f.approver1, &role::APPROVER);
        f.client()
            .set_member(&f.admin, &f.approver2, &role::APPROVER);
        f.client()
            .set_member(&f.admin, &f.receiver, &role::RECEIVER);
        f.client().deposit(&f.finance, &START_ALLOCATED);
        let budget_id = f.client().create_budget(&f.finance, &f.hash(1));
        f.client()
            .allocate(&f.finance, &budget_id, &START_ALLOCATED);
        Fixture { budget_id, ..f }
    }

    /// Deploys the contract and the token only. The admin is the only member
    /// and no budget exists. Finance holds minted tokens for deposits.
    pub fn bare() -> Self {
        let env = Env::default();
        env.mock_all_auths();
        env.ledger().set_timestamp(START);
        env.ledger().set_sequence_number(1_000);
        let issuer = Address::generate(&env);
        let asset = env.register_stellar_asset_contract_v2(issuer.clone());
        // Lets tests revoke an account's authorization, as a USDC issuer can.
        asset
            .issuer()
            .set_flag(soroban_sdk::testutils::IssuerFlags::RevocableFlag);
        asset
            .issuer()
            .set_flag(soroban_sdk::testutils::IssuerFlags::ClawbackEnabledFlag);
        let token = asset.address();
        let admin = Address::generate(&env);
        let finance = Address::generate(&env);
        let tiers = vec![
            &env,
            Tier {
                max_amount: TIER_MAX,
                approvals: 2,
            },
        ];
        let contract = env.register(
            OrgContract,
            (
                admin.clone(),
                token.clone(),
                tiers,
                INSPECTION_SECS,
                CONTEST_SECS,
            ),
        );
        StellarAssetClient::new(&env, &token).mint(&finance, &MINTED);
        let seller = Address::generate(&env);
        StellarAssetClient::new(&env, &token).mint(&seller, &MINTED);
        Fixture {
            requester: Address::generate(&env),
            approver1: Address::generate(&env),
            approver2: Address::generate(&env),
            receiver: Address::generate(&env),
            arbiter: Address::generate(&env),
            seller_payout: Address::generate(&env),
            seller,
            env,
            contract,
            token,
            issuer,
            admin,
            finance,
            budget_id: 0,
        }
    }

    pub fn client(&self) -> OrgContractClient<'_> {
        OrgContractClient::new(&self.env, &self.contract)
    }

    pub fn token_client(&self) -> TokenClient<'_> {
        TokenClient::new(&self.env, &self.token)
    }

    pub fn asset_client(&self) -> StellarAssetClient<'_> {
        StellarAssetClient::new(&self.env, &self.token)
    }

    pub fn balance(&self, of: &Address) -> i128 {
        self.token_client().balance(of)
    }

    /// A 32-byte hash that is different for every `n`.
    pub fn hash(&self, n: u8) -> BytesN<32> {
        BytesN::from_array(&self.env, &[n; 32])
    }

    pub fn now(&self) -> u64 {
        self.env.ledger().timestamp()
    }

    pub fn advance(&self, secs: u64) {
        let now = self.now();
        self.env.ledger().set_timestamp(now + secs);
        // About one ledger every 5 seconds.
        let seq = self.env.ledger().sequence();
        self.env
            .ledger()
            .set_sequence_number(seq + (secs / 5) as u32 + 1);
    }

    pub fn set_time(&self, at: u64) {
        assert!(at >= self.now(), "time only moves forward");
        self.advance(at - self.now());
    }

    /// A new member with these roles.
    pub fn member(&self, roles: u32) -> Address {
        let member = Address::generate(&self.env);
        self.client().set_member(&self.admin, &member, &roles);
        member
    }

    pub fn lines(&self, lines: &[(u64, i128)]) -> Vec<LineInput> {
        let mut out = Vec::new(&self.env);
        for (quantity, unit_price) in lines {
            out.push_back(LineInput {
                quantity: *quantity,
                unit_price: *unit_price,
            });
        }
        out
    }

    /// An order input for budget 1 with the fixture's receiver, seller and
    /// arbiter; approval window 7 days, delivery deadline 30 days.
    pub fn po_input(&self, lines: &[(u64, i128)]) -> PoInput {
        PoInput {
            budget_id: self.budget_id,
            receiver: self.receiver.clone(),
            seller: self.seller.clone(),
            arbiter: self.arbiter.clone(),
            lines: self.lines(lines),
            approval_expires_at: self.now() + APPROVAL_SECS,
            delivery_deadline: self.now() + DEADLINE_SECS,
            metadata_hash: self.hash(9),
        }
    }

    /// The canonical order: 10 x 50.
    pub fn canonical_input(&self) -> PoInput {
        self.po_input(&[(10, 50)])
    }

    pub fn submit(&self, lines: &[(u64, i128)]) -> u64 {
        self.client()
            .submit_po(&self.requester, &self.po_input(lines))
    }

    /// Submit and approve twice: Approved, funds reserved.
    pub fn approved(&self, lines: &[(u64, i128)]) -> u64 {
        let po_id = self.submit(lines);
        self.client().approve_po(&self.approver1, &po_id);
        self.client().approve_po(&self.approver2, &po_id);
        assert_eq!(self.po(po_id).status, PoStatus::Approved);
        po_id
    }

    /// Submit, approve twice and acknowledge: Active.
    pub fn active(&self, lines: &[(u64, i128)]) -> u64 {
        let po_id = self.approved(lines);
        self.client().acknowledge_po(&self.seller, &po_id);
        assert_eq!(self.po(po_id).status, PoStatus::Active);
        po_id
    }

    /// The canonical 10 x 50 order, Active.
    pub fn canonical_active(&self) -> u64 {
        self.active(&[(10, 50)])
    }

    pub fn quantities(&self, values: &[u64]) -> Vec<u64> {
        Vec::from_slice(&self.env, values)
    }

    pub fn deliver(&self, po_id: u64, claimed: &[u64]) -> u32 {
        self.client().submit_delivery(
            &self.seller,
            &po_id,
            &self.quantities(claimed),
            &self.hash(2),
        )
    }

    pub fn review(&self, po_id: u64, accepted: &[u64]) {
        self.client().review_delivery(
            &self.receiver,
            &po_id,
            &self.quantities(accepted),
            &self.hash(3),
        );
    }

    pub fn po(&self, po_id: u64) -> PurchaseOrder {
        self.client().po(&po_id)
    }

    pub fn budget(&self) -> Budget {
        self.client().budget(&self.budget_id)
    }

    pub fn budget_by(&self, budget_id: u32) -> Budget {
        self.client().budget(&budget_id)
    }

    pub fn last_delivery_status(&self, po_id: u64) -> DeliveryStatus {
        let po = self.po(po_id);
        self.client().delivery(&po_id, &po.delivery_count).status
    }

    /// Available, reserved and spent of the fixture's budget.
    pub fn assert_budget(&self, available: i128, reserved: i128, spent: i128) {
        let b = self.budget();
        assert_eq!(
            (b.available, b.reserved, b.spent),
            (available, reserved, spent),
            "budget {} (available, reserved, spent)",
            self.budget_id
        );
        assert_eq!(b.allocated, available + reserved + spent);
    }

    /// Snapshot of everything money-related, to prove a failed call changed
    /// nothing.
    pub fn snapshot(&self) -> Snapshot {
        let client = self.client();
        let mut budgets = std::vec::Vec::new();
        let mut id = 1;
        while let Ok(Ok(b)) = client.try_budget(&id) {
            budgets.push(b);
            id += 1;
        }
        let mut orders = std::vec::Vec::new();
        let mut id = 1;
        while let Ok(Ok(po)) = client.try_po(&id) {
            orders.push(po);
            id += 1;
        }
        Snapshot {
            treasury: client.treasury(),
            budgets,
            orders,
            contract_balance: self.balance(&self.contract),
            seller_balance: self.balance(&self.seller),
            payout_balance: self.balance(&self.seller_payout),
        }
    }

    /// ARCHITECTURE.md section 5.4, recomputed from the views.
    pub fn check_invariants(&self) {
        let snap = self.snapshot();
        let mut custody = snap.treasury.unallocated;
        assert!(snap.treasury.unallocated >= 0);
        for b in &snap.budgets {
            assert!(b.available >= 0 && b.reserved >= 0 && b.spent >= 0, "{b:?}");
            assert_eq!(
                b.allocated,
                b.available + b.reserved + b.spent,
                "allocated equation, budget {}",
                b.id
            );
            let reserved: i128 = snap
                .orders
                .iter()
                .filter(|po| po.budget_id == b.id)
                .filter(|po| matches!(po.status, PoStatus::Approved | PoStatus::Active))
                .map(|po| po.total - po.paid)
                .sum();
            assert_eq!(b.reserved, reserved, "reserved equation, budget {}", b.id);
            let spent: i128 = snap
                .orders
                .iter()
                .filter(|po| po.budget_id == b.id)
                .map(|po| po.paid - po.refunded)
                .sum();
            assert_eq!(b.spent, spent, "spent equation, budget {}", b.id);
            custody += b.available + b.reserved;
        }
        assert_eq!(snap.treasury.custody, custody, "custody equation");
        assert!(
            snap.contract_balance >= snap.treasury.custody,
            "token balance {} below custody {}",
            snap.contract_balance,
            snap.treasury.custody
        );
        for po in &snap.orders {
            assert!(po.paid <= po.total, "order {} paid over total", po.id);
            assert!(po.refunded <= po.paid, "order {} refunded over paid", po.id);
            let accepted_value: i128 = po
                .lines
                .iter()
                .map(|l| i128::from(l.accepted) * l.unit_price)
                .sum();
            assert_eq!(
                po.paid, accepted_value,
                "order {} paid != accepted value",
                po.id
            );
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Snapshot {
    pub treasury: proviso_org::types::Treasury,
    pub budgets: std::vec::Vec<Budget>,
    pub orders: std::vec::Vec<PurchaseOrder>,
    pub contract_balance: i128,
    pub seller_balance: i128,
    pub payout_balance: i128,
}

/// Flatten a `try_` result to the contract error. Panics on a host error
/// (such as a missing signature or a failed token transfer), which has no
/// contract error number.
pub fn outcome<T, E: core::fmt::Debug>(
    result: Result<Result<T, E>, Result<Error, soroban_sdk::InvokeError>>,
) -> Outcome<T> {
    match result {
        Ok(Ok(value)) => Ok(value),
        Ok(Err(e)) => panic!("conversion error: {e:?}"),
        Err(Ok(error)) => Err(error),
        Err(Err(e)) => panic!("host error, not a contract error: {e:?}"),
    }
}

/// True when the `try_` result is a host-level abort, such as a failed
/// token transfer or missing authorization, rather than a contract error.
pub fn is_host_error<T, E>(
    result: &Result<Result<T, E>, Result<Error, soroban_sdk::InvokeError>>,
) -> bool {
    matches!(result, Err(Err(_)))
}

/// Assert a `try_` call failed with exactly this contract error.
#[macro_export]
macro_rules! assert_err {
    ($call:expr, $error:expr) => {{
        let result = $crate::common::outcome($call);
        match result {
            Err(e) if e == $error => {}
            other => panic!("expected {:?}, got {:?}", $error, other),
        }
    }};
}

/// Run a call that must fail, and check it changed nothing.
#[macro_export]
macro_rules! assert_err_unchanged {
    ($f:expr, $call:expr, $error:expr) => {{
        let before = $f.snapshot();
        $crate::assert_err!($call, $error);
        assert_eq!($f.snapshot(), before, "a failed call changed state");
    }};
}

impl Fixture {
    /// Number of events the organization contract has emitted so far.
    pub fn event_count(&self) -> usize {
        use soroban_sdk::testutils::Events as _;
        self.env
            .events()
            .all()
            .filter_by_contract(&self.contract)
            .events()
            .len()
    }
}
