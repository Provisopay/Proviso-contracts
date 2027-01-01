//! The buyer can always close. Task: C-17.
//!
//! From every order and delivery state that is not Escalated, the documented
//! steps reach Closed after the deadline: review any open delivery, wait out
//! the contest window, then close. Silence and fake deliveries cannot stop
//! it. The silent-arbiter case is a known limit and is not a state here.

mod common;

use common::{Fixture, CONTEST_SECS, DEADLINE_SECS, INSPECTION_SECS};
use proviso_org::errors::Error;
use proviso_org::types::{role, DeliveryStatus, PoStatus, DAY_SECS};

#[derive(Debug, Clone, Copy)]
enum Start {
    Pending,
    Approved,
    ActiveNoDelivery,
    Submitted,
    ContestableOpen,
    ContestableExpired,
    FinalPartial,
    /// A second delivery left Submitted after a first Final one.
    SecondSubmitted,
}

#[derive(Debug, Clone, Copy)]
struct Twist {
    receiver_lost_role: bool,
    extended_times: u32,
    frozen: bool,
}

const STARTS: [Start; 8] = [
    Start::Pending,
    Start::Approved,
    Start::ActiveNoDelivery,
    Start::Submitted,
    Start::ContestableOpen,
    Start::ContestableExpired,
    Start::FinalPartial,
    Start::SecondSubmitted,
];

fn setup(f: &Fixture, start: Start) -> u64 {
    match start {
        Start::Pending => f.submit(&[(10, 50)]),
        Start::Approved => f.approved(&[(10, 50)]),
        Start::ActiveNoDelivery => f.canonical_active(),
        Start::Submitted => {
            let po = f.canonical_active();
            f.deliver(po, &[10]);
            po
        }
        Start::ContestableOpen => {
            let po = f.canonical_active();
            f.deliver(po, &[10]);
            f.review(po, &[6]);
            po
        }
        Start::ContestableExpired => {
            let po = f.canonical_active();
            f.deliver(po, &[10]);
            f.review(po, &[6]);
            f.advance(CONTEST_SECS);
            po
        }
        Start::FinalPartial => {
            let po = f.canonical_active();
            f.deliver(po, &[4]);
            f.review(po, &[4]);
            po
        }
        Start::SecondSubmitted => {
            let po = f.canonical_active();
            f.deliver(po, &[4]);
            f.review(po, &[4]);
            f.deliver(po, &[6]);
            po
        }
    }
}

/// The buyer's documented way out, with no help from the seller.
fn close_from(f: &Fixture, po: u64, twist: Twist) {
    let c = f.client();
    let status = f.po(po).status;
    if status == PoStatus::Pending {
        c.cancel_po(&f.finance, &po);
        assert_eq!(f.po(po).status, PoStatus::Cancelled);
        f.assert_budget(1_000, 0, 0);
        return;
    }
    // Wait for the deadline, however often it was extended.
    let deadline = f.po(po).delivery_deadline;
    if f.now() < deadline {
        f.set_time(deadline);
    }
    if status == PoStatus::Approved {
        c.cancel_po(&f.finance, &po);
        assert_eq!(f.po(po).status, PoStatus::Cancelled);
        f.assert_budget(1_000, 0, 0);
        return;
    }
    // The seller tries to block closing with a fake delivery: refused.
    assert_err!(
        c.try_submit_delivery(&f.seller, &po, &f.quantities(&[1]), &f.hash(8)),
        Error::DeadlinePassed
    );
    // Review anything still open.
    let p = f.po(po);
    if p.delivery_count > 0 {
        let d = c.delivery(&po, &p.delivery_count);
        if d.status == DeliveryStatus::Submitted {
            let mut reviewer = p.receiver.clone();
            if twist.receiver_lost_role {
                assert_err!(
                    c.try_review_delivery(&reviewer, &po, &d.claimed, &f.hash(3)),
                    Error::NotAuthorized
                );
                reviewer = f.member(role::RECEIVER);
                c.reassign_receiver(&f.admin, &po, &reviewer);
            }
            // Accept nothing: the seller gets no payment by the buyer's silence
            // and none by the buyer's review either.
            let zeros = f.quantities(&vec![0; d.claimed.len() as usize]);
            c.review_delivery(&reviewer, &po, &zeros, &f.hash(3));
        }
        let d = c.delivery(&po, &p.delivery_count);
        if d.status == DeliveryStatus::Contestable {
            let ends = d.contest_ends_at.unwrap();
            if f.now() < ends {
                assert_err!(c.try_close_po(&f.finance, &po), Error::DeliveryUnresolved);
                f.set_time(ends);
            }
        }
    }
    c.close_po(&f.finance, &po);
    let p = f.po(po);
    assert_eq!(p.status, PoStatus::Closed);
    let b = f.budget();
    assert_eq!(b.reserved, 0, "nothing stays reserved");
    assert_eq!(b.available, 1_000 - p.paid);
    f.check_invariants();
}

fn run(start: Start, twist: Twist) {
    let f = Fixture::new();
    let po = setup(&f, start);
    if twist.receiver_lost_role {
        f.client().set_member(&f.admin, &f.receiver, &0);
    }
    for i in 0..twist.extended_times {
        if matches!(f.po(po).status, PoStatus::Approved | PoStatus::Active) {
            let later = f.po(po).delivery_deadline + (i as u64 + 1) * DAY_SECS;
            f.client().extend_deadline(&f.finance, &po, &later);
        }
    }
    if twist.frozen {
        f.client().set_frozen(&f.admin, &true);
    }
    let result =
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| close_from(&f, po, twist)));
    if let Err(e) = result {
        eprintln!("liveness failed from {start:?} with {twist:?}");
        std::panic::resume_unwind(e);
    }
}

#[test]
fn every_non_escalated_state_reaches_closed() {
    for start in STARTS {
        run(
            start,
            Twist {
                receiver_lost_role: false,
                extended_times: 0,
                frozen: false,
            },
        );
    }
}

#[test]
fn receiver_lost_the_role() {
    for start in STARTS {
        run(
            start,
            Twist {
                receiver_lost_role: true,
                extended_times: 0,
                frozen: false,
            },
        );
    }
}

#[test]
fn deadline_extended_several_times() {
    for start in STARTS {
        run(
            start,
            Twist {
                receiver_lost_role: false,
                extended_times: 3,
                frozen: false,
            },
        );
    }
}

#[test]
fn organization_frozen() {
    for start in STARTS {
        run(
            start,
            Twist {
                receiver_lost_role: true,
                extended_times: 2,
                frozen: true,
            },
        );
    }
}

/// An escalated delivery is the one state the buyer cannot leave alone: it
/// needs the arbiter, the seller or an Admin payment. Documented limit.
#[test]
fn escalated_needs_a_ruling_or_a_payment() {
    let f = Fixture::new();
    let po = f.canonical_active();
    f.deliver(po, &[10]);
    f.advance(INSPECTION_SECS);
    f.client().escalate(&f.seller, &po);
    f.advance(DEADLINE_SECS);
    assert_err!(
        f.client().try_close_po(&f.finance, &po),
        Error::DeliveryUnresolved
    );
    // Admin pays the whole claim: Final, and the order closes by itself.
    f.client()
        .raise_acceptance(&f.admin, &po, &f.quantities(&[10]));
    assert_eq!(f.po(po).status, PoStatus::Closed);
}
