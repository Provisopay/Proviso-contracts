//! Proviso organization contract.
//!
//! **Scaffold only.** The constructor fails on purpose, so this version cannot be
//! deployed or hold money. Every function returns `Error::NotImplemented`.
//!
//! This file holds public functions only. Logic belongs in the modules.
//! Design: ARCHITECTURE.md section 5. Tasks: C-05 to C-15 in ROADMAP.md.

#![no_std]
// Stubs do not use their arguments yet. Remove in C-15.
#![allow(unused_variables)]

mod budget;
mod delivery;
pub mod errors;
pub mod events;
mod order;
mod payment;
mod roles;
pub mod storage;
mod treasury;
pub mod types;

use errors::Error;
use soroban_sdk::{contract, contractimpl, panic_with_error, Address, BytesN, Env, Vec};
use types::*;

#[contract]
pub struct OrgContract;

#[contractimpl]
impl OrgContract {
    pub fn __constructor(
        env: Env,
        admin: Address,
        token: Address,
        tiers: Vec<Tier>,
        inspection_secs: u64,
        contest_secs: u64,
    ) {
        panic_with_error!(&env, Error::NotImplemented)
    }

    // --- Treasury ---

    pub fn deposit(env: Env, from: Address, amount: i128) -> Result<(), Error> {
        Err(Error::NotImplemented)
    }

    pub fn request_withdrawal(
        env: Env,
        caller: Address,
        to: Address,
        amount: i128,
    ) -> Result<u64, Error> {
        Err(Error::NotImplemented)
    }

    pub fn approve_withdrawal(env: Env, caller: Address, withdrawal_id: u64) -> Result<(), Error> {
        Err(Error::NotImplemented)
    }

    pub fn reconcile(env: Env) -> Result<i128, Error> {
        Err(Error::NotImplemented)
    }

    // --- Budgets ---

    pub fn create_budget(env: Env, caller: Address, name_hash: BytesN<32>) -> Result<u32, Error> {
        Err(Error::NotImplemented)
    }

    pub fn allocate(env: Env, caller: Address, budget_id: u32, amount: i128) -> Result<(), Error> {
        Err(Error::NotImplemented)
    }

    pub fn deallocate(
        env: Env,
        caller: Address,
        budget_id: u32,
        amount: i128,
    ) -> Result<(), Error> {
        Err(Error::NotImplemented)
    }

    pub fn set_budget_active(
        env: Env,
        caller: Address,
        budget_id: u32,
        active: bool,
    ) -> Result<(), Error> {
        Err(Error::NotImplemented)
    }

    // --- Organization ---

    pub fn set_member(env: Env, caller: Address, member: Address, roles: u32) -> Result<(), Error> {
        Err(Error::NotImplemented)
    }

    pub fn set_config(
        env: Env,
        caller: Address,
        tiers: Vec<Tier>,
        inspection_secs: u64,
        contest_secs: u64,
    ) -> Result<(), Error> {
        Err(Error::NotImplemented)
    }

    pub fn set_frozen(env: Env, caller: Address, frozen: bool) -> Result<(), Error> {
        Err(Error::NotImplemented)
    }

    // --- Orders ---

    pub fn submit_po(env: Env, caller: Address, input: PoInput) -> Result<u64, Error> {
        Err(Error::NotImplemented)
    }

    pub fn approve_po(env: Env, caller: Address, po_id: u64) -> Result<(), Error> {
        Err(Error::NotImplemented)
    }

    pub fn reject_po(env: Env, caller: Address, po_id: u64) -> Result<(), Error> {
        Err(Error::NotImplemented)
    }

    pub fn cancel_po(env: Env, caller: Address, po_id: u64) -> Result<(), Error> {
        Err(Error::NotImplemented)
    }

    pub fn acknowledge_po(env: Env, seller: Address, po_id: u64) -> Result<(), Error> {
        Err(Error::NotImplemented)
    }

    pub fn decline_po(env: Env, seller: Address, po_id: u64) -> Result<(), Error> {
        Err(Error::NotImplemented)
    }

    pub fn extend_deadline(
        env: Env,
        caller: Address,
        po_id: u64,
        deadline: u64,
    ) -> Result<(), Error> {
        Err(Error::NotImplemented)
    }

    pub fn set_payout(env: Env, seller: Address, po_id: u64, payout: Address) -> Result<(), Error> {
        Err(Error::NotImplemented)
    }

    pub fn close_po(env: Env, caller: Address, po_id: u64) -> Result<(), Error> {
        Err(Error::NotImplemented)
    }

    pub fn seller_close(env: Env, seller: Address, po_id: u64) -> Result<(), Error> {
        Err(Error::NotImplemented)
    }

    pub fn refund(env: Env, seller: Address, po_id: u64, amount: i128) -> Result<(), Error> {
        Err(Error::NotImplemented)
    }

    pub fn reassign_receiver(
        env: Env,
        caller: Address,
        po_id: u64,
        receiver: Address,
    ) -> Result<(), Error> {
        Err(Error::NotImplemented)
    }

    // --- Delivery and disputes ---

    pub fn submit_delivery(
        env: Env,
        seller: Address,
        po_id: u64,
        claimed: Vec<u64>,
        evidence_hash: BytesN<32>,
    ) -> Result<u32, Error> {
        Err(Error::NotImplemented)
    }

    pub fn review_delivery(
        env: Env,
        receiver: Address,
        po_id: u64,
        accepted: Vec<u64>,
        review_hash: BytesN<32>,
    ) -> Result<(), Error> {
        Err(Error::NotImplemented)
    }

    pub fn escalate(env: Env, seller: Address, po_id: u64) -> Result<(), Error> {
        Err(Error::NotImplemented)
    }

    pub fn resolve(
        env: Env,
        arbiter: Address,
        po_id: u64,
        accepted: Vec<u64>,
        ruling_hash: BytesN<32>,
    ) -> Result<(), Error> {
        Err(Error::NotImplemented)
    }

    pub fn raise_acceptance(
        env: Env,
        caller: Address,
        po_id: u64,
        accepted: Vec<u64>,
    ) -> Result<(), Error> {
        Err(Error::NotImplemented)
    }

    pub fn drop_dispute(env: Env, seller: Address, po_id: u64) -> Result<(), Error> {
        Err(Error::NotImplemented)
    }

    pub fn propose_arbiter(
        env: Env,
        caller: Address,
        po_id: u64,
        arbiter: Address,
    ) -> Result<(), Error> {
        Err(Error::NotImplemented)
    }

    pub fn accept_arbiter(
        env: Env,
        seller: Address,
        po_id: u64,
        arbiter: Address,
    ) -> Result<(), Error> {
        Err(Error::NotImplemented)
    }

    // --- Views ---

    pub fn config(env: Env) -> Result<Config, Error> {
        Err(Error::NotImplemented)
    }

    pub fn treasury(env: Env) -> Result<Treasury, Error> {
        Err(Error::NotImplemented)
    }

    pub fn member(env: Env, member: Address) -> Result<u32, Error> {
        Err(Error::NotImplemented)
    }

    pub fn budget(env: Env, budget_id: u32) -> Result<Budget, Error> {
        Err(Error::NotImplemented)
    }

    pub fn po(env: Env, po_id: u64) -> Result<PurchaseOrder, Error> {
        Err(Error::NotImplemented)
    }

    pub fn delivery(env: Env, po_id: u64, number: u32) -> Result<Delivery, Error> {
        Err(Error::NotImplemented)
    }

    pub fn withdrawal(env: Env, withdrawal_id: u64) -> Result<Withdrawal, Error> {
        Err(Error::NotImplemented)
    }
}
