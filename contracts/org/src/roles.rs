//! Role checks and separation rules. Design: ARCHITECTURE.md section 5.2.
//! Task: C-06.
//!
//! Every check here is rerun at every step that needs it, not only at
//! submission. Addresses do not prove people; organizations manage that.

use soroban_sdk::{Address, Env};

use crate::errors::Error;
use crate::storage;
use crate::types::{role, PurchaseOrder};

/// True when `member` holds every bit in `roles`.
pub fn has_role(env: &Env, member: &Address, roles: u32) -> bool {
    storage::member_roles(env, member) & roles == roles
}

/// True when the address holds any role at all.
pub fn is_member(env: &Env, address: &Address) -> bool {
    storage::member_roles(env, address) != 0
}

/// Fails unless `member` holds every bit in `roles`.
pub fn require_role(env: &Env, member: &Address, roles: u32) -> Result<(), Error> {
    if has_role(env, member, roles) {
        Ok(())
    } else {
        Err(Error::NotAuthorized)
    }
}

/// Fails when the address is a member. Sellers and arbiters must not be.
pub fn require_not_member(env: &Env, address: &Address) -> Result<(), Error> {
    if is_member(env, address) {
        Err(Error::RoleConflict)
    } else {
        Ok(())
    }
}

/// Fails when `roles` has a bit outside the defined roles.
pub fn validate_roles(roles: u32) -> Result<(), Error> {
    if roles & !role::ALL != 0 {
        Err(Error::InvalidRoles)
    } else {
        Ok(())
    }
}

/// Seller and arbiter: different from each other, not members, and never
/// the contract itself (the seller is the first payout address).
pub fn check_outside_parties(env: &Env, seller: &Address, arbiter: &Address) -> Result<(), Error> {
    let contract = env.current_contract_address();
    if seller == arbiter {
        return Err(Error::RoleConflict);
    }
    if *seller == contract || *arbiter == contract {
        return Err(Error::InvalidAddress);
    }
    require_not_member(env, seller)?;
    require_not_member(env, arbiter)
}

/// The receiver of an order: holds the Receiver role and is not the
/// requester, an approver, the seller or the arbiter.
pub fn check_receiver(env: &Env, po: &PurchaseOrder, receiver: &Address) -> Result<(), Error> {
    require_role(env, receiver, role::RECEIVER)?;
    if *receiver == po.requester
        || *receiver == po.seller
        || *receiver == po.arbiter
        || po.approvals.contains(receiver)
    {
        return Err(Error::RoleConflict);
    }
    Ok(())
}

/// An approver of an order: holds the Approver role and is not the
/// requester or the receiver.
pub fn check_approver(env: &Env, po: &PurchaseOrder, approver: &Address) -> Result<(), Error> {
    require_role(env, approver, role::APPROVER)?;
    if *approver == po.requester || *approver == po.receiver {
        return Err(Error::RoleConflict);
    }
    Ok(())
}

/// Number of recorded approvals whose address still holds the Approver
/// role. Stale approvers are kept on the order but not counted.
pub fn live_approvals(env: &Env, po: &PurchaseOrder) -> u32 {
    let mut count: u32 = 0;
    for approver in po.approvals.iter() {
        if has_role(env, &approver, role::APPROVER) {
            count += 1;
        }
    }
    count
}

/// A replacement arbiter: different from the seller, not the contract and
/// not a member. The seller's own membership is not rechecked, so an Admin
/// cannot block a replacement the seller wants.
pub fn check_new_arbiter(env: &Env, seller: &Address, arbiter: &Address) -> Result<(), Error> {
    if seller == arbiter {
        return Err(Error::RoleConflict);
    }
    if *arbiter == env.current_contract_address() {
        return Err(Error::InvalidAddress);
    }
    require_not_member(env, arbiter)
}

/// The caller must be exactly this party and must have signed.
pub fn require_party(caller: &Address, party: &Address) -> Result<(), Error> {
    if caller == party {
        Ok(())
    } else {
        Err(Error::NotAuthorized)
    }
}
