# Order limits prototype: 10 lines, 5 approvals (C-02)

Throwaway contract that answers one question before the interface is frozen: does the largest order the design allows, **10 lines with 5 approvals**, fit Stellar's per-transaction limits, and with how much room?

**Answer: yes, with more than 95% headroom on every limit. Keep 10 lines and 5 approvals.** Details and caveats below.

This is its own Cargo workspace (`[workspace]` in `Cargo.toml`), so the main `Cargo.lock` does not change. It has no business rules, no roles and no windows. Never deploy it.

## What it measures

The contract stores a `PurchaseOrder` and a `Delivery` with the exact field shapes from `contracts/org/src/types.rs` (copied, not imported, so this workspace stays independent). Four calls touch the entries the same way the real contract will:

| Call | Reads | Writes | Event | Token transfer |
|---|---|---|---|---|
| `submit` | instance, budget | order (new), instance | `PoSubmitted` | no |
| `approve` (5th of 5) | instance, order, budget | order, budget | `PoApproved`, `BudgetChanged` | no |
| `deliver` | instance, order | delivery (new), order | `DeliverySubmitted` | no |
| `review` (accept all) | instance, order, delivery, budget, token | treasury, budget, order, delivery, two token balances | `ItemsPaid`, `BudgetChanged`, token `transfer` | yes |

Each call is run at 1, 5 and 10 lines, always with 5 approvals, so the `approvals` address list is full (5 approvers plus requester, receiver, seller, payout and arbiter: 10 addresses in the entry). Every persistent write also extends the entry's TTL to 30 days, as the real contract will.

The test asserts the accounting after `review`: the seller received the total, `reserved` is 0, `spent` equals the total, and `allocated = available + reserved + spent`. A second test proves that 11 lines are refused, so 10 is the largest case and it is measured, not estimated.

## How to repeat

From `prototypes/limits`, with the `wasm32v1-none` target installed:

```sh
STELLAR_CLI_VERSION=30.0.0 cargo build --release --target wasm32v1-none
cargo test -- --nocapture --test-threads=1
```

The first command builds the contract to Wasm (43,195 bytes). `soroban-sdk` 30 refuses to build a contract for Wasm unless `STELLAR_CLI_VERSION` says a Stellar CLI 30+ is driving the build; `stellar contract build` sets it. Setting it by hand only skips that check. The CLI also strips and adds metadata to the Wasm, which does not change the resource figures below.

The second command runs the contract **inside the Soroban host's Wasm VM** (the test loads `target/wasm32v1-none/release/proviso_limits_prototype.wasm`) and prints the tables below. If the Wasm file is missing the test falls back to the native build and says so in the heading; native numbers undercount CPU and memory because VM instantiation and Wasm execution are skipped.

Windows note: `cargo test` on the `x86_64-pc-windows-gnu` toolchain fails to link the debug `cdylib` (`export ordinal too large`). Run the test with `crate-type = ["rlib"]` in `Cargo.toml` temporarily, or use Linux, macOS or WSL. The figures below were produced on Windows this way.

## Where the numbers come from, and what they are not

The numbers are the Soroban host's own resource metering (`env.cost_estimate().resources()` in `soroban-sdk` 30.1.0, `soroban-env-host` 30.0.1), the same cost model the network uses to enforce limits and charge fees. The host also enforces the Mainnet limits during the calls: a breach panics, so the test cannot pass while over a limit.

They were **not** produced on a local network or testnet. The Stellar CLI and Docker are not installed on the machine that ran this, so no RPC simulation was possible. What an in-process run does not include:

- The transaction envelope: signatures, the auth entries, and the size of the invocation arguments as XDR. The `submit()` input at 10 lines is 1,180 bytes (measured, see below), against a 132,096-byte transaction size limit, so this cannot change the conclusion.
- Classic-ledger reads for the fee-paying account.
- Entries the real contract will read that this prototype does not: `Member` entries for role and separation checks (about 1 to 4 more in-memory reads per call) and the `Config` tiers. Each is one small entry.
- Rent: the host reports rent in ledger-bytes and the SDK's fee estimate prices it at a deliberately high rate. Treat the fee column as an upper bound, not a quote.

