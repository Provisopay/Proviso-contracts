# Issue backlog by phase

**Status: all 137 issues were created on GitHub on 2027-01-01, plus one foundation issue per repo.** GitHub is the live record. This page explains how the work was split.

## The independence rule

Most of this project is a chain, so not every issue can be open on day one. Issues are released in three batches, and **an issue is only published once nothing blocks it**. Any open issue can then be picked up, in any order.

| Batch | Publish when |
|---|---|
| A | Now. Works on the current code |
| B | After one maintainer foundation change in that repo (below) |
| C | After that phase's A and B issues, and any earlier phase it uses, are merged |

Within a batch, each issue:

- owns its own files, and no other issue in the batch edits them
- tests against seeded state, fixtures or the mock, never another open issue's work
- adds its own test file
- leaves shared files, such as lockfiles and `ROADMAP.md` totals, to the maintainer at merge

## Count

| Phase | A | B | C | Total |
|---|---|---|---|---|
| 0: Planning | 5 | 0 | 0 | **5** |
| 1: Validate demand | 6 | 0 | 0 | **6** |
| 2: Contract | 5 | 20 | 11 | **36** |
| 3: SDK | 10 | 7 | 6 | **23** |
| 4: Drips Wave | 3 | 0 | 1 | **4** |
| 5: API | 0 | 22 | 1 | **23** |
| 6: Web app | 0 | 23 | 4 | **27** |
| 7: Harden | 5 | 0 | 5 | **10** |
| 8: Pilot | 0 | 0 | 3 | **3** |
| **All** | **34** | **72** | **31** | **137** |

## Foundations (maintainer work)

| Repo | Must contain before batch B |
|---|---|
| contracts | Approved event plan, frozen spec, constructor, views, storage helpers, role checks, `pay_accepted()`, test fixtures, and one stub file per function already wired into `lib.rs` |
| sdk | Generated bindings, mock state with a seeding helper, and empty client and mock files already wired in |
| api | Approved tables, first migration, local test database, and replaceable sign-in, access and chain interfaces |
| web | App shell, data providers, mock client, fixtures, and replaceable wallet and transaction interfaces |

## Issue format

- **Title:** `[Phase 2] Implement refund`
- **Labels:** `phase-2`, plus `trivial`, `medium` or `high`
- **Body:** the repo's Wave template, with the phase on the first line

Drips gives 100, 150 or 200 points for Trivial, Medium or High. A Wave may cap points per repo or organization, so check the live budget. `PRD.md` section 11 caps the first Wave at 10 issues. Source: docs.drips.network, read 2027-01-01.

`*` marks a locked path. It needs maintainer approval for that issue, and money code should not go to outside contributors.

Contract paths starting with `src/` are inside `contracts/org/`.

## Phase 0: Planning

5 issues. **Issues cannot finish:** Owner must still accept the decisions, pick the name and license, and turn on branch protection (P-06 to P-10).

| ID | Batch | Repo | Issue | Owns | Done when | Complexity | Task |
|---|---|---|---|---|---|---|---|
| 0.01 | A | contracts | Report name availability for "Proviso" | `docs/research/name-check.md` | Domain, GitHub, npm and trademark results, each with a source and date | Medium | P-08 |
| 0.02 | A | contracts | Compare licenses for code and outside contributions | `docs/research/license-options.md` | 3 or more options checked against current dependencies, with one recommendation | Medium | P-09 |
| 0.03 | A | contracts | Write evidence briefs for D-002, D-003 and D-005 | `docs/research/core-decisions.md` | Each brief has evidence for, evidence against and a recommendation | Medium | P-06 |
| 0.04 | A | web | Compare Next.js and Vite for D-014 | `docs/research/framework-choice.md` | Both build the same small screen; size, build time and trade-offs recorded | Medium | P-06 |
| 0.05 | A | sdk | Add a script that rejects banned packages and committed secrets | `scripts/policy-check.mjs` | Fails on a planted banned package and a planted fake key; passes on main | Medium | P-10 |

