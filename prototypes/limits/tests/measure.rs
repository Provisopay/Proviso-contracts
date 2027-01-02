//! Measures submit, final approval, delivery and review (with a token
//! transfer) at 1, 5 and 10 lines with 5 approvals, and compares each call
//! with the Stellar Mainnet per-transaction limits. Task: C-02.
//!
//! Run from `prototypes/limits`:
//!
//! ```text
//! cargo build --release --target wasm32v1-none
//! cargo test --release -- --nocapture --test-threads=1
//! ```
//!
//! With the Wasm file built, the contract runs inside the Soroban host's
//! Wasm VM, so the numbers include VM instantiation and Wasm execution. If the
//! file is missing the test still runs the native build, prints which mode it
//! used, and reminds you that native numbers undercount CPU.
//!
//! Numbers come from the host's own resource metering, the same model the
//! network uses for fees and limits. They are not a network simulation: the
//! transaction envelope size, signatures and classic-ledger reads are not
//! included. See README.md for what that means.

use soroban_sdk::testutils::cost_estimate::{
    InvocationResourceLimits, InvocationResources, NetworkInvocationResourceLimits,
};
use soroban_sdk::testutils::{Address as _, Ledger as _};
use soroban_sdk::xdr::ToXdr;
use soroban_sdk::{token, Address, BytesN, Env, Vec};

use proviso_limits_prototype::{
    Delivery, LimitsPrototype, LimitsPrototypeClient, LineInput, PoInput, PoStatus, PurchaseOrder,
};

const WASM_PATH: &str = "target/wasm32v1-none/release/proviso_limits_prototype.wasm";
const APPROVALS: u32 = 5;
const DAY: u64 = 86_400;
const UNIT_PRICE: i128 = 1_000_000_000; // 100 tokens at 7 decimals
const QUANTITY: u64 = 1_000;

struct Measured {
    call: &'static str,
    res: InvocationResources,
    fee: i64,
}

struct Case {
    lines: u32,
    calls: std::vec::Vec<Measured>,
    po_entry_bytes: u32,
    delivery_entry_bytes: u32,
    submit_args_bytes: u32,
}

fn wasm() -> Option<std::vec::Vec<u8>> {
    std::fs::read(WASM_PATH).ok()
}

fn setup<'a>(
    env: &'a Env,
    wasm: Option<&[u8]>,
    lines: u32,
) -> (LimitsPrototypeClient<'a>, Address) {
    env.mock_all_auths();
    let admin = Address::generate(env);
    let sac = env.register_stellar_asset_contract_v2(admin.clone());
    let token_id = sac.address();
    let funding: i128 = i128::from(QUANTITY) * UNIT_PRICE * i128::from(lines) * 2;
    let args = (&token_id, &APPROVALS, &(7 * DAY), &(7 * DAY), &funding);
    let contract = match wasm {
        Some(bytes) => env.register(bytes, args),
        None => env.register(LimitsPrototype, args),
    };
    token::StellarAssetClient::new(env, &token_id).mint(&contract, &funding);
    (LimitsPrototypeClient::new(env, &contract), token_id)
}

fn input(env: &Env, lines: u32) -> PoInput {
    let mut v: Vec<LineInput> = Vec::new(env);
    for i in 0..lines {
        v.push_back(LineInput {
            quantity: QUANTITY - u64::from(i),
            unit_price: UNIT_PRICE + i128::from(i),
        });
    }
    PoInput {
        budget_id: 1,
        receiver: Address::generate(env),
        seller: Address::generate(env),
        arbiter: Address::generate(env),
        lines: v,
        approval_expires_at: 30 * DAY,
        delivery_deadline: 90 * DAY,
        metadata_hash: BytesN::from_array(env, &[0xAB; 32]),
    }
}

fn measure(env: &Env, call: &'static str) -> Measured {
    let res = env.cost_estimate().resources();
    let fee = env.cost_estimate().fee().total;
    Measured { call, res, fee }
}

