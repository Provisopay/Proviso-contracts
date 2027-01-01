//! The real contract against network resource limits. Task: C-02.
//!
//! Measures every money-moving call of the largest order (10 lines, 5
//! approvals, the longest allowed values, every event field) and fails if
//! any call crosses a Stellar Mainnet per-transaction limit or has less
//! than `MIN_HEADROOM` percent left.
//!
//! The measurement runs the contract in the Soroban Wasm VM when
//! `target/wasm32v1-none/release/proviso_org.wasm` exists (`make limits`
//! builds it first). Without the file the native build runs instead: entry
//! sizes, events and ledger footprints are exact, but CPU and memory are
//! undercounted, so only those two checks are skipped and a note is printed.
//! CI must run this test after the Wasm build so the CPU check counts.

mod common;

use common::{Fixture, CONTEST_SECS, INSPECTION_SECS};
use proviso_org::types::{role, LineInput, PoInput, Tier, DAY_SECS};
use proviso_org::OrgContract;
use soroban_sdk::testutils::cost_estimate::{
    InvocationResourceLimits, InvocationResources, NetworkInvocationResourceLimits,
};
use soroban_sdk::testutils::{Address as _, Ledger as _};
use soroban_sdk::token::StellarAssetClient;
use soroban_sdk::xdr::ToXdr;
use soroban_sdk::{vec, Address, BytesN, Env, Vec};

const WASM_PATH: &str = "../../target/wasm32v1-none/release/proviso_org.wasm";
/// Required headroom on every limit, in percent.
const MIN_HEADROOM: f64 = 25.0;
const LINES: u32 = 10;
const APPROVALS: u32 = 5;
/// The longest values an order can carry: a quantity and price whose
/// product still fits the top tier.
const QUANTITY: u64 = u64::MAX / 2;
const UNIT_PRICE: i128 = 1_000_000_000_000;

struct Measured {
    call: &'static str,
    res: InvocationResources,
    fee: i64,
}

fn wasm() -> Option<std::vec::Vec<u8>> {
    std::fs::read(WASM_PATH).ok()
}

fn measure(env: &Env, call: &'static str) -> Measured {
    Measured {
        call,
        res: env.cost_estimate().resources(),
        fee: env.cost_estimate().fee().total,
    }
}

fn line_total() -> i128 {
    i128::from(QUANTITY) * UNIT_PRICE * i128::from(LINES)
}

/// Deploys the contract from Wasm if available, with five approvers and a
/// budget large enough for the biggest order.
fn deploy(env: &Env, wasm: Option<&[u8]>) -> (Address, Address, std::vec::Vec<Address>, Fixture) {
    env.mock_all_auths();
    env.ledger().set_timestamp(common::START);
    let issuer = Address::generate(env);
    let asset = env.register_stellar_asset_contract_v2(issuer.clone());
    let token = asset.address();
    let admin = Address::generate(env);
    let top = line_total();
    let tiers = vec![
        env,
        Tier {
            max_amount: top / 3,
            approvals: 1,
        },
        Tier {
            max_amount: top / 2,
            approvals: 3,
        },
        Tier {
            max_amount: top,
            approvals: APPROVALS,
        },
    ];
    let args = (
        admin.clone(),
        token.clone(),
        tiers,
        30 * DAY_SECS,
        30 * DAY_SECS,
    );
    let contract = match wasm {
        Some(bytes) => env.register(bytes, args),
        None => env.register(OrgContract, args),
    };
    let mut approvers = std::vec::Vec::new();
    for _ in 0..APPROVALS {
        approvers.push(Address::generate(env));
    }
    let fixture = Fixture {
        env: env.clone(),
        contract: contract.clone(),
        token: token.clone(),
        issuer,
        admin: admin.clone(),
        finance: Address::generate(env),
        requester: Address::generate(env),
        approver1: approvers[0].clone(),
        approver2: approvers[1].clone(),
        receiver: Address::generate(env),
        seller: Address::generate(env),
        arbiter: Address::generate(env),
        seller_payout: Address::generate(env),
        budget_id: 1,
    };
    let c = fixture.client();
    c.set_member(&admin, &fixture.finance, &role::FINANCE);
    c.set_member(&admin, &fixture.requester, &role::REQUESTER);
    for a in &approvers {
        c.set_member(&admin, a, &role::APPROVER);
    }
    c.set_member(&admin, &fixture.receiver, &role::RECEIVER);
    StellarAssetClient::new(env, &token).mint(&fixture.finance, &top);
    c.deposit(&fixture.finance, &top);
    let budget = c.create_budget(&fixture.finance, &BytesN::from_array(env, &[0xAA; 32]));
    c.allocate(&fixture.finance, &budget, &top);
    (contract, token, approvers, fixture)
}

