//! Escalate, resolve, raise acceptance, drop dispute and replace the
//! arbiter. Tasks: C-12, C-13.

mod common;

use common::{Fixture, CONTEST_SECS, INSPECTION_SECS, MINTED};
use proviso_org::errors::Error;
use proviso_org::types::{role, DeliveryStatus, PoStatus};
use soroban_sdk::testutils::Address as _;
use soroban_sdk::Address;

/// An Active canonical order with a delivery of 10 reviewed at 8: Contestable.
fn contestable(f: &Fixture) -> u64 {
    let po = f.canonical_active();
    f.deliver(po, &[10]);
    f.review(po, &[8]);
    po
}

fn escalated(f: &Fixture) -> u64 {
    let po = contestable(f);
    f.client().escalate(&f.seller, &po);
    assert_eq!(f.last_delivery_status(po), DeliveryStatus::Escalated);
    po
}

// --- Escalate --------------------------------------------------------------

#[test]
fn seller_escalates_after_the_inspection_window_when_unreviewed() {
    let f = Fixture::new();
    let po = f.canonical_active();
    f.deliver(po, &[10]);
    assert_err!(
        f.client().try_escalate(&f.seller, &po),
        Error::InspectionStillOpen
    );
    f.advance(INSPECTION_SECS - 1);
    assert_err!(
        f.client().try_escalate(&f.seller, &po),
        Error::InspectionStillOpen
    );
    f.advance(1);
    f.client().escalate(&f.seller, &po);
    assert_eq!(f.last_delivery_status(po), DeliveryStatus::Escalated);
    f.assert_budget(500, 500, 0);
    assert_eq!(f.balance(&f.seller), MINTED, "silence pays nothing");
}

#[test]
fn seller_contests_within_the_window() {
    let f = Fixture::new();
    let po = contestable(&f);
    f.advance(CONTEST_SECS - 1);
    f.client().escalate(&f.seller, &po);
    let po2 = contestable(&f);
    f.advance(CONTEST_SECS);
    assert_err!(
        f.client().try_escalate(&f.seller, &po2),
        Error::ContestWindowClosed
    );
}

#[test]
fn escalate_wrong_callers_and_states() {
    let f = Fixture::new();
    let po = f.canonical_active();
    assert_err!(
        f.client().try_escalate(&f.seller, &po),
        Error::DeliveryNotFound
    );
    f.deliver(po, &[10]);
    f.advance(INSPECTION_SECS);
    for caller in [&f.admin, &f.finance, &f.requester, &f.receiver, &f.arbiter] {
        assert_err!(f.client().try_escalate(caller, &po), Error::NotAuthorized);
    }
    f.client().escalate(&f.seller, &po);
    assert_err!(
        f.client().try_escalate(&f.seller, &po),
        Error::WrongDeliveryStatus
    );
    f.client().drop_dispute(&f.seller, &po);
    assert_err!(
        f.client().try_escalate(&f.seller, &po),
        Error::WrongDeliveryStatus
    );
}

// --- Resolve ---------------------------------------------------------------

#[test]
fn arbiter_rules_and_only_the_increase_is_paid() {
    let f = Fixture::new();
    let po = escalated(&f);
    f.client()
        .resolve(&f.arbiter, &po, &f.quantities(&[9]), &f.hash(5));
    let d = f.client().delivery(&po, &1);
    assert_eq!(d.status, DeliveryStatus::Final);
    assert_eq!(d.accepted, f.quantities(&[9]));
    assert_eq!(d.review_hash, Some(f.hash(5)));
    assert_eq!(f.po(po).paid, 450);
    f.assert_budget(500, 50, 450);
    assert_eq!(f.balance(&f.seller) - MINTED, 450);
    f.check_invariants();
}

#[test]
fn ruling_range_is_between_accepted_and_claimed() {
    let f = Fixture::new();
    let po = escalated(&f);
    let a = &f.arbiter;
    let h = f.hash(5);
    assert_err_unchanged!(
        f,
        f.client().try_resolve(a, &po, &f.quantities(&[7]), &h),
        Error::InvalidQuantities
    );
    assert_err_unchanged!(
        f,
        f.client().try_resolve(a, &po, &f.quantities(&[11]), &h),
        Error::InvalidQuantities
    );
    assert_err_unchanged!(
        f,
        f.client().try_resolve(a, &po, &f.quantities(&[8, 1]), &h),
        Error::InvalidQuantities
    );
    // Keeping it at 8 is a valid ruling that pays nothing.
    f.client().resolve(a, &po, &f.quantities(&[8]), &h);
    assert_eq!(f.last_delivery_status(po), DeliveryStatus::Final);
    f.assert_budget(500, 100, 400);
}