fn run_case(wasm: Option<&[u8]>, lines: u32) -> Case {
    let env = Env::default();
    env.ledger().set_timestamp(DAY);
    let (client, token_id) = setup(&env, wasm, lines);
    let input = input(&env, lines);
    let submit_args_bytes = input.clone().to_xdr(&env).len();
    let requester = Address::generate(&env);
    let mut calls = std::vec::Vec::new();

    let po_id = client.submit(&requester, &input);
    calls.push(measure(&env, "submit"));

    let mut approvers = std::vec::Vec::new();
    for _ in 0..APPROVALS {
        approvers.push(Address::generate(&env));
    }
    for (i, approver) in approvers.iter().enumerate() {
        let status = client.approve(approver, &po_id);
        if i + 1 < APPROVALS as usize {
            assert_eq!(status, PoStatus::Pending);
        } else {
            assert_eq!(status, PoStatus::Approved);
            calls.push(measure(&env, "approve (final, reserves)"));
        }
    }
    let po: PurchaseOrder = client.get_po(&po_id);
    assert_eq!(po.approvals.len(), APPROVALS);
    let po_entry_bytes = po.clone().to_xdr(&env).len();

    let mut claimed: Vec<u64> = Vec::new(&env);
    for line in po.lines.iter() {
        claimed.push_back(line.quantity);
    }
    let number = client.deliver(
        &input.seller,
        &po_id,
        &claimed,
        &BytesN::from_array(&env, &[0xCD; 32]),
    );
    calls.push(measure(&env, "deliver"));
    let delivery: Delivery = client.get_delivery(&po_id, &number);
    let delivery_entry_bytes = delivery.clone().to_xdr(&env).len();

    let seller_before = token::TokenClient::new(&env, &token_id).balance(&input.seller);
    let paid = client.review(
        &input.receiver,
        &po_id,
        &number,
        &claimed,
        &BytesN::from_array(&env, &[0xEF; 32]),
    );
    calls.push(measure(&env, "review (pays, transfers)"));
    let seller_after = token::TokenClient::new(&env, &token_id).balance(&input.seller);

    // The accounting must still hold or the measurement is of the wrong thing.
    assert_eq!(paid, po.total);
    assert_eq!(seller_after - seller_before, po.total);
    let budget = client.get_budget(&1);
    assert_eq!(budget.reserved, 0);
    assert_eq!(budget.spent, po.total);
    assert_eq!(
        budget.allocated,
        budget.available + budget.reserved + budget.spent
    );

    Case {
        lines,
        calls,
        po_entry_bytes,
        delivery_entry_bytes,
        submit_args_bytes,
    }
}

fn pct(used: i64, limit: i64) -> String {
    if limit == 0 {
        return "n/a".into();
    }
    format!("{:.2}%", used as f64 * 100.0 / limit as f64)
}

fn row(name: &str, used: i64, limit: i64) -> String {
    let headroom = if limit == 0 {
        "n/a".into()
    } else {
        format!("{:.2}%", (limit - used) as f64 * 100.0 / limit as f64)
    };
    format!(
        "| {} | {} | {} | {} | {} |",
        name,
        used,
        limit,
        pct(used, limit),
        headroom
    )
}

