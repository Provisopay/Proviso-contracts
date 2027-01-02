//! Constructor, approval tiers, windows and freeze. Tasks: C-05, C-08.
//!
//! Config changes affect new orders only: every order copies the values it
//! was submitted under.

use soroban_sdk::{Address, Env, Vec};

use crate::errors::Error;
use crate::events::{ConfigSet, FrozenSet, OrgInitialized, EVENT_VERSION};
use crate::roles;
use crate::storage;
use crate::types::{
    role, Config, Tier, Treasury, MAX_APPROVALS, MAX_TIERS, MAX_WINDOW_SECS, MIN_WINDOW_SECS,
};

/// 1 to 3 tiers, strictly ascending by `max_amount`, each above zero and
/// needing 1 to 5 approvals.
pub fn validate_tiers(tiers: &Vec<Tier>) -> Result<(), Error> {
    if tiers.is_empty() || tiers.len() > MAX_TIERS {
        return Err(Error::InvalidTiers);
    }
    let mut last: i128 = 0;
    for tier in tiers.iter() {
        if tier.max_amount <= last {
            return Err(Error::InvalidTiers);
        }
        if tier.approvals == 0 || tier.approvals > MAX_APPROVALS {
            return Err(Error::InvalidTiers);
        }
        last = tier.max_amount;
    }
    Ok(())
}

/// Inspection and contest windows: 1 to 30 days.
pub fn validate_windows(inspection_secs: u64, contest_secs: u64) -> Result<(), Error> {
    for secs in [inspection_secs, contest_secs] {
        if !(MIN_WINDOW_SECS..=MAX_WINDOW_SECS).contains(&secs) {
            return Err(Error::InvalidWindow);
        }
    }
    Ok(())
}

/// Runs once at deployment. The deployer's admin is the first member.
pub fn init(
    env: &Env,
    admin: &Address,
    token: &Address,
    tiers: &Vec<Tier>,
    inspection_secs: u64,
    contest_secs: u64,
) -> Result<(), Error> {
    validate_tiers(tiers)?;
    validate_windows(inspection_secs, contest_secs)?;
    let contract = env.current_contract_address();
    if *admin == contract || *token == contract {
        return Err(Error::InvalidAddress);
    }
    storage::set_config(
        env,
        &Config {
            token: token.clone(),
            tiers: tiers.clone(),
            inspection_secs,
            contest_secs,
            frozen: false,
        },
    );
    storage::set_treasury(env, &Treasury::default());
    storage::set_member_roles(env, admin, role::ADMIN);
    storage::set_admin_count(env, 1);
    storage::extend_instance(env);
    OrgInitialized {
        token: token.clone(),
        version: EVENT_VERSION,
    }
    .publish(env);
    Ok(())
}

pub fn set_config(
    env: &Env,
    caller: &Address,
    tiers: &Vec<Tier>,
    inspection_secs: u64,
    contest_secs: u64,
) -> Result<(), Error> {
    caller.require_auth();
    roles::require_role(env, caller, role::ADMIN)?;
    validate_tiers(tiers)?;
    validate_windows(inspection_secs, contest_secs)?;

    let mut config = storage::config(env)?;
    config.tiers = tiers.clone();
    config.inspection_secs = inspection_secs;
    config.contest_secs = contest_secs;
    storage::set_config(env, &config);
    ConfigSet {
        inspection_secs,
        contest_secs,
        version: EVENT_VERSION,
    }
    .publish(env);
    Ok(())
}

/// Blocks new activity only. Settlement always continues (section 5.8).
pub fn set_frozen(env: &Env, caller: &Address, frozen: bool) -> Result<(), Error> {
    caller.require_auth();
    roles::require_role(env, caller, role::ADMIN)?;

    let mut config = storage::config(env)?;
    config.frozen = frozen;
    storage::set_config(env, &config);
    FrozenSet {
        frozen,
        version: EVENT_VERSION,
    }
    .publish(env);
    Ok(())
}
