//! Confirms the scaffold cannot be deployed. Replace in C-05.

use proviso_org::{types::Tier, OrgContract};
use soroban_sdk::{testutils::Address as _, vec, Address, Env};

#[test]
#[should_panic(expected = "#255")]
fn scaffold_cannot_be_deployed() {
    let env = Env::default();
    let admin = Address::generate(&env);
    let token = Address::generate(&env);
    let tiers = vec![
        &env,
        Tier {
            max_amount: 1,
            approvals: 1,
        },
    ];
    env.register(OrgContract, (admin, token, tiers, 86_400u64, 86_400u64));
}