Limits compared against: `InvocationResourceLimits::mainnet()` in `soroban-sdk` 30.1.0, a snapshot of Mainnet settings dated 2026-07-10. Checked against the Stellar developer docs page "Resource limits & fees" (https://developers.stellar.org/docs/networks/resource-limits-fees), whose Mainnet values were read on 2026-12-03 under Protocol 30; every limit below matches that page. The page states Testnet uses the same per-transaction limits. Live values: `stellar network settings --network mainnet`.

## Results: 10 lines, 5 approvals (the largest case)

Mainnet limits per transaction. Headroom is the unused share of the limit.

| Resource | Limit | `submit` | `approve` (final) | `deliver` | `review` (pays) | Worst headroom |
|---|---|---|---|---|---|---|
| CPU instructions | 400,000,000 | 1,012,037 | 883,603 | 1,085,715 | 1,787,955 | 99.55% |
| Memory bytes | 41,943,040 | 1,293,334 | 1,308,422 | 1,315,069 | 1,369,564 | 96.73% |
| Ledger entries read (footprint) | 400 | 6 | 6 | 6 | 11 | 97.25% |
| Entries read from disk | 200 | 0 | 0 | 0 | 1 | 99.50% |
| Entries written | 200 | 3 | 3 | 3 | 7 | 96.50% |
| Bytes read from disk | 200,000 | 0 | 0 | 0 | 92 | 99.95% |
| Bytes written | 132,096 | 2,544 | 2,644 | 2,928 | 4,232 | 96.80% |
| Contract events bytes | 16,384 | 244 | 532 | 240 | 784 | 95.21% |
| Persistent rent (ledger-bytes) | - | 1,043,020,800 | 20,736,000 | 333,849,600 | 134,784,000 | - |
| Fee estimate (stroops, upper bound) | - | 12,273,015 | 2,414,417 | 5,433,375 | 3,538,035 | - |

The tightest limit is contract events size in `review`, at 4.79% used. Nothing else reaches 4%.

### Entry and argument sizes

| Lines | `PurchaseOrder` entry, 5 approvals (bytes) | `Delivery` entry (bytes) | `submit()` input (bytes) | Entry limit | Largest entry used |
|---|---|---|---|---|---|
| 1 | 1,148 | 324 | 460 | 65,536 | 1.75% |
| 5 | 1,580 | 420 | 780 | 65,536 | 2.41% |
| 10 | 2,120 | 540 | 1,180 | 65,536 | 3.23% |

Each line adds 108 bytes to the order entry and 24 bytes to the delivery entry. The data key limit is 250 bytes; the longest key here, `Delivery(u64, u32)`, is far below it.

The Wasm file is 43,195 bytes against a 131,072-byte contract code limit (33%). That is a prototype with four functions; the real contract will be larger, which is C-20's concern, not this task's.

### How cost grows with lines

| Lines | `submit` CPU | `submit` write bytes | `review` CPU | `review` write bytes |
|---|---|---|---|---|
| 1 | 769,676 | 1,572 | 1,358,520 | 3,044 |
| 5 | 877,372 | 2,004 | 1,549,360 | 3,572 |
| 10 | 1,012,037 | 2,544 | 1,787,955 | 4,232 |

Growth is linear and small: about 27,000 CPU instructions and 108 write bytes per line for `submit`, about 48,000 instructions and 132 write bytes per line for `review`. At this rate the CPU limit would allow thousands of lines; the limit that binds first is the 64 KiB entry size, at roughly 590 lines. Neither is close to 10.

Entry counts and event sizes do not depend on the line count at all. The five approvals cost nothing per call beyond the address list in the entry: the 5th approval call reads and writes the same three entries as the 1st.

## Recommendation

**Keep the limits at 10 lines and 5 approvals.** The largest allowed order uses under 5% of every per-transaction limit, measured in the Wasm VM with a token transfer in the paying call. The real contract will add role checks, separation checks, window checks and a few more entry reads; even if it cost ten times this prototype it would stay under half of every limit.

Two things to carry into the real contract:

1. Keep money events small. Events are the tightest resource (4.79% in `review`). Emitting resulting balances is fine; emitting line lists or address lists in events would be the first thing to grow.
2. Read `Member` entries once per call, not once per check. Each read is one footprint entry; the footprint limit of 400 is far away, but the habit keeps calls cheap.

## Raw output

The full test output as produced on 2027-01-01 (Windows 11, Intel Core i5-5200U, `rustc` 1.98.1, `soroban-sdk` 30.1.0, Wasm mode) is in `results.md` next to this file.
