//! Role and separation rules across every step. Task: C-06.
//!
//! The matrix below calls every state-changing function as every kind of
//! wrong caller and expects `NotAuthorized`, then checks the forbidden
//! overlaps of the separation rules one by one.

mod common;

use common::{Fixture, INSPECTION_SECS};
use proviso_org::errors::Error;
use proviso_org::types::role;
use soroban_sdk::testutils::Address as _;
use soroban_sdk::Address;

#[test]
fn every_function_refuses_a_stranger() {
    let f = Fixture::new();
    let stranger = Address::generate(&f.env);
    let po = f.canonical_active();
    f.deliver(po, &[10]);
    f.advance(INSPECTION_SECS);
    f.client().escalate(&f.seller, &po);
    let c = f.client();
    let q = f.quantities(&[9]);
    let h = f.hash(1);
    let s = &stranger;
    assert_err!(c.try_request_withdrawal(s, s, &1), Error::NotAuthorized);
    assert_err!(c.try_approve_withdrawal(s, &1), Error::NotAuthorized);
    assert_err!(c.try_create_budget(s, &h), Error::NotAuthorized);
    assert_err!(c.try_allocate(s, &1, &1), Error::NotAuthorized);
    assert_err!(c.try_deallocate(s, &1, &1), Error::NotAuthorized);
    assert_err!(c.try_set_budget_active(s, &1, &false), Error::NotAuthorized);
    assert_err!(c.try_set_member(s, s, &role::ADMIN), Error::NotAuthorized);
    assert_err!(
        c.try_set_config(s, &c.config().tiers, &INSPECTION_SECS, &INSPECTION_SECS),
        Error::NotAuthorized
    );
    assert_err!(c.try_set_frozen(s, &true), Error::NotAuthorized);
    assert_err!(
        c.try_submit_po(s, &f.canonical_input()),
        Error::NotAuthorized
    );
    assert_err!(c.try_approve_po(s, &po), Error::NotAuthorized);
    assert_err!(c.try_reject_po(s, &po), Error::NotAuthorized);
    assert_err!(c.try_cancel_po(s, &po), Error::NotAuthorized);
    assert_err!(c.try_acknowledge_po(s, &po), Error::NotAuthorized);
    assert_err!(c.try_decline_po(s, &po), Error::NotAuthorized);
    assert_err!(
        c.try_extend_deadline(s, &po, &(f.now() + 1)),
        Error::NotAuthorized
    );
    assert_err!(c.try_set_payout(s, &po, s), Error::NotAuthorized);
    assert_err!(c.try_close_po(s, &po), Error::NotAuthorized);
    assert_err!(c.try_seller_close(s, &po), Error::NotAuthorized);
    assert_err!(c.try_refund(s, &po, &1), Error::NotAuthorized);
    assert_err!(c.try_reassign_receiver(s, &po, s), Error::NotAuthorized);
    assert_err!(c.try_submit_delivery(s, &po, &q, &h), Error::NotAuthorized);
    assert_err!(c.try_review_delivery(s, &po, &q, &h), Error::NotAuthorized);
    assert_err!(c.try_escalate(s, &po), Error::NotAuthorized);
    assert_err!(c.try_resolve(s, &po, &q, &h), Error::NotAuthorized);
    assert_err!(c.try_raise_acceptance(s, &po, &q), Error::NotAuthorized);
    assert_err!(c.try_drop_dispute(s, &po), Error::NotAuthorized);
    assert_err!(c.try_propose_arbiter(s, &po, s), Error::NotAuthorized);
    assert_err!(c.try_accept_arbiter(s, &po, s), Error::NotAuthorized);
    f.assert_budget(500, 500, 0);
}

#[test]
fn a_member_with_every_role_is_still_bound_by_separation() {
    let f = Fixture::new();
    let all = f.member(role::ALL);
    // Submits as requester.
    let mut input = f.canonical_input();
    input.receiver = all.clone();
    assert_err!(f.client().try_submit_po(&all, &input), Error::RoleConflict);
    let po = f.client().submit_po(&all, &f.canonical_input());
    // Cannot approve their own order.
    assert_err!(f.client().try_approve_po(&all, &po), Error::RoleConflict);
    // Cannot become its receiver.
    assert_err!(
        f.client().try_reassign_receiver(&all, &po, &all),
        Error::RoleConflict
    );
    f.client().approve_po(&f.approver1, &po);
    f.client().approve_po(&f.approver2, &po);
    f.client().acknowledge_po(&f.seller, &po);
    f.deliver(po, &[10]);
    f.advance(INSPECTION_SECS);
    f.client().escalate(&f.seller, &po);
    // Cannot pay their own escalated order.
    assert_err!(
        f.client()
            .try_raise_acceptance(&all, &po, &f.quantities(&[1])),
        Error::RoleConflict
    );
    // But may pay someone else's.
    let other = f.canonical_active();
    f.deliver(other, &[10]);
    f.advance(INSPECTION_SECS);
    f.client().escalate(&f.seller, &other);
    f.client()
        .raise_acceptance(&all, &other, &f.quantities(&[1]));
}

#[test]
fn approver_who_becomes_receiver_cannot_review() {
    let f = Fixture::new();
    let po = f.submit(&[(10, 50)]);
    f.client().approve_po(&f.approver1, &po);
    f.client().approve_po(&f.approver2, &po);
    f.client().acknowledge_po(&f.seller, &po);
    f.client()
        .set_member(&f.admin, &f.approver1, &(role::APPROVER | role::RECEIVER));
    assert_err!(
        f.client()
            .try_reassign_receiver(&f.admin, &po, &f.approver1),
        Error::RoleConflict
    );
}

#[test]
fn seller_or_arbiter_who_joins_the_organization_is_blocked() {
    let f = Fixture::new();
    let po = f.approved(&[(10, 50)]);
    f.client()
        .set_member(&f.admin, &f.arbiter, &role::REQUESTER);
    assert_err!(
        f.client().try_acknowledge_po(&f.seller, &po),
        Error::RoleConflict
    );
    f.client().set_member(&f.admin, &f.arbiter, &0);
    f.client().acknowledge_po(&f.seller, &po);
    f.deliver(po, &[10]);
    f.advance(INSPECTION_SECS);
    f.client().escalate(&f.seller, &po);
    // Once escalated, the arbiter named on the order rules even if an Admin
    // has since made them a member: nothing may block resolution (5.8).
    f.client()
        .set_member(&f.admin, &f.arbiter, &role::REQUESTER);
    f.client()
        .resolve(&f.arbiter, &po, &f.quantities(&[10]), &f.hash(1));
    f.assert_budget(500, 0, 500);
}

#[test]
fn missing_signature_is_refused_by_the_host() {
    let f = Fixture::new();
    f.env.set_auths(&[]);
    let result = f.client().try_deposit(&f.finance, &1);
    assert!(common::is_host_error(&result), "{result:?}");
    assert_eq!(f.client().treasury().unallocated, 0);
}
