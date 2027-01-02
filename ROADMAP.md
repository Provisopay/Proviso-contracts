# Roadmap

The single record of what is done and what remains. **Every contribution must update this file** (see "How to update").

- **100% ready** means every required task in Phases 0 to 7 is Done, ending with the mainnet go or no-go (H-12).
- Phase 8 is the real-money pilot. It is tracked separately.
- **(P1)** tasks are useful but not required for 100%.
- There are no dates, because team size and review time are not known.

## Progress

<!-- progress:start -->
| Phase | Done | Required | Ready |
|---|---|---|---|
| 0: Planning | 10 | 10 | 100% |
| 1: Validate demand | 0 | 7 | 0% |
| 2: Contract (`proviso-contracts`) | 19 | 21 | 90% |
| 3: SDK (`proviso-sdk`) | 7 | 17 | 41% |
| 4: Drips Wave | 0 | 7 | 0% |
| 5: API (`proviso-api`) | 0 | 14 | 0% |
| 6: Web app (`proviso-web`) | 0 | 18 | 0% |
| 7: Harden | 0 | 12 | 0% |
| 8: Pilot | 0 | 5 | 0% |
| **Readiness (Phases 0 to 7)** | **36** | **106** | **33%** |
<!-- progress:end -->

Percentages count tasks, not effort. **The contract and the SDK work in tests, and one full purchase ran on testnet. Nothing has been audited, and no outside person has used it.** The API and web app on `main` are scaffolds.

## Start here

Gates G1 and G2 are open. The contract interface is frozen: a change to it needs a decision entry.

1. **V-01 and V-02:** start interviews now. They need no code.
2. **C-20:** get the same release hash on a second machine, then publish it.
3. **C-21:** deploy and seed testnet with one command. With S-08 and S-09 it finishes S-13, which opens gate G3.

**Longest chain:** repos → contract → SDK → testnet loop → API and web app → audit → go or no-go. The audit and interviews depend on other people, so arrange both early.

## Gates

Work past a gate does not start until it is met.

| Gate | Needs | Unlocks |
|---|---|---|
| G1 Plan accepted | P-06 to P-10 | Feature code. Scaffolds are allowed earlier |
| G2 Interface frozen | C-03 | SDK bindings and mock |
| G3 Core works | S-13 | Demo and Drips Wave |
| G4 Demand confirmed | V-07 says continue | API and web features. Empty scaffolds are allowed earlier |
| G5 App usable | U-17 | Final readiness checks |
| G6 Ready | H-12 | Mainnet |

## How to read the tables

- **Who:** Human = a person must do it, though AI may prepare drafts. Maintainer = AI may do it after approval. Open = anyone, including Wave contributors.
- **Size:** S, M or L compared with other tasks, not hours.
- **Status:** Todo, Doing, Blocked, Done or Cut.

## Phase 0: Planning

Finish the decisions that everything else depends on.