## Phase 1: Validate demand

6 issues. **Issues cannot finish:** People must hold the interviews, get legal answers, cash out real USDC, sign an arbiter and decide (V-02 to V-07).

| ID | Batch | Repo | Issue | Owns | Done when | Complexity | Task |
|---|---|---|---|---|---|---|---|
| 1.01 | A | contracts | Write the buyer interview guide | `docs/research/interview-buyers.md` | Covers USDC, approvals, late payment and team size with no leading questions | Medium | V-01 |
| 1.02 | A | contracts | Write the seller interview guide | `docs/research/interview-sellers.md` | Covers visible reserve, wallet use and arbitration on silence | Medium | V-01 |
| 1.03 | A | contracts | Write the legal and tax question pack | `docs/research/legal-questions.md` | Questions on escrow, money transmission and withholding, ready for a lawyer in any country | Medium | V-04 |
| 1.04 | A | contracts | Write the USDC cash-out test protocol | `docs/research/cash-out-test.md` | Steps, and a sheet recording cost, time and failures | Trivial | V-05 |
| 1.05 | A | contracts | Define arbiter criteria and an outreach pack | `docs/research/arbiter-pack.md` | Selection criteria, duties, limits and a draft agreement outline | Medium | V-06 |
| 1.06 | A | contracts | Build the interview scorecard and stop-signal calculator | `scripts/interview-score.py` | Sample data gives the right continue, change or stop result, with tests | Medium | V-07 |

## Phase 2: Contract

36 issues. **Issues cannot finish:** The foundation (locked files), review of every money change, and publishing the code hash.

