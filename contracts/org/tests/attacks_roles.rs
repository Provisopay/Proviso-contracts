//! Role attacks. Task: C-18. Design: ARCHITECTURE.md section 9.

mod common;

use common::{Fixture, INSPECTION_SECS};
use proviso_org::errors::Error;
use proviso_org::types::{role, PoStatus};
use soroban_sdk::testutils::Address as _;
use soroban_sdk::Address;

#[test]
fn approving_twice_counts_once() {
    let f = Fixture::new();
    let po = f.submit(&[(10, 50)]);
    f.client().approve_po(&f.approver1, &po);
    for _ in 0..3 {
        assert_err_unchanged!(
            f,
            f.client().try_approve_po(&f.approver1, &po),
            Error::AlreadyApproved
        );
    }
    assert_eq!(f.po(po).status, PoStatus::Pending);
    f.assert_budget(1_000, 0, 0);
}

#[test]
fn approving_your_own_order_fails_even_with_the_role() {
    let f = Fixture::new();
    f.client().set_member(&f.admin, &f.requester, &role::ALL);
    let po = f.client().submit_po(&f.requester, &f.canonical_input());
    assert_err_unchanged!(
        f,
        f.client().try_approve_po(&f.requester, &po),
        Error::RoleConflict
    );
}

#[test]
fn removed_roles_stop_working_at_once() {
    let f = Fixture::new();
    let po = f.canonical_active();
    f.deliver(po, &[10]);
    let c = f.client();
    f.client().set_member(&f.admin, &f.finance, &0);
    f.client().set_member(&f.admin, &f.requester, &0);
    f.client().set_member(&f.admin, &f.approver1, &0);
    f.client().set_member(&f.admin, &f.receiver, &0);
    let before = f.snapshot();
    assert_err!(
        c.try_create_budget(&f.finance, &f.hash(1)),
        Error::NotAuthorized
    );
    assert_err!(c.try_allocate(&f.finance, &1, &1), Error::NotAuthorized);
    assert_err!(
        c.try_extend_deadline(&f.finance, &po, &(f.now() + 99)),
        Error::NotAuthorized
    );
    assert_err!(
        c.try_submit_po(&f.requester, &f.canonical_input()),
        Error::NotAuthorized
    );
    assert_err!(c.try_approve_po(&f.approver1, &po), Error::NotAuthorized);
    assert_err!(
        c.try_review_delivery(&f.receiver, &po, &f.quantities(&[10]), &f.hash(1)),
        Error::NotAuthorized
    );
    assert_eq!(f.snapshot(), before);
    // A removed Admin too.
    let second = f.member(role::ADMIN);
    f.client().set_member(&second, &f.admin, &0);
    assert_err!(
        c.try_set_member(&f.admin, &f.admin, &role::ADMIN),
        Error::NotAuthorized
    );
    assert_err!(c.try_set_frozen(&f.admin, &true), Error::NotAuthorized);
}

#[test]
fn role_removed_then_given_back_works_again_but_old_approvals_stay_unique() {
    let f = Fixture::new();
    let po = f.submit(&[(10, 50)]);
    f.client().approve_po(&f.approver1, &po);
    f.client().set_member(&f.admin, &f.approver1, &0);
    f.client()
        .set_member(&f.admin, &f.approver1, &role::APPROVER);
    assert_err!(
        f.client().try_approve_po(&f.approver1, &po),
        Error::AlreadyApproved
    );
    let second = f.submit(&[(1, 1)]);
    f.client().approve_po(&f.approver1, &second);
}

#[test]
fn stale_approval_does_not_reserve() {
    let f = Fixture::new();
    let po = f.submit(&[(10, 50)]);
    f.client().approve_po(&f.approver1, &po);
    f.client().set_member(&f.admin, &f.approver1, &0);
    f.client().approve_po(&f.approver2, &po);
    assert_eq!(f.po(po).status, PoStatus::Pending);
    f.assert_budget(1_000, 0, 0);
}

#[test]
fn swapped_arbiter_proposal_fails() {
    let f = Fixture::new();
    let po = f.canonical_active();
    f.deliver(po, &[10]);
    f.advance(INSPECTION_SECS);
    f.client().escalate(&f.seller, &po);
    let honest = Address::generate(&f.env);
    let crooked = Address::generate(&f.env);
    f.client().propose_arbiter(&f.admin, &po, &honest);
    f.client().propose_arbiter(&f.admin, &po, &crooked);
    assert_err!(
        f.client().try_accept_arbiter(&f.seller, &po, &honest),
        Error::ArbiterMismatch
    );
    assert_eq!(f.po(po).arbiter, f.arbiter, "the original arbiter stays");
    // The seller cannot pick an arbiter Admin never proposed either.
    let own = Address::generate(&f.env);
    assert_err!(
        f.client().try_accept_arbiter(&f.seller, &po, &own),
        Error::ArbiterMismatch
    );
}