| ID | Task | Done when | Who | Size | Needs | Status | Evidence |
|---|---|---|---|---|---|---|---|
| P-01 | Draft PRD | Users, scope, requirements and scenarios written | Maintainer | S | - | Done | `PRD.md` |
| P-02 | Draft architecture, flows and structure | Documents exist and every diagram parses | Maintainer | M | P-01 | Done | `ARCHITECTURE.md`, `FLOW.md`, `project_structure.md` |
| P-03 | Simulate budget and payment rules | 15 scenarios and random runs balance | Maintainer | S | P-02 | Done | `PRD.md` appendix A |
| P-04 | Write agent rules and limits | Agent files and blacklist written | Maintainer | S | P-02 | Done | `AGENTS.md`, `CLAUDE.md`, `Constraints.md` |
| P-05 | Write roadmap and its update check | Check script passes on this file | Maintainer | S | P-04 | Done | `ROADMAP.md`, `scripts/roadmap.py` |
| P-06 | Review every entry in the decision log | Each is Accepted or Rejected, starting with D-002, D-003 and D-005 | Human | S | P-02 | Done | Owner accepted all 26 on 2027-01-01, `docs/Decision.md`. Owner confirmed this task done on 2027-01-01. Evidence briefs for D-002, D-003 and D-005: [contracts PR 83](https://github.com/Provisopay/Proviso-contracts/pull/83) |
| P-07 | Answer the open decisions in PRD section 13 | No default is left unconfirmed | Human | S | P-01 | Done | Owner accepted all defaults on 2027-01-01, `docs/PRD.md` section 13. Owner confirmed this task done on 2027-01-01 |
| P-08 | Check the name | Domain, GitHub, npm and trademark searched; name kept or changed | Human | S | P-01 | Done | Searches finished, `docs/research/trademark-search.md`. Closest match is Experian in Australia. Owner kept the name on 2027-01-01 knowing this. Owner confirmed this task done on 2027-01-01. Name availability report: [contracts PR 85](https://github.com/Provisopay/Proviso-contracts/pull/85) |
| P-09 | Choose a license | License chosen and accepted for outside contributions | Human | S | - | Done | Apache-2.0 chosen (D-025). `LICENSE` added to all four repos: [contracts PR 89](https://github.com/Provisopay/Proviso-contracts/pull/89), [SDK PR 39](https://github.com/Provisopay/Proviso-sdk/pull/39), [API PR 29](https://github.com/Provisopay/Proviso-api/pull/29), [web PR 36](https://github.com/Provisopay/Proviso-web/pull/36). Owner confirmed this task done on 2027-01-01. License comparison: [contracts PR 84](https://github.com/Provisopay/Proviso-contracts/pull/84) |
| P-10 | Create the GitHub organization and first two repos | Docs in place; `main` protected; CODEOWNERS, secret scanning and required checks on | Human | M | P-06, P-08, P-09 | Done | All four repos pushed to github.com/Provisopay, with security policy, code of conduct and changelog. On all four: `main` protected, `check` and `roadmap` required, secret scanning and push protection on, mallison031 named in CODEOWNERS. Owner confirmed this task done on 2027-01-01. Dependency and secret check script, not yet run in CI: [SDK PR 37](https://github.com/Provisopay/Proviso-sdk/pull/37) |

## Phase 1: Validate demand

Find out whether anyone will use this before building the app. Runs alongside Phases 2 and 3.

| ID | Task | Done when | Who | Size | Needs | Status | Evidence |
|---|---|---|---|---|---|---|---|
| V-01 | Write interview questions | Covers USDC, approval habits, late payment and team size, without leading questions | Open | S | P-07 | Doing | Buyer and seller guides merged: [contracts PR 82](https://github.com/Provisopay/Proviso-contracts/pull/82), [contracts PR 81](https://github.com/Provisopay/Proviso-contracts/pull/81). Remaining: a maintainer checks the guides |
| V-02 | Interview 10 organizations | 10 sets of notes; number willing to hold purchasing funds in USDC recorded | Human | L | V-01 | Todo |  |
| V-03 | Interview 5 sellers | Notes cover value of a visible reserve, wallet use and arbitration on silence | Human | M | V-01 | Todo |  |
| V-04 | Check law and tax in the first country | Written answers on escrow, money transmission and withholding tax | Human | M | P-07 | Doing | Question pack merged: [contracts PR 80](https://github.com/Provisopay/Proviso-contracts/pull/80). Remaining: written answers from an adviser |
| V-05 | Test cashing out USDC in the first country | A real small conversion completed, with cost and time recorded | Human | S | P-07 | Doing | Test protocol merged: [contracts PR 79](https://github.com/Provisopay/Proviso-contracts/pull/79). Remaining: a person runs one real small conversion |
| V-06 | Find a credible arbiter | One organization agrees in writing to act in the pilot | Human | M | V-04 | Doing | Criteria and outreach pack merged: [contracts PR 78](https://github.com/Provisopay/Proviso-contracts/pull/78). Remaining: contact candidates and get a written agreement |
| V-07 | Decide: continue, change or stop | Decision recorded in `Decision.md` against the PRD stop signal | Human | S | V-02, V-03, V-04, V-05 | Doing | Scoring script merged: [contracts PR 77](https://github.com/Provisopay/Proviso-contracts/pull/77). Remaining: the interviews and the decision |

## Phase 2: Contract (`proviso-contracts`)

Build the money rules. All source files here are locked.

| ID | Task | Done when | Who | Size | Needs | Status | Evidence |
|---|---|---|---|---|---|---|---|
| C-01 | Scaffold the repo | `make setup` and `make check` work from a clean clone and in CI | Maintainer | M | P-10 | Done | Setup and checks pass from a clean container ([contracts PR 71](https://github.com/Provisopay/Proviso-contracts/pull/71)) and in CI. CI also builds the WebAssembly with the real CLI, and the check is required: [contracts PR 86](https://github.com/Provisopay/Proviso-contracts/pull/86) |
| C-02 | Measure resource use early | Prototype with 10 lines and 5 approvals measured; line limit confirmed or lowered | Maintainer | M | C-01 | Done | Real contract measured by `contracts/org/tests/limits.rs` (10 lines, 5 approvals, longest values, every event field) against Mainnet limits with 25% headroom required; `make limits` runs it in the Wasm VM. Prototype measured in [contracts PR 75](https://github.com/Provisopay/Proviso-contracts/pull/75): under 5% of every limit. CI runs the same test natively, without the CPU check. Line limit of 10 confirmed |
| C-03 | Freeze interface spec v1 | `spec/org.v1.json` approved; changes now need a decision entry | Maintainer | M | C-02 | Done | Owner approved `spec/org.v1.json` on 2027-01-02, with D-027, D-028 and D-029. Written from the built Wasm (39 functions, 92 entries) and matched against a build with the real Stellar CLI. Merged: [contracts PR 91](https://github.com/Provisopay/Proviso-contracts/pull/91) |
| C-04 | Write shared scenario file | S01 to S15 in `scenarios.json` with expected balances | Open | S | C-03 | Done | Steps and balances for S01 to S15 in `scenarios/scenarios.json` ([contracts PR 76](https://github.com/Provisopay/Proviso-contracts/pull/76)), replayed on the real contract by `tests/scenarios_*.rs`. Merged: [contracts PR 91](https://github.com/Provisopay/Proviso-contracts/pull/91) |
| C-05 | Types, storage, events and errors | Round-trip and entry lifetime tests pass | Maintainer | M | C-03 | Done | Typed storage helpers extend lifetimes on every access (`storage.rs`); round trips in every test; lifetimes in `tests/archive.rs`. Merged: [contracts PR 91](https://github.com/Provisopay/Proviso-contracts/pull/91) |
| C-06 | Roles and separation checks | Every forbidden role overlap has a failing-case test | Maintainer | M | C-05 | Done | `roles.rs`; failing cases in `tests/roles.rs` and `tests/attacks_roles.rs`. Merged: [contracts PR 91](https://github.com/Provisopay/Proviso-contracts/pull/91) |
| C-07 | Deposit, withdrawal and reconcile | Two different people needed to withdraw; surplus credited correctly | Maintainer | M | C-06 | Done | `treasury/`; `tests/treasury.rs`. Merged: [contracts PR 91](https://github.com/Provisopay/Proviso-contracts/pull/91) |
| C-08 | Budgets | Create, allocate and deallocate keep the accounting equations true | Maintainer | S | C-07 | Done | `budget/`, `org/`; `tests/budget.rs`, `tests/org.rs`. Merged: [contracts PR 91](https://github.com/Provisopay/Proviso-contracts/pull/91) |
| C-09 | Submit, approve, reject, cancel and reserve | Final approval reserves everything or changes nothing | Maintainer | L | C-08 | Done | `order/submit.rs`, `order/approve.rs`, `order/cancel.rs`; `tests/order_submit.rs`, `tests/order_approve.rs`, `tests/order_cancel.rs`. Merged: [contracts PR 91](https://github.com/Provisopay/Proviso-contracts/pull/91) |
| C-10 | Acknowledge, decline, payout and extend deadline | Late acknowledgement fails; payout cannot be the contract | Maintainer | M | C-09 | Done | `order/acknowledge.rs`, `order/amend.rs`; `tests/order_cancel.rs`, `tests/order_amend.rs`. Merged: [contracts PR 91](https://github.com/Provisopay/Proviso-contracts/pull/91) |
| C-11 | Submit and review delivery, with `pay_accepted()` | 8 of 10 pays exactly 400; claims after the deadline fail | Maintainer | L | C-10 | Done | `payment/mod.rs`, `delivery/submit.rs`, `delivery/review.rs`; `tests/delivery_submit.rs`, `tests/delivery_review.rs`. Merged: [contracts PR 91](https://github.com/Provisopay/Proviso-contracts/pull/91) |
| C-12 | Escalate, resolve, raise acceptance and drop dispute | Payment stays between accepted and claimed amounts | Maintainer | L | C-11 | Done | `delivery/escalate.rs`, `delivery/resolve.rs`, `delivery/raise.rs`; `tests/delivery_dispute.rs`. Merged: [contracts PR 91](https://github.com/Provisopay/Proviso-contracts/pull/91) |
| C-13 | Replace arbiter and receiver | Swapped arbiter proposal fails; separation rules rechecked | Maintainer | M | C-12 | Done | `delivery/arbiter.rs`, `order/receiver.rs`; `tests/delivery_dispute.rs`, `tests/order_amend.rs`. Merged: [contracts PR 91](https://github.com/Provisopay/Proviso-contracts/pull/91) |
| C-14 | Close, seller close and refund | Unpaid money returns; refunds cannot exceed payments | Maintainer | M | C-12 | Done | `order/close.rs`, `payment/refund.rs`; `tests/order_close.rs`, `tests/payment_refund.rs`. Merged: [contracts PR 91](https://github.com/Provisopay/Proviso-contracts/pull/91) |
| C-15 | Freeze | New activity stops; every settlement action still works | Maintainer | S | C-13, C-14 | Done | `org/config.rs`; a frozen-case test in every function test file and `tests/invariants_liveness.rs`. Merged: [contracts PR 91](https://github.com/Provisopay/Proviso-contracts/pull/91) |
| C-16 | Scenario tests | All 15 pass against the real contract | Open | M | C-04, C-15 | Done | `tests/scenarios_s01_s05.rs`, `scenarios_s06_s10.rs`, `scenarios_s11_s15.rs` replay `scenarios.json`; all 15 pass. Merged: [contracts PR 91](https://github.com/Provisopay/Proviso-contracts/pull/91) |
| C-17 | Randomized accounting and closing tests | Equations hold; buyer can always close if nothing is escalated | Maintainer | L | C-15 | Done | Reference model `tests/common/model.rs` ([contracts PR 74](https://github.com/Provisopay/Proviso-contracts/pull/74)); `tests/invariants_accounting.rs` (contract vs model, 48 random sequences); `tests/invariants_liveness.rs` (every non-escalated state closes). Merged: [contracts PR 91](https://github.com/Provisopay/Proviso-contracts/pull/91) |
| C-18 | Attack tests | Every attack listed in architecture section 9 has a test | Open | L | C-15 | Done | `tests/attacks_payment.rs`, `attacks_roles.rs`, `attacks_delivery.rs`: double payment, double approval, overflow, missing trustline, swapped arbiter, stale role, endless deliveries, self-payment, re-entrant token. Merged: [contracts PR 91](https://github.com/Provisopay/Proviso-contracts/pull/91) |
| C-19 | Archived data recovery test | An expired order is restored and completed | Open | M | C-15 | Done | `tests/archive.rs`: expired order, delivery, budget, member and instance entries restored and the order completed; entries to restore listed there. Merged: [contracts PR 91](https://github.com/Provisopay/Proviso-contracts/pull/91) |
| C-20 | Repeatable build and published code hash | Two machines produce the same hash | Maintainer | M | C-15 | Doing | Build script merged: [contracts PR 73](https://github.com/Provisopay/Proviso-contracts/pull/73). Three clean builds on one machine gave the same hash, and a changed line was refused. Remaining: the same hash from a second machine, and publish it |
| C-21 | Testnet deployment | One command deploys and seeds; address and hash recorded | Maintainer | M | C-16, C-17, C-20 | Todo |  |

## Phase 3: SDK (`proviso-sdk`)

Give the app and contributors one safe way in.

| ID | Task | Done when | Who | Size | Needs | Status | Evidence |
|---|---|---|---|---|---|---|---|
| S-01 | Scaffold the repo | `pnpm setup:dev` and `pnpm check` work from a clean clone and in CI | Maintainer | M | P-10 | Done | Setup and checks pass from a clean container ([contracts PR 71](https://github.com/Provisopay/Proviso-contracts/pull/71)) and in CI |
| S-02 | Generate bindings | CI fails if output differs from the pinned spec | Maintainer | M | S-01, C-03 | Done | `pnpm generate:check` runs inside `pnpm check`, which CI requires: [SDK PR 41](https://github.com/Provisopay/Proviso-sdk/pull/41) |
| S-03 | Amount conversion | Text and `bigint` convert both ways with no rounding | Open | S | S-01 | Done | Merged: [SDK PR 36](https://github.com/Provisopay/Proviso-sdk/pull/36) |
| S-04 | Mock client | Runs S01 to S15 in memory with the frozen interface | Maintainer | L | S-02, C-04 | Done | All 15 scenarios pass in memory: [SDK PR 41](https://github.com/Provisopay/Proviso-sdk/pull/41) |
| S-05 | Plain-language errors | Every error number has a message and a next step | Open | M | S-02 | Done | Merged: [SDK PR 38](https://github.com/Provisopay/Proviso-sdk/pull/38). Checked number for number against the frozen interface: [SDK PR 41](https://github.com/Provisopay/Proviso-sdk/pull/41) |
| S-06 | Event decoding | Every event decodes; unknown versions fail clearly | Open | M | S-02 | Done | All 30 events decode; unknown names and versions are refused: [SDK PR 41](https://github.com/Provisopay/Proviso-sdk/pull/41) |
| S-07 | Private-details fingerprint | Shared test vectors published and passing | Maintainer | M | S-01 | Doing | Hash and shared test vectors merged: [SDK PR 35](https://github.com/Provisopay/Proviso-sdk/pull/35). Remaining: check the vectors in the API and web |
| S-08 | Genuine-contract, token and payout checks | Wrong hash, unknown token and missing trustline are all caught | Maintainer | M | S-02 | Doing | All three checks merged: [SDK PR 30](https://github.com/Provisopay/Proviso-sdk/pull/30), [SDK PR 29](https://github.com/Provisopay/Proviso-sdk/pull/29), [SDK PR 28](https://github.com/Provisopay/Proviso-sdk/pull/28). Combined and exported as `checkReserve`: [SDK PR 41](https://github.com/Provisopay/Proviso-sdk/pull/41). Remaining: publish the release hash list (C-20) |
| S-09 | Build, sign and track transactions | Unknown results are looked up by hash and never resent | Maintainer | L | S-02 | Doing | Build, submit and track merged: [SDK PR 33](https://github.com/Provisopay/Proviso-sdk/pull/33), [SDK PR 32](https://github.com/Provisopay/Proviso-sdk/pull/32). Exported, and a full purchase ran on testnet: [SDK PR 41](https://github.com/Provisopay/Proviso-sdk/pull/41). Remaining: store `firstSentAt` with each hash, add a time limit to each lookup |
| S-10 | Restore archived entries | SDK restores and retries after asking the user | Maintainer | M | S-09, C-19 | Doing | Restore flow merged, tested with fixtures: [SDK PR 31](https://github.com/Provisopay/Proviso-sdk/pull/31). Exported: [SDK PR 41](https://github.com/Provisopay/Proviso-sdk/pull/41). Remaining: try on a real archived entry on testnet |
| S-11 | Photo evidence adapter | Produces a stable file hash and a viewable record | Open | S | S-01 | Doing | Merged: [SDK PR 34](https://github.com/Provisopay/Proviso-sdk/pull/34). Remaining: export it |
| S-12 | Mock and contract agree | Same scenarios give the same balances, states and errors | Open | M | S-04, C-16 | Done | Every scenario step is compared with the record the contract tests wrote: [SDK PR 41](https://github.com/Provisopay/Proviso-sdk/pull/41) |
| S-13 | Full purchase in one command | `examples/full-loop.ts` passes on testnet: 600 available, 0 reserved, 400 spent | Maintainer | M | S-08, S-09, C-21 | Doing | `examples/full-loop.ts` gave 600, 0 and 400 on testnet: [SDK PR 41](https://github.com/Provisopay/Proviso-sdk/pull/41). Remaining: S-08, S-09 and C-21 |
| S-14 | Demo screen | Shows budget totals changing through the loop | Open | M | S-13 | Doing | Screen merged on the mock: [SDK PR 41](https://github.com/Provisopay/Proviso-sdk/pull/41). Remaining: open it in a real browser, S-13 |
| S-15 | Quick-start guide | A new developer completes it without help | Open | S | S-13 | Doing | Guide merged: [SDK PR 41](https://github.com/Provisopay/Proviso-sdk/pull/41). Remaining: a new developer completes it, S-13 |
| S-16 | Publish a test version | Package published by a maintainer with pinned contract hash | Human | S | S-12, S-13, S-17 | Todo |  |
| S-17 | Rename the package to `@provisopay/sdk` | Package name, docs and every reference in the API and web app changed; checks pass | Maintainer | S | P-08 | Todo |  |

## Phase 4: Drips Wave

Bring in contributors once there is something real to show.

| ID | Task | Done when | Who | Size | Needs | Status | Evidence |
|---|---|---|---|---|---|---|---|
| W-01 | README and short demo video | Shows 8 of 10 items accepted and the remainder returned | Maintainer | S | S-14 | Todo |  |
| W-02 | Clean-clone test | Someone outside the project sets up both repos with one command each | Human | S | S-15 | Doing | Automated test passes for both repos: [contracts PR 71](https://github.com/Provisopay/Proviso-contracts/pull/71). Remaining: a person outside the project does it, S-15 |
| W-03 | Check live Wave rules | Limits, dates and identity checks confirmed | Human | S | W-01 | Doing | Rules guide merged: [contracts PR 72](https://github.com/Provisopay/Proviso-contracts/pull/72). Remaining: a person confirms the live limits and dates before the Wave |
| W-04 | Write the first 10 issues | Each uses the template and fits in one week | Maintainer | M | W-03 | Doing | Triage and review guide merged: [contracts PR 70](https://github.com/Provisopay/Proviso-contracts/pull/70). Remaining: choose the first 10 issues |
| W-05 | Apply with the first two repos | Application sent after W-01, W-02 and W-04; result recorded | Human | S | W-01, W-02, W-04 | Todo |  |
| W-06 | Run the first Wave | Every submitted PR reviewed before the Wave closes | Human | L | W-05 | Todo |  |
| W-07 | Review the first Wave | Lessons recorded; issue cap for the next Wave set | Human | S | W-06 | Todo |  |

## Phase 5: API (`proviso-api`)

Store private details and make chain data easy to search. Starts only if V-07 says continue.

| ID | Task | Done when | Who | Size | Needs | Status | Evidence |
|---|---|---|---|---|---|---|---|
| A-01 | Scaffold the repo | Setup, check, local database and CI work from a clean clone | Maintainer | M | V-07, S-16 | Doing | Folder structure and data models only. Remaining: local database setup, CI. Feature work waits for V-07 |
| A-02 | Database tables and migrations | All architecture section 7.2 tables exist; clean install works | Maintainer | M | A-01 | Doing | Models drafted. Names moved to private tables (D-022, https://github.com/Provisopay/Proviso-api/pull/26). Remaining: review, first migration |
| A-03 | Wallet sign-in | Expired, reused and wrong-site challenges fail | Maintainer | L | A-02 | Todo |  |
| A-04 | Access rules | Each role and order party tested, including denied cases | Maintainer | M | A-03 | Todo |  |
| A-05 | Register organizations | Unknown code hash is refused | Open | S | A-04, S-08 | Todo |  |
| A-06 | Private order drafts | Hash matches the SDK and links to the on-chain order | Open | M | A-04, S-07 | Todo |  |
| A-07 | Private documents | Scanned uploads; links expire within 5 minutes; access logged | Maintainer | L | A-04 | Todo |  |
| A-08 | Event indexer | Restart halfway loses and duplicates nothing | Maintainer | L | A-05, S-06 | Todo |  |
| A-09 | Rebuild from the contract | Emptied chain tables are restored to matching balances | Maintainer | L | A-08 | Todo |  |
| A-10 | Budgets, orders and timeline | Results match the contract and respect access rules | Open | M | A-08 | Todo |  |
| A-11 | Tasks for the signed-in user | Correct list for each role | Open | M | A-10 | Todo |  |
| A-12 | Hourly comparison and alerts | A planted mismatch triggers an alert | Maintainer | M | A-08 | Todo |  |
| A-13 | API description file | Generated and checked in CI | Open | S | A-10 | Todo |  |
| A-14 | Backup and restore drill | Private details restored from backup and hashes verified | Human | M | A-07 | Todo |  |
| A-15 | Email notifications (P1) | Approvals, deliveries, deadlines and payments covered | Open | M | A-10 | Todo |  |
| A-16 | CSV export (P1) | Totals match the contract | Open | S | A-10 | Todo |  |
| A-17 | Read-only auditor access (P1) | Auditor can view and cannot change anything | Maintainer | M | A-07 | Todo |  |

## Phase 6: Web app (`proviso-web`)

Let a non-technical person complete a purchase.

| ID | Task | Done when | Who | Size | Needs | Status | Evidence |
|---|---|---|---|---|---|---|---|
| U-01 | Reconsider Next.js, then scaffold | D-014 settled; setup, check and CI work | Maintainer | M | V-07, S-16 | Doing | Folder structure only, using Next.js provisionally. Remaining: settle D-014, CI. Feature work waits for V-07. Next.js and Vite comparison merged, recommends Vite: [web PR 35](https://github.com/Provisopay/Proviso-web/pull/35). The owner has not decided |
| U-02 | Wallet connection and sign-in | Switching account clears the old session and data | Maintainer | M | U-01, A-03 | Todo |  |
| U-03 | Transaction progress | All states in flow section 11 shown, including Unknown | Maintainer | M | U-01, S-09 | Todo |  |
| U-04 | Organization setup and settings | People, roles, tiers, windows and freeze work | Open | L | U-02, U-03, A-05 | Todo |  |
| U-05 | Budgets | Deposit, allocate, withdraw and view all four totals | Open | M | U-04, A-10 | Todo |  |
| U-06 | New purchase request | Warns about low budget and too few approvers | Open | L | U-05, A-06, A-07 | Todo |  |
| U-07 | Order page and approvals | Shows budget effect before signing | Open | L | U-06 | Todo |  |
| U-08 | Seller page | Reserve checked from the chain; warnings block acknowledgement | Maintainer | L | U-03, S-08, A-06 | Todo |  |
| U-09 | Receive goods | Works at 360 px with photo and per-line quantities | Open | M | U-07, U-08, S-11 | Todo |  |
| U-10 | Disputes and arbiter page | Every way out of a dispute is available | Open | L | U-09 | Todo |  |
| U-11 | Close, extend, refund and replace people | Each action shows its effect first | Open | M | U-09 | Todo |  |
| U-12 | Dashboard | Shows work waiting for the signed-in user | Open | M | U-07, A-11 | Todo |  |
| U-13 | Required notices | All PRD section 6 rules appear where they matter | Open | S | U-10 | Todo |  |
| U-14 | Failure behavior | Every row in flow section 12 tested | Open | M | U-10, U-12 | Todo |  |
| U-15 | Accessibility and mobile pass | Core flows meet WCAG 2.2 AA and work at 360 px | Open | M | U-13 | Todo |  |
| U-16 | Full browser tests | Main loop, silent receiver, dispute and refund pass | Open | L | U-11, U-14 | Todo |  |
| U-17 | Unaided user test | 3 non-technical people each complete an order without help | Human | M | U-15, U-16 | Todo |  |
| U-19 | Fix wallet package licenses | No GPL package in the built app; the Reown license read and accepted, or those wallets left out | Maintainer | S | U-01 | Todo |  |
| U-18 | Split-purchase warning (P1) | Similar orders within 30 days are flagged | Open | S | U-06 | Todo |  |

## Phase 7: Harden

Prove it is safe enough for real money.

| ID | Task | Done when | Who | Size | Needs | Status | Evidence |
|---|---|---|---|---|---|---|---|
| H-01 | Threat review | Each row in architecture section 8 has a test or an accepted risk | Maintainer | M | U-16, A-12 | Doing | Threat map merged: [contracts PR 69](https://github.com/Provisopay/Proviso-contracts/pull/69). Remaining: the owner settles its 18 gaps and 15 open risks |
| H-02 | Independent contract audit | Report received for the exact release code | Human | L | C-17, C-18, C-20, H-01 | Todo |  |
| H-03 | Fix and recheck audit findings | No open critical or high finding | Maintainer | L | H-02 | Todo |  |
| H-04 | Security test of API and web app | No open critical or high finding | Human | L | H-01 | Todo |  |
| H-05 | Practice moving to a new contract | Freeze, settle and move completed on testnet using a written guide | Maintainer | M | C-21, U-16 | Doing | Written guide merged: [contracts PR 68](https://github.com/Provisopay/Proviso-contracts/pull/68). Remaining: practice it on testnet |
| H-06 | Incident and lost-key plan | Practiced once; contacts and steps written | Human | M | H-05 | Doing | Plan merged: [contracts PR 67](https://github.com/Provisopay/Proviso-contracts/pull/67). Remaining: fill in contacts and practice it once |
| H-07 | Monitoring | Alerts tested for mismatch, lag, outage and failed jobs | Maintainer | M | A-12 | Todo |  |
| H-08 | Speed check | 95% of changes appear within 15 seconds | Maintainer | S | U-16 | Todo |  |
| H-09 | Legal approval, terms and privacy notice | Written approval for the pilot country, including the name (D-026) | Human | L | V-04, V-07 | Doing | Draft for a lawyer merged, not for publication: [contracts PR 65](https://github.com/Provisopay/Proviso-contracts/pull/65). Remaining: written legal approval |
| H-10 | Dependency and license review | No unresolved serious warning or incompatible license | Open | S | U-16, U-19 | Doing | Review script merged: [contracts PR 66](https://github.com/Provisopay/Proviso-contracts/pull/66). First run on 2027-01-01 reported 38 serious findings, mostly in the web wallet kit. Remaining: resolve them |
| H-11 | Balance caps in the app | Deposits above the pilot cap are blocked in the app | Maintainer | S | U-05 | Todo |  |
| H-12 | Mainnet go or no-go | All tasks above Done; decision recorded by a maintainer | Human | S | A-14, U-17, H-03, H-04, H-06, H-07, H-08, H-09, H-10, H-11 | Todo |  |

## Phase 8: Pilot

Real use after readiness reaches 100%. Tracked separately.

| ID | Task | Done when | Who | Size | Needs | Status | Evidence |
|---|---|---|---|---|---|---|---|
| L-01 | Deploy to mainnet | Release hash matches the audited code and is published | Human | M | H-12 | Todo |  |
| L-02 | Bring in 3 organizations | Multisig Admin, roles and arbiter confirmed for each | Human | L | L-01, V-06 | Todo |  |
| L-03 | Complete 10 real orders each | 30 orders closed or settled | Human | L | L-02 | Todo |  |
| L-04 | Measure against the PRD | Dispute rate and accounting results published | Human | S | L-03 | Todo |  |
| L-05 | Decide what comes next | Continue, change or stop recorded in `Decision.md` | Human | S | L-04 | Todo |  |

## How to update

Applies to people, AI agents and Wave contributors.

### In `proviso-contracts`

1. Before starting, find your task. If none fits, add one at the end of the right phase with the next number.
2. Change only your task's row, plus any new task you discovered.
3. In the same pull request, set the status and add evidence:
   - **Done:** every "Done when" condition is met. Add the PR link, test or document.
   - **Doing:** part of the work is merged. Say what remains.
   - **Blocked:** name what is blocking it.
   - **Cut:** link the decision entry that removed it.
4. Run `python3 scripts/roadmap.py --write` to refresh the totals.
5. If two updates conflict, keep both task rows and run the command again.

### In any other repo

This file lives only in `proviso-contracts`. Open a small pull request there and put its link in yours:

`Roadmap: S-05 https://github.com/<org>/proviso-contracts/pull/<number>`

Merge the code first, then the roadmap update.

### When nothing changes

For a typo or similar small fix, write this in the pull request:

`Roadmap: no change - <reason>`

### Rules

- Never mark a task Done because code was written. Its "Done when" must be true and checked.
- AI must not mark a Human task Done. A maintainer does that.
- Never delete a task or reuse its number. Mark it Cut.
- If later work breaks a Done task, set it back to Doing and say why.
- A change to a gate, or to what 100% means, needs a maintainer and a `Decision.md` entry.

### What enforces this

`scripts/roadmap.py` checks IDs, dependencies, evidence and totals. The `roadmap` workflow fails a pull request that skips the update. It is a **required check** on `main` in all four repos (part of P-10). It cannot tell whether a Done claim is true, so reviewers must check the evidence.