| ID | Batch | Repo | Issue | Owns | Done when | Complexity | Task |
|---|---|---|---|---|---|---|---|
| 2.01 | A | contracts | Write the steps for scenarios S01 to S15 | `scenarios/scenarios.json` | All 15 have steps; a checker confirms each ends at its expected balance | Medium | C-04 |
| 2.02 | A | contracts | Measure a 10-line, 5-approval order | `prototypes/limits/` | Resource use recorded against network limits; line limit confirmed or a lower one proposed | High | C-02 |
| 2.03 | A | contracts | Build a reference model of the accounting rules | `contracts/org/tests/common/model.rs` | Random actions keep every section 5.4 equation true in the model | High | C-17 |
| 2.04 | A | contracts | Make the WebAssembly build repeatable | `scripts/build-release.sh` | Two clean builds give the same hash | Medium | C-20 |
| 2.05 | A | contracts | Build WebAssembly in CI | `.github/workflows/check.yml` * | CI builds the contract and fails on a build error | Medium | C-01 |
| 2.06 | B | contracts | Implement deposit and reconcile | `src/treasury/deposit.rs` * | Surplus credited once; frozen blocks deposit, not reconcile | Medium | C-07 |
| 2.07 | B | contracts | Implement two-person withdrawals | `src/treasury/withdrawal.rs` * | Same person fails; second payout fails | High | C-07 |
| 2.08 | B | contracts | Implement create budget and set active | `src/budget/manage.rs` * | Inactive flag saved; non-Finance callers fail | Medium | C-08 |
| 2.09 | B | contracts | Implement allocate and deallocate | `src/budget/allocate.rs` * | Equations hold; reserved money cannot move | Medium | C-08 |
| 2.10 | B | contracts | Implement member management | `src/org/members.rs` * | Last Admin cannot be removed | Medium | C-06 |
| 2.11 | B | contracts | Implement rules and freeze | `src/org/config.rs` * | Bad tiers and windows fail; open orders are unaffected | Medium | C-15 |
| 2.12 | B | contracts | Implement order submission | `src/order/submit.rs` * | Every input rule has a failing test | High | C-09 |
| 2.13 | B | contracts | Implement approval and reserve | `src/order/approve.rs` * | Final approval reserves everything or changes nothing; stale approvers are not counted | High | C-09 |
| 2.14 | B | contracts | Implement reject and cancel | `src/order/cancel.rs` * | Cancelling an Approved order returns the full reserve | Medium | C-09 |
| 2.15 | B | contracts | Implement acknowledge and decline | `src/order/acknowledge.rs` * | Late acknowledgement fails; decline returns the reserve | Medium | C-10 |
| 2.16 | B | contracts | Implement deadline extension and payout change | `src/order/amend.rs` * | Earlier deadline fails; the contract cannot be the payout | Medium | C-10 |
| 2.17 | B | contracts | Implement delivery submission | `src/delivery/submit.rs` * | Late and over-quantity claims fail | High | C-11 |
| 2.18 | B | contracts | Implement delivery review | `src/delivery/review.rs` * | 8 of 10 pays exactly 400; a failed transfer changes nothing | High | C-11 |
| 2.19 | B | contracts | Implement escalate and drop dispute | `src/delivery/escalate.rs` * | Window edges tested; silence never pays | Medium | C-12 |
| 2.20 | B | contracts | Implement arbiter resolution | `src/delivery/resolve.rs` * | Only the increase is paid, within accepted and claimed | High | C-12 |
| 2.21 | B | contracts | Implement raised acceptance | `src/delivery/raise.rs` * | Requesting Admin fails; stays Escalated unless fully paid | High | C-12 |
| 2.22 | B | contracts | Implement arbiter replacement | `src/delivery/arbiter.rs` * | A swapped proposal fails | Medium | C-13 |
| 2.23 | B | contracts | Implement receiver replacement | `src/order/receiver.rs` * | Every separation rule is rechecked | Medium | C-13 |
| 2.24 | B | contracts | Implement both ways to close | `src/order/close.rs` * | Unpaid money returns; an unresolved delivery blocks Finance only | High | C-14 |
| 2.25 | B | contracts | Implement refund | `src/payment/refund.rs` * | Cannot exceed payments; works after closing | Medium | C-14 |
| 2.26 | C | contracts | Test scenarios S01 to S05 | `contracts/org/tests/scenarios_s01_s05.rs` | All 5 pass on the real contract | Medium | C-16 |
| 2.27 | C | contracts | Test scenarios S06 to S10 | `contracts/org/tests/scenarios_s06_s10.rs` | All 5 pass on the real contract | Medium | C-16 |
| 2.28 | C | contracts | Test scenarios S11 to S15 | `contracts/org/tests/scenarios_s11_s15.rs` | All 5 pass on the real contract | Medium | C-16 |
| 2.29 | C | contracts | Test accounting with random actions | `contracts/org/tests/invariants_accounting.rs` | Contract and model agree over random sequences | High | C-17 |
| 2.30 | C | contracts | Test that the buyer can always close | `contracts/org/tests/invariants_liveness.rs` | Every non-Escalated state reaches Closed after the deadline | High | C-17 |
| 2.31 | C | contracts | Attack payments | `contracts/org/tests/attacks_payment.rs` | Double payment, overflow and self-payment all fail | High | C-18 |
| 2.32 | C | contracts | Attack roles | `contracts/org/tests/attacks_roles.rs` | Double approval, stale role and swapped arbiter all fail | High | C-18 |
| 2.33 | C | contracts | Attack delivery | `contracts/org/tests/attacks_delivery.rs` | Endless deliveries and a missing trustline are handled safely | High | C-18 |
| 2.34 | C | contracts | Test recovery of archived orders | `contracts/org/tests/archive.rs` | An expired order is restored and completed | High | C-19 |
| 2.35 | C | contracts | Test the real contract against network limits | `contracts/org/tests/limits.rs` | The largest order fits, and CI fails if it stops fitting | Medium | C-02 |
| 2.36 | C | contracts | Build one-command testnet deploy and seed | `scripts/deploy-testnet.sh` * | A clean run deploys, seeds and records address and hash | High | C-21 |