fn largest_input(f: &Fixture) -> PoInput {
    let mut lines: Vec<LineInput> = Vec::new(&f.env);
    for _ in 0..LINES {
        lines.push_back(LineInput {
            quantity: QUANTITY,
            unit_price: UNIT_PRICE,
        });
    }
    PoInput {
        budget_id: 1,
        receiver: f.receiver.clone(),
        seller: f.seller.clone(),
        arbiter: f.arbiter.clone(),
        lines,
        approval_expires_at: f.now() + 364 * DAY_SECS,
        delivery_deadline: f.now() + 365 * DAY_SECS,
        metadata_hash: BytesN::from_array(&f.env, &[0xFF; 32]),
    }
}

fn run(wasm: Option<&[u8]>) -> (std::vec::Vec<Measured>, u32, u32, u32) {
    let env = Env::default();
    let (_contract, _token, approvers, f) = deploy(&env, wasm);
    let c = f.client();
    let input = largest_input(&f);
    let input_bytes = input.clone().to_xdr(&env).len();
    let mut out = std::vec::Vec::new();

    let po = c.submit_po(&f.requester, &input);
    out.push(measure(&env, "submit_po"));
    for (i, a) in approvers.iter().enumerate() {
        c.approve_po(a, &po);
        if i + 1 == approvers.len() {
            out.push(measure(&env, "approve_po (final, reserves)"));
        }
    }
    let po_bytes = f.po(po).to_xdr(&env).len();
    c.acknowledge_po(&f.seller, &po);
    out.push(measure(&env, "acknowledge_po"));

    // Delivery 1: everything claimed, nothing accepted, escalated and ruled.
    let all: Vec<u64> = Vec::from_slice(&env, &[QUANTITY; LINES as usize]);
    let none: Vec<u64> = Vec::from_slice(&env, &[0; LINES as usize]);
    let half: Vec<u64> = Vec::from_slice(&env, &[QUANTITY / 2; LINES as usize]);
    c.submit_delivery(&f.seller, &po, &all, &BytesN::from_array(&env, &[0xCD; 32]));
    out.push(measure(&env, "submit_delivery"));
    let delivery_bytes = c.delivery(&po, &1).to_xdr(&env).len();
    c.review_delivery(
        &f.receiver,
        &po,
        &none,
        &BytesN::from_array(&env, &[0xEF; 32]),
    );
    out.push(measure(&env, "review_delivery (rejects all)"));
    c.escalate(&f.seller, &po);
    out.push(measure(&env, "escalate"));
    c.raise_acceptance(&f.admin, &po, &half);
    out.push(measure(&env, "raise_acceptance (pays 10 lines)"));
    c.resolve(
        &f.arbiter,
        &po,
        &all,
        &BytesN::from_array(&env, &[0x12; 32]),
    );
    out.push(measure(&env, "resolve (pays 10 lines, closes)"));
    assert_eq!(f.po(po).status, proviso_org::types::PoStatus::Closed);

    // The budget is spent: the seller refunds everything, which frees it.
    c.refund(&f.seller, &po, &line_total());
    out.push(measure(&env, "refund"));

    // A second order: full review in one go pays and closes; a third is
    // closed by the seller with one line partly paid.
    let po2 = c.submit_po(&f.requester, &input);
    for a in &approvers {
        c.approve_po(a, &po2);
    }
    c.acknowledge_po(&f.seller, &po2);
    c.submit_delivery(
        &f.seller,
        &po2,
        &all,
        &BytesN::from_array(&env, &[0xCD; 32]),
    );
    c.review_delivery(
        &f.receiver,
        &po2,
        &all,
        &BytesN::from_array(&env, &[0xEF; 32]),
    );
    out.push(measure(&env, "review_delivery (pays 10 lines, closes)"));
    c.refund(&f.seller, &po2, &line_total());
    let po3 = c.submit_po(&f.requester, &input);
    for a in &approvers {
        c.approve_po(a, &po3);
    }
    c.acknowledge_po(&f.seller, &po3);
    c.submit_delivery(
        &f.seller,
        &po3,
        &all,
        &BytesN::from_array(&env, &[0xCD; 32]),
    );
    c.review_delivery(
        &f.receiver,
        &po3,
        &half,
        &BytesN::from_array(&env, &[0xEF; 32]),
    );
    c.seller_close(&f.seller, &po3);
    out.push(measure(&env, "seller_close (releases)"));
    let _ = (INSPECTION_SECS, CONTEST_SECS);
    (out, input_bytes, po_bytes, delivery_bytes)
}

fn headroom(used: i64, limit: i64) -> f64 {
    if limit == 0 {
        return 100.0;
    }
    (limit - used) as f64 * 100.0 / limit as f64
}

fn row(name: &str, used: i64, limit: i64) -> String {
    format!(
        "| {name} | {used} | {limit} | {:.2}% |",
        headroom(used, limit)
    )
}

