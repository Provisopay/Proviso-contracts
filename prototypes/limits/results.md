# Raw test output (C-02)

Produced 2027-01-01 by `cargo test -- --nocapture --test-threads=1` after `STELLAR_CLI_VERSION=30.0.0 cargo build --release --target wasm32v1-none`, on Windows 11 with rustc 1.98.1 and soroban-sdk 30.1.0. See README.md.

## Resource use per call (Wasm (target/wasm32v1-none/release))

Limits: `InvocationResourceLimits::mainnet()` in soroban-sdk 30.1.0, a snapshot of Stellar Mainnet settings dated 2026-07-10 (see `soroban-sdk/src/testutils/cost_estimate.rs`). Live values: `stellar network settings --network mainnet` or https://lab.stellar.org/network-limits.

### 1 lines, 5 approvals: `submit`

| Resource | Used | Limit | Used % | Headroom % |
|---|---|---|---|---|
| CPU instructions | 769676 | 400000000 | 0.19% | 99.81% |
| Memory bytes | 1281490 | 41943040 | 3.06% | 96.94% |
| Ledger entries read (memory + disk) | 6 | 400 | 1.50% | 98.50% |
| Disk read entries | 0 | 200 | 0.00% | 100.00% |
| Write entries | 3 | 200 | 1.50% | 98.50% |
| Disk read bytes | 0 | 200000 | 0.00% | 100.00% |
| Write bytes | 1572 | 132096 | 1.19% | 98.81% |
| Contract events bytes | 244 | 16384 | 1.49% | 98.51% |
| Persistent rent (ledger-bytes) | 539136000 | - | - | - |
| Estimated fee (stroops, mainnet 2026-07-10 rates) | 7412015 | - | - | - |

### 1 lines, 5 approvals: `approve (final, reserves)`

| Resource | Used | Limit | Used % | Headroom % |
|---|---|---|---|---|
| CPU instructions | 832978 | 400000000 | 0.21% | 99.79% |
| Memory bytes | 1292600 | 41943040 | 3.08% | 96.92% |
| Ledger entries read (memory + disk) | 6 | 400 | 1.50% | 98.50% |
| Disk read entries | 0 | 200 | 0.00% | 100.00% |
| Write entries | 3 | 200 | 1.50% | 98.50% |
| Disk read bytes | 0 | 200000 | 0.00% | 100.00% |
| Write bytes | 1672 | 132096 | 1.27% | 98.73% |
| Contract events bytes | 532 | 16384 | 3.25% | 96.75% |
| Persistent rent (ledger-bytes) | 20736000 | - | - | - |
| Estimated fee (stroops, mainnet 2026-07-10 rates) | 2413551 | - | - | - |

### 1 lines, 5 approvals: `deliver`

| Resource | Used | Limit | Used % | Headroom % |
|---|---|---|---|---|
| CPU instructions | 807858 | 400000000 | 0.20% | 99.80% |
| Memory bytes | 1295431 | 41943040 | 3.09% | 96.91% |
| Ledger entries read (memory + disk) | 6 | 400 | 1.50% | 98.50% |
| Disk read entries | 0 | 200 | 0.00% | 100.00% |
| Write entries | 3 | 200 | 1.50% | 98.50% |
| Disk read bytes | 0 | 200000 | 0.00% | 100.00% |
| Write bytes | 1740 | 132096 | 1.32% | 98.68% |
| Contract events bytes | 240 | 16384 | 1.46% | 98.54% |
| Persistent rent (ledger-bytes) | 221875200 | - | - | - |
| Estimated fee (stroops, mainnet 2026-07-10 rates) | 4352165 | - | - | - |

### 1 lines, 5 approvals: `review (pays, transfers)`

| Resource | Used | Limit | Used % | Headroom % |
|---|---|---|---|---|
| CPU instructions | 1358520 | 400000000 | 0.34% | 99.66% |
| Memory bytes | 1344652 | 41943040 | 3.21% | 96.79% |
| Ledger entries read (memory + disk) | 11 | 400 | 2.75% | 97.25% |
| Disk read entries | 1 | 200 | 0.50% | 99.50% |
| Write entries | 7 | 200 | 3.50% | 96.50% |
| Disk read bytes | 92 | 200000 | 0.05% | 99.95% |
| Write bytes | 3044 | 132096 | 2.30% | 97.70% |
| Contract events bytes | 784 | 16384 | 4.79% | 95.21% |
| Persistent rent (ledger-bytes) | 134784000 | - | - | - |
| Estimated fee (stroops, mainnet 2026-07-10 rates) | 3536719 | - | - | - |