/// Everything must stay under the mainnet limits; the host enforces them
/// during the calls as well (a breach panics inside the client call).
#[test]
fn ten_lines_five_approvals_fit() {
    let wasm = wasm();
    let limits: InvocationResourceLimits = InvocationResourceLimits::mainnet();
    let mode = if wasm.is_some() {
        "Wasm (target/wasm32v1-none/release)"
    } else {
        "native (no Wasm file found; CPU and memory are undercounted)"
    };

    let cases: std::vec::Vec<Case> = [1u32, 5, 10]
        .iter()
        .map(|&n| run_case(wasm.as_deref(), n))
        .collect();

    println!();
    println!("## Resource use per call ({mode})");
    println!();
    println!("Limits: `InvocationResourceLimits::mainnet()` in soroban-sdk 30.1.0, a snapshot of Stellar Mainnet settings dated 2026-07-10 (see `soroban-sdk/src/testutils/cost_estimate.rs`). Live values: `stellar network settings --network mainnet` or https://lab.stellar.org/network-limits.");
    println!();
    for case in &cases {
        for m in &case.calls {
            let r = &m.res;
            println!(
                "### {} lines, {} approvals: `{}`",
                case.lines, APPROVALS, m.call
            );
            println!();
            println!("| Resource | Used | Limit | Used % | Headroom % |");
            println!("|---|---|---|---|---|");
            println!(
                "{}",
                row("CPU instructions", r.instructions, limits.instructions)
            );
            println!("{}", row("Memory bytes", r.mem_bytes, limits.mem_bytes));
            println!(
                "{}",
                row(
                    "Ledger entries read (memory + disk)",
                    i64::from(r.memory_read_entries) + i64::from(r.disk_read_entries),
                    limits.ledger_entries as i64
                )
            );
            println!(
                "{}",
                row(
                    "Disk read entries",
                    i64::from(r.disk_read_entries),
                    limits.disk_read_entries as i64
                )
            );
            println!(
                "{}",
                row(
                    "Write entries",
                    i64::from(r.write_entries),
                    limits.write_entries as i64
                )
            );
            println!(
                "{}",
                row(
                    "Disk read bytes",
                    i64::from(r.disk_read_bytes),
                    limits.disk_read_bytes as i64
                )
            );
            println!(
                "{}",
                row(
                    "Write bytes",
                    i64::from(r.write_bytes),
                    limits.write_bytes as i64
                )
            );
            println!(
                "{}",
                row(
                    "Contract events bytes",
                    i64::from(r.contract_events_size_bytes),
                    limits.contract_events_size_bytes as i64
                )
            );
            println!(
                "| Persistent rent (ledger-bytes) | {} | - | - | - |",
                r.persistent_rent_ledger_bytes
            );
            println!(
                "| Estimated fee (stroops, mainnet 2026-07-10 rates) | {} | - | - | - |",
                m.fee
            );
            println!();
        }
    }

    println!("## Entry and argument sizes (XDR bytes)");
    println!();
    println!("| Lines | PurchaseOrder entry (5 approvals) | Delivery entry | submit() input | Entry limit | Largest entry % |");
    println!("|---|---|---|---|---|---|");
    for case in &cases {
        let largest = case.po_entry_bytes.max(case.delivery_entry_bytes);
        println!(
            "| {} | {} | {} | {} | {} | {} |",
            case.lines,
            case.po_entry_bytes,
            case.delivery_entry_bytes,
            case.submit_args_bytes,
            limits.max_contract_data_entry_size_bytes,
            pct(
                i64::from(largest),
                limits.max_contract_data_entry_size_bytes as i64
            )
        );
    }
    println!();

    // Explicit checks, so the test fails on its own if a limit is crossed.
    for case in &cases {
        assert!(case.po_entry_bytes < limits.max_contract_data_entry_size_bytes);
        assert!(case.delivery_entry_bytes < limits.max_contract_data_entry_size_bytes);
        for m in &case.calls {
            let r = &m.res;
            assert!(r.instructions <= limits.instructions, "{}", m.call);
            assert!(r.mem_bytes <= limits.mem_bytes, "{}", m.call);
            assert!(
                r.memory_read_entries + r.disk_read_entries <= limits.ledger_entries,
                "{}",
                m.call
            );
            assert!(r.write_entries <= limits.write_entries, "{}", m.call);
            assert!(r.write_bytes <= limits.write_bytes, "{}", m.call);
            assert!(
                r.contract_events_size_bytes <= limits.contract_events_size_bytes,
                "{}",
                m.call
            );
        }
    }
}

/// Eleven lines must be refused, so the measured 10-line case is the largest
/// the contract allows.
#[test]
fn eleven_lines_are_refused() {
    let env = Env::default();
    let (client, _) = setup(&env, None, 11);
    let input = input(&env, 11);
    let result = client.try_submit(&Address::generate(&env), &input);
    assert!(result.is_err());
}