#[test]
fn every_member_is_refused_for_functions_of_other_roles() {
    let f = Fixture::new();
    let po = f.canonical_active();
    let c = f.client();
    let h = f.hash(1);
    let q = f.quantities(&[1]);
    // Finance-only functions.
    for caller in [&f.admin, &f.requester, &f.approver1, &f.receiver] {
        assert_err!(c.try_create_budget(caller, &h), Error::NotAuthorized);
        assert_err!(
            c.try_request_withdrawal(caller, caller, &1),
            Error::NotAuthorized
        );
        assert_err!(c.try_close_po(caller, &po), Error::NotAuthorized);
    }
    // Admin-only functions.
    for caller in [&f.finance, &f.requester, &f.approver1, &f.receiver] {
        assert_err!(c.try_set_frozen(caller, &true), Error::NotAuthorized);
        assert_err!(
            c.try_reassign_receiver(caller, &po, &f.receiver),
            Error::NotAuthorized
        );
        assert_err!(
            c.try_propose_arbiter(caller, &po, caller),
            Error::NotAuthorized
        );
        assert_err!(
            c.try_raise_acceptance(caller, &po, &q),
            Error::NotAuthorized
        );
    }
    // Seller-only functions, tried by every member.
    for caller in [
        &f.admin,
        &f.finance,
        &f.requester,
        &f.approver1,
        &f.receiver,
    ] {
        assert_err!(
            c.try_submit_delivery(caller, &po, &q, &h),
            Error::NotAuthorized
        );
        assert_err!(c.try_set_payout(caller, &po, caller), Error::NotAuthorized);
        assert_err!(c.try_seller_close(caller, &po), Error::NotAuthorized);
        assert_err!(c.try_refund(caller, &po, &1), Error::NotAuthorized);
        assert_err!(c.try_escalate(caller, &po), Error::NotAuthorized);
        assert_err!(c.try_drop_dispute(caller, &po), Error::NotAuthorized);
        assert_err!(
            c.try_accept_arbiter(caller, &po, caller),
            Error::NotAuthorized
        );
        assert_err!(c.try_resolve(caller, &po, &q, &h), Error::NotAuthorized);
    }
    f.assert_budget(500, 500, 0);
}

#[test]
fn one_person_with_several_roles_cannot_fill_two_seats_on_one_order() {
    let f = Fixture::new();
    // Requester + Approver + Receiver in one person.
    let one = f.member(role::REQUESTER | role::APPROVER | role::RECEIVER);
    let mut input = f.canonical_input();
    input.receiver = one.clone();
    assert_err!(f.client().try_submit_po(&one, &input), Error::RoleConflict);
    let po = f.client().submit_po(&one, &f.canonical_input());
    assert_err!(f.client().try_approve_po(&one, &po), Error::RoleConflict);
    // Approver + Receiver: approving an order, then being made its receiver.
    let two = f.member(role::APPROVER | role::RECEIVER);
    f.client().approve_po(&two, &po);
    assert_err!(
        f.client().try_reassign_receiver(&f.admin, &po, &two),
        Error::RoleConflict
    );
    // Finance + Admin: withdrawal still needs a second person.
    let three = f.member(role::FINANCE | role::ADMIN);
    f.client().deposit(&f.finance, &10);
    let id = f.client().request_withdrawal(&three, &three, &10);
    assert_err!(
        f.client().try_approve_withdrawal(&three, &id),
        Error::RoleConflict
    );
}

#[test]
fn missing_signatures_are_refused_everywhere() {
    let f = Fixture::new();
    let po = f.canonical_active();
    f.deliver(po, &[10]);
    let before = f.snapshot();
    f.env.set_auths(&[]);
    let c = f.client();
    assert!(common::is_host_error(&c.try_deposit(&f.finance, &1)));
    assert!(common::is_host_error(&c.try_set_member(
        &f.admin,
        &f.seller,
        &role::ADMIN
    )));
    assert!(common::is_host_error(
        &c.try_submit_po(&f.requester, &f.canonical_input())
    ));
    assert!(common::is_host_error(&c.try_review_delivery(
        &f.receiver,
        &po,
        &f.quantities(&[10]),
        &f.hash(1)
    )));
    assert!(common::is_host_error(&c.try_seller_close(&f.seller, &po)));
    assert!(common::is_host_error(&c.try_refund(&f.seller, &po, &1)));
    assert!(common::is_host_error(&c.try_set_frozen(&f.admin, &true)));
    assert_eq!(f.snapshot(), before);
}

/// An Admin cannot block a contested settlement by giving the arbiter or
/// the seller a role after escalation (ARCHITECTURE.md 5.8).
#[test]
fn admin_cannot_block_a_ruling_with_a_role_grant() {
    let f = Fixture::new();
    let po = f.canonical_active();
    // A second order, opened while the seller and arbiter are still outsiders.
    let po2 = f.canonical_active();
    f.deliver(po, &[10]);
    f.review(po, &[2]);
    f.client().escalate(&f.seller, &po);
    f.client().set_member(&f.admin, &f.arbiter, &role::RECEIVER);
    f.client().set_member(&f.admin, &f.seller, &role::REQUESTER);
    // The ruling, the refund and the seller's close all still work.
    f.client()
        .resolve(&f.arbiter, &po, &f.quantities(&[7]), &f.hash(1));
    // Both orders reserve 500; the ruling pays 350 of the first.
    f.assert_budget(0, 650, 350);
    f.client().refund(&f.seller, &po, &50);
    f.client().seller_close(&f.seller, &po);
    f.assert_budget(200, 500, 300);
    // A replacement proposed for a member seller can still be accepted.
    let new = Address::generate(&f.env);
    f.client().propose_arbiter(&f.admin, &po2, &new);
    f.client().accept_arbiter(&f.seller, &po2, &new);
    assert_eq!(f.po(po2).arbiter, new);
}
