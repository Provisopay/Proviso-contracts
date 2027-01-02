//! Proviso organization contract.
//!
//! One contract per organization, one token. An approved order reserves a
//! department's budget, the seller is paid only for accepted items, and the
//! remainder returns to that budget.
//!
//! This file holds the public functions only. Logic lives in the modules,
//! one file per function group. Design: ARCHITECTURE.md section 5.
//! Tasks: C-05 to C-15 in ROADMAP.md.
//!
//! There is no upgrade function and no way to block settlement.

#![no_std]

mod budget;
mod delivery;
pub mod errors;
pub mod events;
mod order;
mod org;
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
    /// Runs once at deployment. `admin` becomes the first member. A
    /// constructor cannot return an error, so a bad argument aborts the
    /// deployment with the matching numbered error.
    pub fn __constructor(
        env: Env,
        admin: Address,
        token: Address,
        tiers: Vec<Tier>,
        inspection_secs: u64,
        contest_secs: u64,
    ) {
        if let Err(error) =
            org::config::init(&env, &admin, &token, &tiers, inspection_secs, contest_secs)
        {
            panic_with_error!(&env, error);
        }
    }

    // --- Treasury ---

    pub fn deposit(env: Env, from: Address, amount: i128) -> Result<(), Error> {
        storage::extend_instance(&env);
        treasury::deposit::deposit(&env, &from, amount)
    }

    pub fn request_withdrawal(
        env: Env,
        caller: Address,
        to: Address,
        amount: i128,
    ) -> Result<u64, Error> {
        storage::extend_instance(&env);
        treasury::withdrawal::request(&env, &caller, &to, amount)
    }

    pub fn approve_withdrawal(env: Env, caller: Address, withdrawal_id: u64) -> Result<(), Error> {
        storage::extend_instance(&env);
        treasury::withdrawal::approve(&env, &caller, withdrawal_id)
    }

    pub fn reconcile(env: Env) -> Result<i128, Error> {
        storage::extend_instance(&env);
        treasury::deposit::reconcile(&env)
    }

    // --- Budgets ---

    pub fn create_budget(env: Env, caller: Address, name_hash: BytesN<32>) -> Result<u32, Error> {
        storage::extend_instance(&env);
        budget::manage::create(&env, &caller, &name_hash)
    }

    pub fn allocate(env: Env, caller: Address, budget_id: u32, amount: i128) -> Result<(), Error> {
        storage::extend_instance(&env);
        budget::allocate::allocate(&env, &caller, budget_id, amount)
    }

    pub fn deallocate(
        env: Env,
        caller: Address,
        budget_id: u32,
        amount: i128,
    ) -> Result<(), Error> {
        storage::extend_instance(&env);
        budget::allocate::deallocate(&env, &caller, budget_id, amount)
    }

    pub fn set_budget_active(
        env: Env,
        caller: Address,
        budget_id: u32,
        active: bool,
    ) -> Result<(), Error> {
        storage::extend_instance(&env);
        budget::manage::set_active(&env, &caller, budget_id, active)
    }

    // --- Organization ---

    pub fn set_member(env: Env, caller: Address, member: Address, roles: u32) -> Result<(), Error> {
        storage::extend_instance(&env);
        org::members::set_member(&env, &caller, &member, roles)
    }

    pub fn set_config(
        env: Env,
        caller: Address,
        tiers: Vec<Tier>,
        inspection_secs: u64,
        contest_secs: u64,
    ) -> Result<(), Error> {
        storage::extend_instance(&env);
        org::config::set_config(&env, &caller, &tiers, inspection_secs, contest_secs)
    }

    pub fn set_frozen(env: Env, caller: Address, frozen: bool) -> Result<(), Error> {
        storage::extend_instance(&env);
        org::config::set_frozen(&env, &caller, frozen)
    }

    // --- Orders ---

    pub fn submit_po(env: Env, caller: Address, input: PoInput) -> Result<u64, Error> {
        storage::extend_instance(&env);
        order::submit::submit(&env, &caller, &input)
    }

    pub fn approve_po(env: Env, caller: Address, po_id: u64) -> Result<(), Error> {
        storage::extend_instance(&env);
        order::approve::approve(&env, &caller, po_id)
    }

    pub fn reject_po(env: Env, caller: Address, po_id: u64) -> Result<(), Error> {
        storage::extend_instance(&env);
        order::approve::reject(&env, &caller, po_id)
    }

    pub fn cancel_po(env: Env, caller: Address, po_id: u64) -> Result<(), Error> {
        storage::extend_instance(&env);
        order::cancel::cancel(&env, &caller, po_id)
    }

    pub fn acknowledge_po(env: Env, seller: Address, po_id: u64) -> Result<(), Error> {
        storage::extend_instance(&env);
        order::acknowledge::acknowledge(&env, &seller, po_id)
    }

    pub fn decline_po(env: Env, seller: Address, po_id: u64) -> Result<(), Error> {
        storage::extend_instance(&env);
        order::cancel::decline(&env, &seller, po_id)
    }

    pub fn extend_deadline(
        env: Env,
        caller: Address,
        po_id: u64,
        deadline: u64,
    ) -> Result<(), Error> {
        storage::extend_instance(&env);
        order::amend::extend_deadline(&env, &caller, po_id, deadline)
    }

    pub fn set_payout(env: Env, seller: Address, po_id: u64, payout: Address) -> Result<(), Error> {
        storage::extend_instance(&env);
        order::amend::set_payout(&env, &seller, po_id, &payout)
    }

    pub fn close_po(env: Env, caller: Address, po_id: u64) -> Result<(), Error> {
        storage::extend_instance(&env);
        order::close::close(&env, &caller, po_id)
    }

    pub fn seller_close(env: Env, seller: Address, po_id: u64) -> Result<(), Error> {
        storage::extend_instance(&env);
        order::close::seller_close(&env, &seller, po_id)
    }

    pub fn refund(env: Env, seller: Address, po_id: u64, amount: i128) -> Result<(), Error> {
        storage::extend_instance(&env);
        payment::refund::refund(&env, &seller, po_id, amount)
    }

    pub fn reassign_receiver(
        env: Env,
        caller: Address,
        po_id: u64,
        receiver: Address,
    ) -> Result<(), Error> {
        storage::extend_instance(&env);
        order::receiver::reassign(&env, &caller, po_id, &receiver)
    }

    // --- Delivery and disputes ---

    pub fn submit_delivery(
        env: Env,
        seller: Address,
        po_id: u64,
        claimed: Vec<u64>,
        evidence_hash: BytesN<32>,
    ) -> Result<u32, Error> {
        storage::extend_instance(&env);
        delivery::submit::submit(&env, &seller, po_id, &claimed, &evidence_hash)
    }

    pub fn review_delivery(
        env: Env,
        receiver: Address,
        po_id: u64,
        accepted: Vec<u64>,
        review_hash: BytesN<32>,
    ) -> Result<(), Error> {
        storage::extend_instance(&env);
        delivery::review::review(&env, &receiver, po_id, &accepted, &review_hash)
    }

    pub fn escalate(env: Env, seller: Address, po_id: u64) -> Result<(), Error> {
        storage::extend_instance(&env);
        delivery::escalate::escalate(&env, &seller, po_id)
    }

    pub fn resolve(
        env: Env,
        arbiter: Address,
        po_id: u64,
        accepted: Vec<u64>,
        ruling_hash: BytesN<32>,
    ) -> Result<(), Error> {
        storage::extend_instance(&env);
        delivery::resolve::resolve(&env, &arbiter, po_id, &accepted, &ruling_hash)
    }

    pub fn raise_acceptance(
        env: Env,
        caller: Address,
        po_id: u64,
        accepted: Vec<u64>,
    ) -> Result<(), Error> {
        storage::extend_instance(&env);
        delivery::raise::raise_acceptance(&env, &caller, po_id, &accepted)
    }

    pub fn drop_dispute(env: Env, seller: Address, po_id: u64) -> Result<(), Error> {
        storage::extend_instance(&env);
        delivery::escalate::drop_dispute(&env, &seller, po_id)
    }

    pub fn propose_arbiter(
        env: Env,
        caller: Address,
        po_id: u64,
        arbiter: Address,
    ) -> Result<(), Error> {
        storage::extend_instance(&env);
        delivery::arbiter::propose(&env, &caller, po_id, &arbiter)
    }

    pub fn accept_arbiter(
        env: Env,
        seller: Address,
        po_id: u64,
        arbiter: Address,
    ) -> Result<(), Error> {
        storage::extend_instance(&env);
        delivery::arbiter::accept(&env, &seller, po_id, &arbiter)
    }

    // --- Views ---

    pub fn config(env: Env) -> Result<Config, Error> {
        storage::config(&env)
    }

    pub fn treasury(env: Env) -> Result<Treasury, Error> {
        storage::config(&env)?;
        Ok(storage::treasury(&env))
    }

    /// Role bits of a member. Zero when the address is not a member.
    pub fn member(env: Env, member: Address) -> Result<u32, Error> {
        Ok(storage::member_roles(&env, &member))
    }

    pub fn budget(env: Env, budget_id: u32) -> Result<Budget, Error> {
        storage::budget(&env, budget_id)
    }

    pub fn po(env: Env, po_id: u64) -> Result<PurchaseOrder, Error> {
        storage::po(&env, po_id)
    }

    pub fn delivery(env: Env, po_id: u64, number: u32) -> Result<Delivery, Error> {
        storage::delivery(&env, po_id, number)
    }

    pub fn withdrawal(env: Env, withdrawal_id: u64) -> Result<Withdrawal, Error> {
        storage::withdrawal(&env, withdrawal_id)
    }
}