## Phase 3: SDK

23 issues. **Issues cannot finish:** The foundation (bindings from the frozen spec) and publishing the package (S-16).

| ID | Batch | Repo | Issue | Owns | Done when | Complexity | Task |
|---|---|---|---|---|---|---|---|
| 3.01 | A | sdk | Implement exact amount conversion | `src/amounts.ts` | Extra decimals are rejected; random round trips match | Trivial | S-03 |
| 3.02 | A | sdk | Implement the order details hash and test vectors | `src/hash/index.ts` * | Shared vectors pass; key order does not matter | Medium | S-07 |
| 3.03 | A | sdk | Write plain-language errors | `src/errors/messages.ts` | Every error number has a message and next step | Medium | S-05 |
| 3.04 | A | sdk | Build the photo evidence adapter | `src/evidence/photo.ts` | Same file gives the same hash; wrong types are rejected | Medium | S-11 |
| 3.05 | A | sdk | Build and simulate transactions | `src/tx/build.ts` * | Returns an unsigned transaction; simulation errors are clear | High | S-09 |
| 3.06 | A | sdk | Submit and track transactions | `src/tx/track.ts` * | A timeout gives Unknown, then a lookup by hash; never resent | High | S-09 |
| 3.07 | A | sdk | Restore archived entries | `src/tx/restore.ts` * | Asks the user first, then restores and retries | High | S-10 |
| 3.08 | A | sdk | Check the contract code hash | `src/verify/code-hash.ts` * | Unknown hash fails | Medium | S-08 |
| 3.09 | A | sdk | Check the token against the known list | `src/verify/token.ts` * | Fake and wrong-network tokens fail | Medium | S-08 |
| 3.10 | A | sdk | Check that a payout account can receive the token | `src/verify/payout.ts` * | Missing and unauthorized trustlines are both caught | Medium | S-08 |
| 3.11 | B | sdk | Decode every contract event | `src/events/index.ts` | All events decode; unknown versions fail clearly | Medium | S-06 |
| 3.12 | B | sdk | Build the contract client: views | `src/client/views.ts` | Every view returns the SDK type | Medium | S-02 |
| 3.13 | B | sdk | Build the contract client: actions | `src/client/actions.ts` | Every action returns an unsigned transaction | High | S-02 |
| 3.14 | B | sdk | Mock treasury and budgets | `src/mock/treasury.ts` * | Accounting equations hold | Medium | S-04 |
| 3.15 | B | sdk | Mock members and rules | `src/mock/org.ts` * | Role and freeze errors match the contract numbers | Medium | S-04 |
| 3.16 | B | sdk | Mock orders | `src/mock/orders.ts` * | Every order state change works, from seeded state | High | S-04 |
| 3.17 | B | sdk | Mock deliveries and disputes | `src/mock/deliveries.ts` * | Every delivery state change works, from seeded state | High | S-04 |
| 3.18 | C | sdk | Run all scenarios on the mock | `test/scenarios.test.ts` | S01 to S15 pass from the shared file | Medium | S-04 |
| 3.19 | C | sdk | Compare the mock with the contract | `test/parity.test.ts` | Same balances, states and errors | High | S-12 |
| 3.20 | C | sdk | Combine the seller's reserve checks | `src/verify/index.ts` * | Each failed check is reported separately | Medium | S-08 |
| 3.21 | C | sdk | Run the full purchase in one command | `examples/full-loop.ts` | Testnet ends at 600, 0 and 400 | High | S-13 |
| 3.22 | C | sdk | Build the demo screen | `examples/demo-screen/` | Budget totals change through the loop | Medium | S-14 |
| 3.23 | C | sdk | Write the quick-start guide | `docs/quick-start.md` | Every command runs from a clean clone | Trivial | S-15 |

## Phase 4: Drips Wave