#[test]
fn ruling_for_the_full_claim_closes_a_complete_order() {
    let f = Fixture::new();
    let po = escalated(&f);
    f.client()
        .resolve(&f.arbiter, &po, &f.quantities(&[10]), &f.hash(5));
    assert_eq!(f.po(po).status, PoStatus::Closed);
    f.assert_budget(500, 0, 500);
}

#[test]
fn resolve_wrong_callers_and_states() {
    let f = Fixture::new();
    let po = contestable(&f);
    assert_err!(
        f.client()
            .try_resolve(&f.arbiter, &po, &f.quantities(&[9]), &f.hash(5)),
        Error::WrongDeliveryStatus
    );
    f.client().escalate(&f.seller, &po);
    for caller in [&f.admin, &f.finance, &f.requester, &f.receiver, &f.seller] {
        assert_err!(
            f.client()
                .try_resolve(caller, &po, &f.quantities(&[9]), &f.hash(5)),
            Error::NotAuthorized
        );
    }
    // An arbiter who became a member cannot rule.
    f.client().set_member(&f.admin, &f.arbiter, &role::RECEIVER);
    assert_err!(
        f.client()
            .try_resolve(&f.arbiter, &po, &f.quantities(&[9]), &f.hash(5)),
        Error::RoleConflict
    );
}

// --- Raise acceptance ------------------------------------------------------

#[test]
fn admin_pays_more_of_an_escalated_claim() {
    let f = Fixture::new();
    let po = escalated(&f);
    f.client()
        .raise_acceptance(&f.admin, &po, &f.quantities(&[9]));
    let d = f.client().delivery(&po, &1);
    assert_eq!(
        d.status,
        DeliveryStatus::Escalated,
        "not fully paid: stays open"
    );
    assert_eq!(d.accepted, f.quantities(&[9]));
    f.assert_budget(500, 50, 450);
    // Raising to the full claim makes it Final and closes the order.
    f.client()
        .raise_acceptance(&f.admin, &po, &f.quantities(&[10]));
    assert_eq!(f.client().delivery(&po, &1).status, DeliveryStatus::Final);
    assert_eq!(f.po(po).status, PoStatus::Closed);
    f.assert_budget(500, 0, 500);
    f.check_invariants();
}

#[test]
fn raise_acceptance_rules() {
    let f = Fixture::new();
    let po = escalated(&f);
    for caller in [&f.finance, &f.requester, &f.receiver, &f.seller, &f.arbiter] {
        assert_err!(
            f.client()
                .try_raise_acceptance(caller, &po, &f.quantities(&[9])),
            Error::NotAuthorized
        );
    }
    // An Admin who requested the order cannot pay it.
    f.client()
        .set_member(&f.admin, &f.requester, &(role::REQUESTER | role::ADMIN));
    assert_err!(
        f.client()
            .try_raise_acceptance(&f.requester, &po, &f.quantities(&[9])),
        Error::RoleConflict
    );
    // No decrease, no no-op, no overclaim.
    assert_err!(
        f.client()
            .try_raise_acceptance(&f.admin, &po, &f.quantities(&[7])),
        Error::InvalidQuantities
    );
    assert_err!(
        f.client()
            .try_raise_acceptance(&f.admin, &po, &f.quantities(&[8])),
        Error::InvalidQuantities
    );
    assert_err!(
        f.client()
            .try_raise_acceptance(&f.admin, &po, &f.quantities(&[11])),
        Error::InvalidQuantities
    );
    assert_err!(
        f.client()
            .try_raise_acceptance(&f.admin, &po, &f.quantities(&[9, 0])),
        Error::InvalidQuantities
    );
    f.assert_budget(500, 100, 400);
    // Only on Escalated deliveries.
    let other = contestable(&f);
    assert_err!(
        f.client()
            .try_raise_acceptance(&f.admin, &other, &f.quantities(&[9])),
        Error::WrongDeliveryStatus
    );
}

// --- Drop dispute ----------------------------------------------------------

#[test]
fn seller_drops_the_dispute_at_current_amounts() {
    let f = Fixture::new();
    let po = escalated(&f);
    for caller in [&f.admin, &f.finance, &f.receiver, &f.arbiter] {
        assert_err!(
            f.client().try_drop_dispute(caller, &po),
            Error::NotAuthorized
        );
    }
    f.client().drop_dispute(&f.seller, &po);
    assert_eq!(f.last_delivery_status(po), DeliveryStatus::Final);
    f.assert_budget(500, 100, 400);
    assert_err!(
        f.client().try_drop_dispute(&f.seller, &po),
        Error::WrongDeliveryStatus
    );
    // After dropping, the arbiter has nothing to rule on.
    assert_err!(
        f.client()
            .try_resolve(&f.arbiter, &po, &f.quantities(&[10]), &f.hash(5)),
        Error::WrongDeliveryStatus
    );
}