### 5 lines, 5 approvals: `submit`

| Resource | Used | Limit | Used % | Headroom % |
|---|---|---|---|---|
| CPU instructions | 877372 | 400000000 | 0.22% | 99.78% |
| Memory bytes | 1286674 | 41943040 | 3.07% | 96.93% |
| Ledger entries read (memory + disk) | 6 | 400 | 1.50% | 98.50% |
| Disk read entries | 0 | 200 | 0.00% | 100.00% |
| Write entries | 3 | 200 | 1.50% | 98.50% |
| Disk read bytes | 0 | 200000 | 0.00% | 100.00% |
| Write bytes | 2004 | 132096 | 1.52% | 98.48% |
| Contract events bytes | 244 | 16384 | 1.49% | 98.51% |
| Persistent rent (ledger-bytes) | 763084800 | - | - | - |
| Estimated fee (stroops, mainnet 2026-07-10 rates) | 9572460 | - | - | - |

### 5 lines, 5 approvals: `approve (final, reserves)`

| Resource | Used | Limit | Used % | Headroom % |
|---|---|---|---|---|
| CPU instructions | 855478 | 400000000 | 0.21% | 99.79% |
| Memory bytes | 1299632 | 41943040 | 3.10% | 96.90% |
| Ledger entries read (memory + disk) | 6 | 400 | 1.50% | 98.50% |
| Disk read entries | 0 | 200 | 0.00% | 100.00% |
| Write entries | 3 | 200 | 1.50% | 98.50% |
| Disk read bytes | 0 | 200000 | 0.00% | 100.00% |
| Write bytes | 2104 | 132096 | 1.59% | 98.41% |
| Contract events bytes | 532 | 16384 | 3.25% | 96.75% |
| Persistent rent (ledger-bytes) | 20736000 | - | - | - |
| Estimated fee (stroops, mainnet 2026-07-10 rates) | 2413935 | - | - | - |

### 5 lines, 5 approvals: `deliver`

| Resource | Used | Limit | Used % | Headroom % |
|---|---|---|---|---|
| CPU instructions | 931330 | 400000000 | 0.23% | 99.77% |
| Memory bytes | 1304079 | 41943040 | 3.11% | 96.89% |
| Ledger entries read (memory + disk) | 6 | 400 | 1.50% | 98.50% |
| Disk read entries | 0 | 200 | 0.00% | 100.00% |
| Write entries | 3 | 200 | 1.50% | 98.50% |
| Disk read bytes | 0 | 200000 | 0.00% | 100.00% |
| Write bytes | 2268 | 132096 | 1.72% | 98.28% |
| Contract events bytes | 240 | 16384 | 1.46% | 98.54% |
| Persistent rent (ledger-bytes) | 271641600 | - | - | - |
| Estimated fee (stroops, mainnet 2026-07-10 rates) | 4832702 | - | - | - |

### 5 lines, 5 approvals: `review (pays, transfers)`

| Resource | Used | Limit | Used % | Headroom % |
|---|---|---|---|---|
| CPU instructions | 1549360 | 400000000 | 0.39% | 99.61% |
| Memory bytes | 1355644 | 41943040 | 3.23% | 96.77% |
| Ledger entries read (memory + disk) | 11 | 400 | 2.75% | 97.25% |
| Disk read entries | 1 | 200 | 0.50% | 99.50% |
| Write entries | 7 | 200 | 3.50% | 96.50% |
| Disk read bytes | 92 | 200000 | 0.05% | 99.95% |
| Write bytes | 3572 | 132096 | 2.70% | 97.30% |
| Contract events bytes | 784 | 16384 | 4.79% | 95.21% |
| Persistent rent (ledger-bytes) | 134784000 | - | - | - |
| Estimated fee (stroops, mainnet 2026-07-10 rates) | 3537304 | - | - | - |

### 10 lines, 5 approvals: `submit`