4 issues. **Issues cannot finish:** People must apply, approve contributors, review work and run the Wave (W-02 to W-07).

| ID | Batch | Repo | Issue | Owns | Done when | Complexity | Task |
|---|---|---|---|---|---|---|---|
| 4.01 | A | contracts | Write the Wave rules and points guide | `docs/wave/rules.md` | Current limits, points and dates, each with a source | Trivial | W-03 |
| 4.02 | A | contracts | Test clean-clone setup in a container | `scripts/clean-clone-test.sh` | Contracts and SDK set up and pass their checks on a fresh Linux image | Medium | W-02 |
| 4.03 | A | contracts | Write the triage and review guide | `docs/wave/reviewing.md` | Covers assignment, complexity, evidence and locked files | Medium | W-04 |
| 4.04 | C | contracts | Finish the README and demo video | `README.md` | Shows 8 of 10 accepted and the remainder returned | Medium | W-01 |

## Phase 5: API

23 issues. **Issues cannot finish:** The foundation, and a person running the restore drill (A-14). Blocked today by gate V-07.

| ID | Batch | Repo | Issue | Owns | Done when | Complexity | Task |
|---|---|---|---|---|---|---|---|
| 5.01 | B | api | Build wallet sign-in | `src/modules/auth/challenge.ts` * | Expired, reused and wrong-site challenges fail | High | A-03 |
| 5.02 | B | api | Build sessions and origin checks | `src/modules/auth/session.ts` * | HTTP-only cookie; expired and cross-site requests fail | High | A-03 |
| 5.03 | B | api | Build access rules | `src/plugins/access.ts` * | Every role and order party tested, including denials | High | A-04 |
| 5.04 | B | api | Register organizations | `src/modules/orgs/register.ts` | Unknown code hash is refused | Medium | A-05 |
| 5.05 | B | api | Store private order drafts | `src/modules/drafts/` | Hash matches the SDK vectors | Medium | A-06 |
| 5.06 | B | api | Accept and scan uploads | `src/modules/documents/upload.ts` | Wrong type, oversize and infected files are refused | High | A-07 |
| 5.07 | B | api | Issue short-lived document links | `src/modules/documents/links.ts` | Links expire within 5 minutes; access is logged; denial gives 404 | High | A-07 |
| 5.08 | B | api | Build the event reader | `src/indexer/reader.ts` * | A restart halfway loses and duplicates nothing | High | A-08 |
| 5.09 | B | api | Save budget and member events | `src/indexer/budgets.ts` * | Recorded events give the expected rows, even when repeated | Medium | A-08 |
| 5.10 | B | api | Save order, delivery and payment events | `src/indexer/orders.ts` * | Recorded events give the expected rows, even when repeated | High | A-08 |
| 5.11 | B | api | Rebuild tables from the contract | `src/indexer/rebuild.ts` * | Emptied chain tables return to matching balances; private data is untouched | High | A-09 |
| 5.12 | B | api | Serve organizations and budgets | `src/modules/orgs/read.ts` | Seeded data returned; outsiders denied | Medium | A-10 |
| 5.13 | B | api | Serve order lists and details | `src/modules/orders/read.ts` | Filters and paging work; sellers see only their orders | Medium | A-10 |
| 5.14 | B | api | Serve the order timeline | `src/modules/orders/timeline.ts` | Events in order with transaction links | Medium | A-10 |
| 5.15 | B | api | Serve tasks for the signed-in user | `src/modules/tasks/` | Correct list for each role | Medium | A-11 |
| 5.16 | B | api | Compare balances hourly and alert | `src/jobs/compare-balances.ts` | A planted mismatch triggers an alert | Medium | A-12 |
| 5.17 | B | api | Generate the API description | `openapi.json` | CI fails when it is out of date | Medium | A-13 |
| 5.18 | B | api | Script backup and restore | `scripts/restore-check.sh` | Restores a local copy and verifies hashes | Medium | A-14 |
| 5.19 | B | api | Filter private fields from logs | `src/plugins/logging.ts` | No private field appears in test logs | Medium | A-01 |
| 5.20 | B | api | Send email notifications (P1) | `src/jobs/notifications.ts` | Approvals, deliveries, deadlines and payments covered | Medium | A-15 |
| 5.21 | B | api | Export payments as CSV (P1) | `src/modules/exports/` | Totals match; formula injection is neutralized | Medium | A-16 |
| 5.22 | B | api | Add read-only auditor access (P1) | `src/modules/auditors/` | Auditor can view and cannot change anything | High | A-17 |
| 5.23 | C | api | Test the API against a local network | `test/integration/` | A full purchase appears correctly after a restart | High | A-08 |

