//! Add, change and remove members. Task: C-08.

use soroban_sdk::{Address, Env};

use crate::errors::Error;
use crate::events::{MemberSet, EVENT_VERSION};
use crate::roles;
use crate::storage;
use crate::types::role;

/// Admin sets a member's roles. Zero roles removes the member. The last
/// Admin can never lose the Admin role, including by their own call.
pub fn set_member(
    env: &Env,
    caller: &Address,
    member: &Address,
    new_roles: u32,
) -> Result<(), Error> {
    // Authorize.
    caller.require_auth();
    roles::require_role(env, caller, role::ADMIN)?;

    // Validate.
    roles::validate_roles(new_roles)?;
    if *member == env.current_contract_address() {
        return Err(Error::InvalidAddress);
    }
    let old_roles = storage::member_roles(env, member);
    let was_admin = old_roles & role::ADMIN != 0;
    let is_admin = new_roles & role::ADMIN != 0;
    let mut admins = storage::admin_count(env);
    if was_admin && !is_admin {
        if admins <= 1 {
            return Err(Error::LastAdmin);
        }
        admins = admins.checked_sub(1).ok_or(Error::Overflow)?;
    } else if !was_admin && is_admin {
        admins = admins.checked_add(1).ok_or(Error::Overflow)?;
    }

    // Write, then emit.
    storage::set_admin_count(env, admins);
    storage::set_member_roles(env, member, new_roles);
    MemberSet {
        member: member.clone(),
        roles: new_roles,
        version: EVENT_VERSION,
    }
    .publish(env);
    Ok(())
}