| Resource | Used | Limit | Used % | Headroom % |
|---|---|---|---|---|
| CPU instructions | 1012037 | 400000000 | 0.25% | 99.75% |
| Memory bytes | 1293334 | 41943040 | 3.08% | 96.92% |
| Ledger entries read (memory + disk) | 6 | 400 | 1.50% | 98.50% |
| Disk read entries | 0 | 200 | 0.00% | 100.00% |
| Write entries | 3 | 200 | 1.50% | 98.50% |
| Disk read bytes | 0 | 200000 | 0.00% | 100.00% |
| Write bytes | 2544 | 132096 | 1.93% | 98.07% |
| Contract events bytes | 244 | 16384 | 1.49% | 98.51% |
| Persistent rent (ledger-bytes) | 1043020800 | - | - | - |
| Estimated fee (stroops, mainnet 2026-07-10 rates) | 12273015 | - | - | - |

### 10 lines, 5 approvals: `approve (final, reserves)`

| Resource | Used | Limit | Used % | Headroom % |
|---|---|---|---|---|
| CPU instructions | 883603 | 400000000 | 0.22% | 99.78% |
| Memory bytes | 1308422 | 41943040 | 3.12% | 96.88% |
| Ledger entries read (memory + disk) | 6 | 400 | 1.50% | 98.50% |
| Disk read entries | 0 | 200 | 0.00% | 100.00% |
| Write entries | 3 | 200 | 1.50% | 98.50% |
| Disk read bytes | 0 | 200000 | 0.00% | 100.00% |
| Write bytes | 2644 | 132096 | 2.00% | 98.00% |
| Contract events bytes | 532 | 16384 | 3.25% | 96.75% |
| Persistent rent (ledger-bytes) | 20736000 | - | - | - |
| Estimated fee (stroops, mainnet 2026-07-10 rates) | 2414417 | - | - | - |

### 10 lines, 5 approvals: `deliver`

| Resource | Used | Limit | Used % | Headroom % |
|---|---|---|---|---|
| CPU instructions | 1085715 | 400000000 | 0.27% | 99.73% |
| Memory bytes | 1315069 | 41943040 | 3.14% | 96.86% |
| Ledger entries read (memory + disk) | 6 | 400 | 1.50% | 98.50% |
| Disk read entries | 0 | 200 | 0.00% | 100.00% |
| Write entries | 3 | 200 | 1.50% | 98.50% |
| Disk read bytes | 0 | 200000 | 0.00% | 100.00% |
| Write bytes | 2928 | 132096 | 2.22% | 97.78% |
| Contract events bytes | 240 | 16384 | 1.46% | 98.54% |
| Persistent rent (ledger-bytes) | 333849600 | - | - | - |
| Estimated fee (stroops, mainnet 2026-07-10 rates) | 5433375 | - | - | - |

### 10 lines, 5 approvals: `review (pays, transfers)`

| Resource | Used | Limit | Used % | Headroom % |
|---|---|---|---|---|
| CPU instructions | 1787955 | 400000000 | 0.45% | 99.55% |
| Memory bytes | 1369564 | 41943040 | 3.27% | 96.73% |
| Ledger entries read (memory + disk) | 11 | 400 | 2.75% | 97.25% |
| Disk read entries | 1 | 200 | 0.50% | 99.50% |
| Write entries | 7 | 200 | 3.50% | 96.50% |
| Disk read bytes | 92 | 200000 | 0.05% | 99.95% |
| Write bytes | 4232 | 132096 | 3.20% | 96.80% |
| Contract events bytes | 784 | 16384 | 4.79% | 95.21% |
| Persistent rent (ledger-bytes) | 134784000 | - | - | - |
| Estimated fee (stroops, mainnet 2026-07-10 rates) | 3538035 | - | - | - |

## Entry and argument sizes (XDR bytes)

| Lines | PurchaseOrder entry (5 approvals) | Delivery entry | submit() input | Entry limit | Largest entry % |
|---|---|---|---|---|---|
| 1 | 1148 | 324 | 460 | 65536 | 1.75% |
| 5 | 1580 | 420 | 780 | 65536 | 2.41% |
| 10 | 2120 | 540 | 1180 | 65536 | 3.23% |

```text
test eleven_lines_are_refused ... ok
test ten_lines_five_approvals_fit ... ok
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.23s
```