## Phase 6: Web app

27 issues. **Issues cannot finish:** The foundation, and three non-technical people completing an order (U-17). Blocked today by gate V-07.

| ID | Batch | Repo | Issue | Owns | Done when | Complexity | Task |
|---|---|---|---|---|---|---|---|
| 6.01 | B | web | Build wallet connection and sign-in | `src/lib/wallet/` * | Switching account clears the session and data | High | U-02 |
| 6.02 | B | web | Build transaction progress | `src/lib/tx/` * | Every state shown, including Unknown | High | U-03 |
| 6.03 | B | web | Build money and date formatting | `src/lib/format/` | No number type for money; all edge cases tested | Trivial | U-05 |
| 6.04 | B | web | Build organization setup | `src/features/organization/setup/` | A new organization is configured on the mock | High | U-04 |
| 6.05 | B | web | Build people and roles settings | `src/features/organization/people/` | Warns about role conflicts and the last Admin | Medium | U-04 |
| 6.06 | B | web | Build rules and freeze settings | `src/features/organization/rules/` | Shows what freeze does and does not stop | Medium | U-04 |
| 6.07 | B | web | Build the budget page | `src/features/budgets/detail/` | All four totals shown; allocate and deallocate work | Medium | U-05 |
| 6.08 | B | web | Build deposits and withdrawals | `src/features/budgets/treasury/` | Withdrawal needs a second person | Medium | U-05 |
| 6.09 | B | web | Build the purchase request form | `src/features/orders/request/` | Warns on low budget and too few approvers | High | U-06 |
| 6.10 | B | web | Build the document uploader | `src/components/document-upload/` | Progress, errors and hash check work | Medium | U-06 |
| 6.11 | B | web | Build the order page and timeline | `src/features/orders/detail/` | Every order state shown from fixtures | Medium | U-07 |
| 6.12 | B | web | Build approve, reject and cancel | `src/features/orders/approval/` | Budget effect shown before signing | Medium | U-07 |
| 6.13 | B | web | Build the seller's reserve check | `src/features/orders/reserve-check/` | Any failed check blocks acknowledgement | High | U-08 |
| 6.14 | B | web | Build seller actions | `src/features/orders/seller-actions/` | Acknowledge, decline, payout and delivery work on the mock | High | U-08 |
| 6.15 | B | web | Build the receive goods screen | `src/features/deliveries/receive/` | Per-line quantities and photo work at 360 px | Medium | U-09 |
| 6.16 | B | web | Build the arbiter page | `src/features/disputes/arbiter/` | Values outside the allowed range cannot be sent | Medium | U-10 |
| 6.17 | B | web | Build the other ways out of a dispute | `src/features/disputes/exits/` | Escalate, raise and drop each show their effect | Medium | U-10 |
| 6.18 | B | web | Build close, extend and refund | `src/features/orders/closing/` | Each shows its effect first | Medium | U-11 |
| 6.19 | B | web | Build receiver and arbiter replacement | `src/features/orders/replace-people/` | Separation conflicts are explained | Medium | U-11 |
| 6.20 | B | web | Build the dashboard | `src/features/dashboard/` | Tasks and budget totals shown, with empty and error states | Medium | U-12 |
| 6.21 | B | web | Build the required notices | `src/components/notices/` | Every PRD section 6 rule has a tested notice | Trivial | U-13 |
| 6.22 | B | web | Build outage and stale-data handling | `src/components/service-status/` | Every row in flow section 12 tested | Medium | U-14 |
| 6.23 | B | web | Warn about split purchases (P1) | `src/features/orders/split-warning/` | Similar orders within 30 days are flagged | Medium | U-18 |
| 6.24 | C | web | Connect all screens to the real API and SDK | `src/app/` | No fixtures remain in routes | High | U-07 |
| 6.25 | C | web | Complete the accessibility and mobile pass | `e2e/accessibility.spec.ts` | Core flows meet WCAG 2.2 AA at 360 px | High | U-15 |
| 6.26 | C | web | Test the main purchase in a browser | `e2e/main-loop.spec.ts` | Ends at 600, 0 and 400 | High | U-16 |
| 6.27 | C | web | Test silence, dispute and refund in a browser | `e2e/disputes.spec.ts` | All three pass | High | U-16 |