#[test]
fn largest_order_fits_with_headroom() {
    let wasm = wasm();
    let limits = InvocationResourceLimits::mainnet();
    let native = wasm.is_none();
    let (calls, input_bytes, po_bytes, delivery_bytes) = run(wasm.as_deref());

    println!();
    println!(
        "## Largest order ({LINES} lines, {APPROVALS} approvals) against Mainnet limits ({})",
        if native {
            "native build: CPU and memory undercounted, not checked"
        } else {
            "Wasm VM"
        }
    );
    println!();
    if let Some(bytes) = &wasm {
        println!(
            "Wasm size {} bytes, limit {} bytes, headroom {:.2}%",
            bytes.len(),
            limits.max_contract_code_entry_size_bytes,
            headroom(
                bytes.len() as i64,
                limits.max_contract_code_entry_size_bytes as i64
            )
        );
        println!();
    }
    println!("| Entry | Bytes | Limit | Headroom |");
    println!("|---|---|---|---|");
    println!(
        "{}",
        row(
            "submit_po input",
            input_bytes as i64,
            limits.max_contract_data_entry_size_bytes as i64
        )
    );
    println!(
        "{}",
        row(
            "PurchaseOrder entry",
            po_bytes as i64,
            limits.max_contract_data_entry_size_bytes as i64
        )
    );
    println!(
        "{}",
        row(
            "Delivery entry",
            delivery_bytes as i64,
            limits.max_contract_data_entry_size_bytes as i64
        )
    );
    println!();
    let mut failures = std::vec::Vec::new();
    for m in &calls {
        let r = &m.res;
        println!("### `{}`", m.call);
        println!();
        println!("| Resource | Used | Limit | Headroom |");
        println!("|---|---|---|---|");
        let checks: std::vec::Vec<(&str, i64, i64, bool)> = std::vec![
            (
                "CPU instructions",
                r.instructions,
                limits.instructions,
                !native
            ),
            ("Memory bytes", r.mem_bytes, limits.mem_bytes, !native),
            (
                "Ledger entries read",
                i64::from(r.memory_read_entries + r.disk_read_entries),
                i64::from(limits.ledger_entries),
                true
            ),
            (
                "Disk read entries",
                i64::from(r.disk_read_entries),
                i64::from(limits.disk_read_entries),
                true
            ),
            (
                "Write entries",
                i64::from(r.write_entries),
                i64::from(limits.write_entries),
                true
            ),
            (
                "Disk read bytes",
                i64::from(r.disk_read_bytes),
                i64::from(limits.disk_read_bytes),
                true
            ),
            (
                "Write bytes",
                i64::from(r.write_bytes),
                i64::from(limits.write_bytes),
                true
            ),
            (
                "Contract events bytes",
                i64::from(r.contract_events_size_bytes),
                i64::from(limits.contract_events_size_bytes),
                true
            ),
        ];
        for (name, used, limit, checked) in checks {
            println!("{}", row(name, used, limit));
            if checked && headroom(used, limit) < MIN_HEADROOM {
                failures.push(format!("{}: {name} {used} of {limit}", m.call));
            }
        }
        println!("| Estimated fee (stroops) | {} | - | - |", m.fee);
        println!();
    }
    for (name, bytes) in [
        ("submit_po input", input_bytes),
        ("PurchaseOrder entry", po_bytes),
        ("Delivery entry", delivery_bytes),
    ] {
        if headroom(
            bytes as i64,
            limits.max_contract_data_entry_size_bytes as i64,
        ) < MIN_HEADROOM
        {
            failures.push(format!("{name}: {bytes} bytes"));
        }
    }
    if let Some(bytes) = &wasm {
        if headroom(
            bytes.len() as i64,
            limits.max_contract_code_entry_size_bytes as i64,
        ) < MIN_HEADROOM
        {
            failures.push(format!("wasm: {} bytes", bytes.len()));
        }
    }
    assert!(
        failures.is_empty(),
        "below {MIN_HEADROOM}% headroom: {failures:?}"
    );
}

/// The order limits themselves still hold in the real contract.
#[test]
fn eleven_lines_and_six_approvals_are_refused() {
    let f = Fixture::new();
    let eleven = [(1u64, 1i128); 11];
    assert_err!(
        f.client().try_submit_po(&f.requester, &f.po_input(&eleven)),
        proviso_org::errors::Error::InvalidLines
    );
    let tiers = vec![
        &f.env,
        Tier {
            max_amount: 10,
            approvals: 6,
        },
    ];
    assert_err!(
        f.client()
            .try_set_config(&f.admin, &tiers, &DAY_SECS, &DAY_SECS),
        proviso_org::errors::Error::InvalidTiers
    );
    let four = vec![
        &f.env,
        Tier {
            max_amount: 1,
            approvals: 1,
        },
        Tier {
            max_amount: 2,
            approvals: 1,
        },
        Tier {
            max_amount: 3,
            approvals: 1,
        },
        Tier {
            max_amount: 4,
            approvals: 1,
        },
    ];
    assert_err!(
        f.client()
            .try_set_config(&f.admin, &four, &DAY_SECS, &DAY_SECS),
        proviso_org::errors::Error::InvalidTiers
    );
}