#[test]
fn seller_can_also_drop_a_contestable_delivery() {
    let f = Fixture::new();
    let po = contestable(&f);
    f.client().drop_dispute(&f.seller, &po);
    assert_eq!(f.last_delivery_status(po), DeliveryStatus::Final);
    let po2 = f.canonical_active();
    f.deliver(po2, &[1]);
    assert_err!(
        f.client().try_drop_dispute(&f.seller, &po2),
        Error::WrongDeliveryStatus
    );
}

// --- Arbiter replacement ---------------------------------------------------

#[test]
fn arbiter_is_replaced_only_when_both_name_the_same_address() {
    let f = Fixture::new();
    let po = escalated(&f);
    let new = Address::generate(&f.env);
    let other = Address::generate(&f.env);
    assert_err!(
        f.client().try_accept_arbiter(&f.seller, &po, &new),
        Error::ArbiterMismatch
    );
    for caller in [&f.finance, &f.requester, &f.receiver, &f.seller] {
        assert_err!(
            f.client().try_propose_arbiter(caller, &po, &new),
            Error::NotAuthorized
        );
    }
    f.client().propose_arbiter(&f.admin, &po, &new);
    assert_eq!(f.po(po).pending_arbiter, Some(new.clone()));
    assert_eq!(f.po(po).arbiter, f.arbiter, "not yet in effect");
    // The old arbiter can still rule until the seller accepts.
    assert_err!(
        f.client()
            .try_resolve(&new, &po, &f.quantities(&[9]), &f.hash(5)),
        Error::NotAuthorized
    );

    // Swapped proposal: the seller names what they read, not what Admin changed.
    f.client().propose_arbiter(&f.admin, &po, &other);
    assert_err!(
        f.client().try_accept_arbiter(&f.seller, &po, &new),
        Error::ArbiterMismatch
    );
    for caller in [&f.admin, &f.finance, &f.arbiter] {
        assert_err!(
            f.client().try_accept_arbiter(caller, &po, &other),
            Error::NotAuthorized
        );
    }
    f.client().accept_arbiter(&f.seller, &po, &other);
    let p = f.po(po);
    assert_eq!(p.arbiter, other);
    assert_eq!(p.pending_arbiter, None);
    assert_err!(
        f.client()
            .try_resolve(&f.arbiter, &po, &f.quantities(&[9]), &f.hash(5)),
        Error::NotAuthorized
    );
    f.client()
        .resolve(&other, &po, &f.quantities(&[9]), &f.hash(5));
    f.assert_budget(500, 50, 450);
}

#[test]
fn proposed_arbiter_must_be_an_outsider() {
    let f = Fixture::new();
    let po = escalated(&f);
    assert_err!(
        f.client().try_propose_arbiter(&f.admin, &po, &f.seller),
        Error::RoleConflict
    );
    assert_err!(
        f.client().try_propose_arbiter(&f.admin, &po, &f.finance),
        Error::RoleConflict
    );
    assert_err!(
        f.client().try_propose_arbiter(&f.admin, &po, &f.contract),
        Error::InvalidAddress
    );
    let new = Address::generate(&f.env);
    f.client().propose_arbiter(&f.admin, &po, &new);
    // Becomes a member before acceptance: refused at acceptance.
    f.client().set_member(&f.admin, &new, &role::FINANCE);
    assert_err!(
        f.client().try_accept_arbiter(&f.seller, &po, &new),
        Error::RoleConflict
    );
}

#[test]
fn arbiter_replacement_on_closed_order_fails() {
    let f = Fixture::new();
    let po = f.canonical_active();
    f.client().seller_close(&f.seller, &po);
    let new = Address::generate(&f.env);
    assert_err!(
        f.client().try_propose_arbiter(&f.admin, &po, &new),
        Error::WrongPoStatus
    );
}

#[test]
fn disputes_settle_while_frozen() {
    let f = Fixture::new();
    let po = escalated(&f);
    let po2 = escalated(&f);
    f.client().set_frozen(&f.admin, &true);
    f.client()
        .raise_acceptance(&f.admin, &po, &f.quantities(&[9]));
    f.client()
        .resolve(&f.arbiter, &po, &f.quantities(&[10]), &f.hash(5));
    let new = Address::generate(&f.env);
    f.client().propose_arbiter(&f.admin, &po2, &new);
    f.client().accept_arbiter(&f.seller, &po2, &new);
    f.client().drop_dispute(&f.seller, &po2);
    f.assert_budget(0, 100, 900);
}