## Phase 7: Harden

10 issues. **Issues cannot finish:** Outside audit, security test, legal approval and go or no-go (H-02, H-04, H-09, H-12). Audit fixes (H-03) cannot be counted until the audit is done.

| ID | Batch | Repo | Issue | Owns | Done when | Complexity | Task |
|---|---|---|---|---|---|---|---|
| 7.01 | A | contracts | Map every threat to a test or accepted risk | `docs/security/threat-map.md` | Every row in architecture section 8 is covered or flagged | Medium | H-01 |
| 7.02 | A | contracts | Write the guide for moving to a new contract | `docs/runbooks/move-contract.md` | Covers freeze, settle, move and seller notice | Medium | H-05 |
| 7.03 | A | contracts | Write the incident and lost-key plan | `docs/runbooks/incidents.md` | Steps for each alert and each role's lost key | Medium | H-06 |
| 7.04 | A | contracts | Script the dependency and license review | `scripts/dependency-review.sh` | Reports known warnings and licenses for all four repos | Medium | H-10 |
| 7.05 | A | contracts | Draft the terms and privacy notice | `docs/legal/draft-terms.md` | Every PRD section 6 rule included; marked for lawyer review | Medium | H-09 |
| 7.06 | C | contracts | Prepare the audit package | `docs/security/audit-package.md` | Scope, hash, rules, known limits and test results | Medium | H-02 |
| 7.07 | C | contracts | Script the contract move drill | `scripts/move-drill.sh` | Freeze, settle and move pass on testnet | High | H-05 |
| 7.08 | C | api | Add monitoring and test every alert | `src/jobs/monitoring.ts` | Mismatch, lag, outage and failed job each trigger an alert | Medium | H-07 |
| 7.09 | C | web | Measure time to appear in the app | `e2e/freshness.spec.ts` | 95% of changes appear within 15 seconds | Medium | H-08 |
| 7.10 | C | web | Enforce pilot balance caps | `src/features/budgets/caps/` | Deposits above the cap are blocked and explained | Medium | H-11 |

## Phase 8: Pilot

3 issues. **Issues cannot finish:** Everything that uses real money or real organizations (L-01 to L-05). AI is not allowed to deploy to mainnet.

| ID | Batch | Repo | Issue | Owns | Done when | Complexity | Task |
|---|---|---|---|---|---|---|---|
| 8.01 | C | contracts | Write the mainnet release checklist | `docs/runbooks/mainnet-release.md` | Each step has an owner, a check and a way back | Medium | L-01 |
| 8.02 | C | web | Write the organization onboarding guide | `docs/onboarding.md` | Covers multisig Admin, roles and arbiter | Medium | L-02 |
| 8.03 | C | contracts | Script the pilot results report | `scripts/pilot-report.py` | Dispute rate and mismatches calculated from sample data | Medium | L-04 |
