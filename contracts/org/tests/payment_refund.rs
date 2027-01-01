//! Refunds. Task: C-14.

mod common;

use common::{Fixture, MINTED};
use proviso_org::errors::Error;
use proviso_org::types::PoStatus;

fn paid_400(f: &Fixture) -> u64 {
    let po = f.canonical_active();
    f.deliver(po, &[10]);
    f.review(po, &[8]);
    po
}

#[test]
fn seller_refunds_part_of_a_payment() {
    let f = Fixture::new();
    let po = paid_400(&f);
    f.client().refund(&f.seller, &po, &150);
    let p = f.po(po);
    assert_eq!((p.paid, p.refunded), (400, 150));
    f.assert_budget(650, 100, 250);
    assert_eq!(f.client().treasury().custody, 750);
    assert_eq!(f.balance(&f.seller) - MINTED, 250);
    f.check_invariants();
}

#[test]
fn refunds_add_up_to_the_payment_and_no_more() {
    let f = Fixture::new();
    let po = paid_400(&f);
    assert_err_unchanged!(
        f,
        f.client().try_refund(&f.seller, &po, &401),
        Error::RefundTooLarge
    );
    f.client().refund(&f.seller, &po, &300);
    assert_err_unchanged!(
        f,
        f.client().try_refund(&f.seller, &po, &101),
        Error::RefundTooLarge
    );
    f.client().refund(&f.seller, &po, &100);
    assert_err_unchanged!(
        f,
        f.client().try_refund(&f.seller, &po, &1),
        Error::RefundTooLarge
    );
    f.assert_budget(900, 100, 0);
}

#[test]
fn refund_rules() {
    let f = Fixture::new();
    let po = paid_400(&f);
    for caller in [&f.admin, &f.finance, &f.requester, &f.receiver, &f.arbiter] {
        assert_err!(f.client().try_refund(caller, &po, &1), Error::NotAuthorized);
    }
    assert_err!(
        f.client().try_refund(&f.seller, &po, &0),
        Error::InvalidAmount
    );
    assert_err!(
        f.client().try_refund(&f.seller, &po, &-1),
        Error::InvalidAmount
    );
    assert_err!(f.client().try_refund(&f.seller, &99, &1), Error::PoNotFound);
    let unpaid = f.canonical_active();
    assert_err!(
        f.client().try_refund(&f.seller, &unpaid, &1),
        Error::RefundTooLarge
    );
}

#[test]
fn refund_after_close_never_reopens() {
    let f = Fixture::new();
    let po = paid_400(&f);
    f.client().seller_close(&f.seller, &po);
    f.assert_budget(600, 0, 400);
    f.client().refund(&f.seller, &po, &400);
    assert_eq!(f.po(po).status, PoStatus::Closed);
    f.assert_budget(1_000, 0, 0);
    assert_err!(
        f.client()
            .try_submit_delivery(&f.seller, &po, &f.quantities(&[1]), &f.hash(1)),
        Error::WrongPoStatus
    );
}

#[test]
fn refund_works_while_frozen_and_on_inactive_budgets() {
    let f = Fixture::new();
    let po = paid_400(&f);
    f.client().set_frozen(&f.admin, &true);
    f.client()
        .set_budget_active(&f.finance, &f.budget_id, &false);
    f.client().refund(&f.seller, &po, &40);
    f.assert_budget(540, 100, 360);
}

#[test]
fn refund_from_a_seller_without_tokens_fails_cleanly() {
    let f = Fixture::new();
    let po = paid_400(&f);
    f.token_client()
        .transfer(&f.seller, &f.finance, &f.balance(&f.seller));
    let before = f.snapshot();
    let result = f.client().try_refund(&f.seller, &po, &1);
    assert!(common::is_host_error(&result));
    assert_eq!(f.snapshot(), before);
}
