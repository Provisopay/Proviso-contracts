# Threat map

Task H-01. Maps every threat in `docs/ARCHITECTURE.md` section 8 to the control that stops it, where that control runs, and the test or roadmap task that proves it. Adds threats from architecture section 12, `docs/FLOW.md` section 12, `docs/PRD.md` section 12 and a few that no document listed.

This file does not accept any risk. The owner does that, and records it in `docs/Decision.md`.

## How to read this

- **Where:** contract, SDK, API, web or process. A control that runs only in the web app can be skipped by anyone who calls the SDK or the contract directly.
- **Proof:** a test file in this repo, or a roadmap task ID. A roadmap ID means the test is planned, not written. Every contract test file listed exists today as a placeholder that fails if run.
- **Gap:** a threat whose control has no test in any file and no roadmap task whose "Done when" would prove it.

Test files cited: `contracts/org/tests/attacks.rs` (C-18), `contracts/org/tests/invariants.rs` (C-17), `contracts/org/tests/scenarios.rs` (C-16), `contracts/org/tests/limits.rs` (C-02) and `contracts/org/tests/scaffold.rs`.

## 1. Gaps: threats with no planned test

These come first because an auditor will ask for them. Each points to its row in the tables below.

| Gap | Threat | What is missing | Suggested home |
|---|---|---|---|
| G-01 | T-02 | No test that `set_config` after submission leaves an open order's tiers, windows and total unchanged | New case in C-09 or C-18 |
| G-02 | T-03 | No test that a hostile Admin, even after adding its own Finance member and deallocating, cannot reach reserved funds. C-17 may hit this by chance, not by design | New case in C-18 |
| G-03 | T-06 | The split-purchase warning is U-18, a P1 task. Readiness can reach 100% with no control at all | Owner decides: make U-18 required, or accept |
| G-04 | T-14 | No task builds or tests the warning when a new member is already the seller or arbiter of an open order (architecture 12.2) | New task under U-04 |
| G-05 | T-10 | Section 8 names encrypted storage. No roadmap "Done when" mentions encryption at rest for the database or files | Add to A-02 or A-07 |
| G-06 | T-11 | Section 8 names two reviews on money code. P-10 evidence confirms branch protection and CODEOWNERS, not a two-review rule | Owner confirms the setting; add to P-10 evidence |
| G-07 | T-17 | No task chooses or tests an archive-capable history provider for when the RPC event window is missed | New task under A-09 |
| G-08 | T-20 | If the token issuer claws back funds, the token balance falls below `custody`. `reconcile()` credits surplus only. No design, no test | Owner decides the behaviour; then C-07 |
| G-09 | T-28 | No task proves the server can end a session. U-02 clears the client side only | Add to A-03 |
| G-10 | T-30 | `docs/Constraints.md` section 6 requires a banned-package and lockfile check in CI. No roadmap task creates it. H-10 is a one-time review | Add to C-01, S-01, A-01, U-01 |
| G-11 | T-29 | Rule A6 (no private data in logs, URLs or errors) has no test. H-04 might find a breach, but nothing checks for it on purpose | Add to A-07 or H-04 |
| G-12 | T-31 | A cloned website can make a seller sign a real `set_payout` to the attacker, or an Admin sign `set_member`. No control beyond what the wallet displays | Owner accepts, or adds a wallet-display check to U-11 |
| G-13 | T-32 | A lying RPC provider can show a false confirmation or a false balance. Rereading the contract uses the same provider | Owner accepts, or adds a second provider to H-07 |
| G-14 | T-33 | H-11 balance caps run only in the web app. A deposit through the SDK or the CLI skips them. No test of the bypass | Accept, and say so in H-11 |
| G-15 | T-13 | Architecture 6.5 says sellers must see the "no timeout, money can stay locked" limit before acknowledging. PRD section 6 does not list that rule, so U-13 will not show it | Docs disagree. Add the rule to PRD section 6, then U-13 covers it |
| G-16 | T-15 | Architecture 12.2 says the SDK verifies the metadata hash when the API shows different terms. U-08 proves it for the seller. No "Done when" says an approver's screen verifies it before signing | Add to U-07 |
| G-17 | T-04 | If every Admin key is lost, unallocated funds can never be withdrawn and members can never change. H-06 is a plan, not a test | Accept, and cover in H-06 and L-02 |
| G-18 | T-08 | One person holding several addresses defeats role separation. Architecture 5.2 says organizations manage this themselves. No control, no test | Accept |

## 2. Threats from architecture section 8

Every row of section 8 appears here, in the same order.

| ID | Threat | Control | Where | Proof | What remains |
|---|---|---|---|---|---|
| T-01 | Buyer drains a seller's reserve | Reserved funds leave only through `pay_accepted()` to the payout address or back to the same budget. No other function touches them. Freeze never blocks settlement | Contract | `contracts/org/tests/invariants.rs` `accounting_always_balances` (C-17); `contracts/org/tests/attacks.rs` `double_payment` (C-18); C-14; C-15 | Token issuer action, see T-20. Gap G-02 for a hostile Admin |
| T-02 | Buyer changes the rules mid-order | No upgrade function. Tiers, windows, total and approvals needed are copied into the order at submission. `set_config` affects new orders only | Contract | C-03 freezes the interface with no upgrade function; C-09; H-02 audit | **Gap G-01.** Only deadline (later), payout, receiver and arbiter may change |
| T-03 | Admin key stolen | Withdrawal needs a Finance request and approval by a different Admin. The last Admin cannot be removed. Multisig Admin is the organization's job | Contract, process | C-06; C-07 (two different people to withdraw); H-06 plan; L-02 confirms multisig per organization | A stolen Admin key can add its own Finance member and drain unallocated funds. Deallocation extends that to available budgets. Reserves stay safe, but see gap G-02 |
| T-04 | Fake organization contract | Code hash check before the seller acknowledges, before the API registers an organization, and a repeatable build so the hash can be published | SDK, API, web, process | S-08 (wrong hash caught); A-05 (unknown hash refused); U-08 (warning blocks acknowledgement); C-20 (same hash on two machines); L-01 | A copied website with a wrong hash list. See T-31 and gap G-17 |
| T-05 | Seller blocks closing with fake deliveries | No delivery after the deadline. If nothing is escalated, the buyer can always close after the deadline | Contract | `contracts/org/tests/attacks.rs` `endless_deliveries`; `contracts/org/tests/invariants.rs` `buyer_can_close_when_nothing_is_escalated`; `contracts/org/tests/scenarios.rs` `s15_fake_delivery_after_the_deadline_refused_then_closed`; C-11 | Escalation with a silent arbiter, see T-13 |
| T-06 | Purchase split to dodge an approval tier | App warns on similar orders to one seller within 30 days | Web only | U-18, a P1 task | **Gap G-03.** Not blocked on-chain. Skipped by anyone using the SDK directly |
| T-07 | Fake token | One token per organization, fixed at deployment. The seller's page checks it against a known list and blocks acknowledgement. The warning may not be hidden (rule A9) | Contract, SDK, web | S-08 (unknown token caught); U-08; U-13 | A seller who ignores the warning. The buyer chose the token, so the check protects sellers only |
| T-08 | Receiver colludes with seller | Requester, approvers and receiver must differ. Checks run again at approval, reassignment and review. Evidence and review hashes are recorded | Contract, process | C-06 (every forbidden overlap has a failing test); `contracts/org/tests/attacks.rs` `stale_role`; `contracts/org/tests/scenarios.rs` `s14_requester_tries_to_approve_own_order`; C-13 | Real collusion. Refunds are voluntary. **Gap G-18** for one person with several addresses |
| T-09 | Biased arbiter | Seller sees the arbiter before acknowledging. A replacement needs both Admin proposal and seller acceptance of the same address. The ruling is bounded: already accepted <= final <= claimed | Contract, web | C-12 (payment stays between accepted and claimed); `contracts/org/tests/attacks.rs` `swapped_arbiter_proposal`; C-13; `contracts/org/tests/scenarios.rs` `s05_8_accepted_contested_arbiter_decides_9_then_closed`; U-08 | Bias within those bounds |
| T-10 | Database breach | Encrypted storage, document links that expire within 5 minutes, access logged, on-chain membership rechecked before a link, names kept out of chain-derived tables, minimal personal data | API, process | A-07; A-14 (restore and verify hashes); H-04 | Leaked descriptions and names. **Gap G-05** for encryption at rest |
| T-11 | Malicious contribution | Protected `main`, CODEOWNERS on locked paths, required `check` and `roadmap` workflows, secret scanning, maintainer-only money code, two reviews | Process | P-10; `docs/Constraints.md` section 6; SECURITY.md for reports | Reviewer error. **Gap G-06** for the two-review rule. W-07 reviews whether review capacity held |

## 3. Threats from architecture section 12 and PRD section 12

| ID | Threat | Control | Where | Proof | What remains |
|---|---|---|---|---|---|
| T-12 | A bug in a contract that cannot be upgraded (12.1 #3, PRD 12) | Small contract, randomized tests, audit, capped pilot. Way out: freeze, settle every open order, withdraw, move | Contract, process | C-15 (every settlement action works while frozen); C-17; H-02; H-03; H-05 (move practiced on testnet); H-11 | A bug inside the settlement path itself cannot be escaped by freezing. That money may be stuck for good |
| T-13 | Arbiter vanishes while an item is contested (12.1 #5, PRD 12) | Three ways out: Admin proposes and seller accepts a new arbiter; Admin pays with `raise_acceptance`; seller drops or closes. No timeout, on purpose (D-006) | Contract, web | C-12; C-13; `contracts/org/tests/attacks.rs` `swapped_arbiter_proposal`; U-10 (every way out is available) | If both sides refuse all three, the contested money stays locked. **Gap G-15:** the seller is not told this before acknowledging |
| T-14 | A new member is already the seller or arbiter of an open order (12.2) | App warns. The contract cannot search orders cheaply. Separation is still rechecked at each step, so the member cannot review or approve that order | Contract, web | C-06 for the recheck | **Gap G-04** for the warning |
| T-15 | API shows different terms from those on-chain (12.2) | Salted SHA-256 fingerprint on-chain. The SDK recalculates it before submission and the seller's page checks it before acknowledgement. The number of descriptions must equal the number of lines | SDK, API, web | S-07 (shared test vectors); A-06 (hash matches the SDK); U-08 | **Gap G-16** for approvers |
| T-16 | API database is lost (12.1 #7, FLOW 12) | Money lives on-chain. Chain tables rebuild from the contract. Private details restore from backup | API, process | A-09 (emptied chain tables restored to matching balances); A-14 (restore drill) | Descriptions are gone if the backup fails. Hashes on-chain can verify them, not recreate them |
| T-17 | Event history expires while the indexer is down (12.1 #8) | Alert when lag passes 5 minutes. Mark affected organizations stale, rebuild current state from contract views, fetch missing history from an archive provider | API, process | A-08 (restart halfway loses and duplicates nothing); A-09; H-07 (lag alert tested) | **Gap G-07** for the archive provider |
| T-18 | Seller's payout account cannot receive the token (12.1 #9) | Transfer and state change are one transaction, so a failed transfer changes nothing. The SDK checks the trustline before acknowledgement and review. Seller can call `set_payout` | Contract, SDK | `contracts/org/tests/attacks.rs` `missing_trustline`; `contracts/org/tests/scenarios.rs` `s12_payout_cannot_receive_usdc_then_fixed_10_accepted`; S-08 (missing trustline caught) | None known |
| T-19 | An order with 10 lines exceeds network limits, so it cannot be completed (12.1 #6) | Measure early and lower the line limit if needed. Archived entries can be restored | Contract, SDK | `contracts/org/tests/limits.rs` `ten_lines_five_approvals_fit` (C-02); C-19 (expired order restored and completed); S-10 | Cost of restoration is unmeasured until C-19 |
| T-20 | Token issuer freezes the contract, the payout account or claws back funds (PRD section 6) | None possible. Proviso cannot override the issuer. A failed transfer reverts the whole call, so state stays consistent. The notice is shown in the app | Contract, web | `contracts/org/tests/attacks.rs` `missing_trustline` covers the revert; U-13 shows the notice | A frozen contract account stops every payment, release to budget and withdrawal until the issuer acts. **Gap G-08** for clawback |
| T-21 | Goods fail after payment, or the receiver accepts too many (12.2) | `refund` by the seller, capped at what was paid. It returns money to the same budget | Contract | C-14 (refunds cannot exceed payments); `contracts/org/tests/scenarios.rs` `s13_all_accepted_then_100_refunded` | Refunds are voluntary. Nobody can force one |

## 4. Threats from FLOW section 12: what fails when a part is down

| ID | Failure | Control | Where | Proof | What remains |
|---|---|---|---|---|---|
| T-22 | API down | Contract reads and actions still work through the SDK. The app warns before signing that descriptions cannot be verified | SDK, web | U-14 (every row in FLOW section 12 tested); PRD section 8 independence | Names, documents, lists and notifications are unavailable |
| T-23 | Indexer behind, so lists and balances are stale | Balances, order status and allowed actions come from the contract through the SDK, not the API. Lists show "updating". The seller's reserve check never uses API data (rule A2). Hourly comparison alerts on mismatch | SDK, API, web | U-08; U-14; A-12 (planted mismatch triggers an alert); H-07; H-08 (95% within 15 seconds) | A stale list can tempt a requester to submit an order the budget cannot cover. The final approval then fails with `InsufficientBudget`, so no money moves |
| T-24 | RPC down | Private data already stored still shows. No money action is attempted | Web | U-14 | No money actions until RPC returns. See T-32 for a lying RPC |
| T-25 | Files down | Everything except documents | Web | U-14 | Proof cannot be viewed or uploaded, so a review may wait |
| T-26 | Wallet locked | Viewing only | Web | U-14 | No signing |
| T-27 | Database lost | See T-16 | API | A-09; A-14 | See T-16 |

## 5. Added threats not listed in any document

| ID | Threat | Control | Where | Proof | What remains |
|---|---|---|---|---|---|
| T-28 | Stolen session cookie | Cookie is HTTP-only and same-site, with an origin check on writes. Sessions are short-lived. A session never authorizes a contract action; each needs a wallet signature. Membership is rechecked on-chain before a document link. Switching accounts clears the session and cached data | API, web | A-03 (expired, reused and wrong-site challenges fail); A-04 (each role and order party tested, including denied cases); A-07; U-02; H-04 | Private data is readable for the rest of the session. **Gap G-09** for ending a session from the server |
| T-29 | Stolen API sign-in (SEP-10) key | The key signs challenges only. Its account holds no funds and no contract role. The web app checks the challenge is for our site. If it leaks: replace it and end all sessions | API, web, process | A-03; H-06 (incident plan practiced); `docs/Decision.md` D-017 | Money is safe. An attacker can produce genuine-looking challenges for a phishing site until the key is replaced. **Gap G-11** for private data in logs applies to the same incident |
| T-30 | Malicious or compromised package near the signing step (wallet kit, Stellar SDK, `proviso-sdk` itself) | Exact pinned versions with a committed lockfile. Adding a dependency is locked. The wallet package sits behind `src/lib/wallet`, a locked path. The transaction is simulated and its effect shown before the wallet asks for a signature. No server key can move money, so the blast radius is one user's signature | Process, web, SDK | H-10 (no unresolved serious warning); U-19; `docs/Constraints.md` section 2; U-07 and U-11 (effect shown before signing) | **Gap G-10** for a CI check. A bad version pinned on purpose or by mistake, or a compromised wallet extension, can still present one transaction and sign another |
| T-31 | Cloned website drives a real signature, such as `set_payout` to the attacker or `set_member` adding the attacker | None on-chain. A real signature on a real call is valid. The wallet shows the call and its arguments | Process, wallet | None | **Gap G-12** |
| T-32 | Lying or compromised RPC provider | Rereading the contract after confirmation (rule A4) goes through the same provider. Unknown results are looked up by hash and never resent (rule A5) | SDK | S-09 (unknown results looked up and never resent); U-03 (Unknown state shown) | **Gap G-13.** A false confirmation can make the app show a payment that did not happen |
| T-33 | Deposit above the pilot balance cap | Cap enforced in the web app only. The contract has no cap, on purpose | Web only | H-11 (deposits above the cap blocked in the app) | **Gap G-14.** A deposit through the SDK or CLI skips the cap |
| T-34 | Same approver counted twice, or a removed approver still counted | Each approver counts once. On the final approval, only approvers who still hold the role are recounted | Contract | `contracts/org/tests/attacks.rs` `double_approval`; `contracts/org/tests/attacks.rs` `stale_role`; C-09 | None known |
| T-35 | Amount overflow or float rounding | Checked `i128` arithmetic. Overflow fails the call. JSON amounts are strings | Contract, SDK | `contracts/org/tests/attacks.rs` `amount_overflow`; S-03 (text and `bigint` convert with no rounding) | None known |
| T-36 | Contract set as its own payout or withdrawal address, trapping funds | Payout, withdrawal and deposit `from` cannot be the org contract | Contract | `contracts/org/tests/attacks.rs` `contract_pays_itself`; C-10 | None known |
| T-37 | Seller claims more than ordered, or claims again for paid items | `claimed[i] <= quantity[i] - accepted_so_far[i]`. Payment is only for newly accepted items through `pay_accepted()` | Contract | C-11 (8 of 10 pays exactly 400); `contracts/org/tests/attacks.rs` `double_payment`; `contracts/org/tests/scenarios.rs` `s03_two_deliveries_4_then_6` | None known |
| T-38 | Admin freezes the contract to trap a seller | Freeze blocks only deposits, allocations, submissions and approvals. Every settlement action still works. There is no pause on settlement (rule C2) | Contract | C-15 | None known |
| T-39 | Admin who requested an order pays itself with `raise_acceptance`, or reassigns a friendly receiver | An Admin who requested the order cannot use `raise_acceptance` on it. `reassign_receiver` reruns separation rules. A hostile receiver's rejection can be escalated to the arbiter | Contract | C-06; C-12; C-13 | A friendly receiver can still reject, then the arbiter decides within bounds |
| T-40 | Finance closes while a delivery is unresolved, or before the deadline | `close_po` requires the deadline to have passed and nothing unresolved | Contract | C-14; `contracts/org/tests/scenarios.rs` `s02_8_of_10_accepted_then_closed_after_the_deadline` | None known |
| T-41 | Approval lands after the approval window, or the seller acknowledges after the deadline | Pending orders past `approval_expires_at` cannot be approved. Late acknowledgement fails. Cancel releases the reserve | Contract | C-09; C-10 (late acknowledgement fails); `contracts/org/tests/scenarios.rs` `s09_seller_declines` | None known |
| T-42 | Payment on silence | Silence leads to escalation, never to payment (D-005). Arbiter decides each line | Contract | `contracts/org/tests/scenarios.rs` `s06_receiver_silent_escalated_arbiter_decides_10`; `contracts/org/tests/invariants.rs` `buyer_can_close_when_nothing_is_escalated` | None known |
| T-43 | Money state lost through temporary storage or expired entries | Money state is persistent, never temporary (rule C3). Lifetimes extend on write. The SDK restores archived entries | Contract, SDK | C-05 (entry lifetime tests); C-19; S-10 | None known |
| T-44 | Indexer writes duplicates or loses events on restart | Events, derived rows and cursor commit in one transaction. Duplicates are ignored by event ID. Only the indexer writes chain-derived tables (rule A3) | API | A-08 | None known |
| T-45 | Seller or arbiter reads another organization's orders | Access is decided by indexed roles and order parties. Sellers and arbiters see only their own orders. Missing documents answer 404 without confirming they exist | API | A-04; A-07; A-17 for auditor read-only access | None known |
| T-46 | Private data lands on-chain | Only salted SHA-256 hashes go on-chain (rule C7). Names and descriptions stay in private tables (D-022) | Contract, SDK, API | S-07; A-02 | Amounts and wallet addresses are public by design. U-13 shows that notice |
| T-47 | Malware uploaded as evidence | Uploads are scanned and limited by type and size | API | A-07 | A scanner miss |
| T-48 | Wrong code deployed to mainnet | Repeatable build, published hash, `deployments/mainnet.json` forbidden to AI, human go or no-go | Process | C-20; C-21; H-12; L-01 (release hash matches the audited code) | Human error at deployment |
| T-49 | The scaffold contract is deployed by mistake | The constructor fails with error 255 | Contract | `contracts/org/tests/scaffold.rs` `scaffold_cannot_be_deployed` (passes today) | Replaced in C-05 |

## 6. Controls that exist only in the web app

These protect people who use the app. Anyone who calls the SDK or the contract directly skips them. None of them guards money on its own, because the contract never depends on them.

| Control | Task | Tested | If skipped |
|---|---|---|---|
| Split-purchase warning within 30 days | U-18 (P1) | No, gap G-03 | Tier dodged. Not a contract loss |
| Too few eligible approvers, low budget | U-06 | Yes | Order stays Pending. No money moves |
| New member is an open order's seller or arbiter | None | No, gap G-04 | Contract still rechecks separation at each step |
| Unknown-token and unverified-contract warning blocks acknowledgement | U-08 | Yes | Seller may trust a fake contract or token |
| Required notices from PRD section 6 | U-13 | Yes | User is not told about public amounts, irreversible payments, lost keys, Admin power, issuer freeze. The no-timeout limit is missing, gap G-15 |
| Effect shown before signing | U-07, U-11 | Yes | User signs without seeing the budget effect |
| Warn before signing when the API is down | U-14 | Yes | User signs unverified terms |
| Account switch clears session and cached data | U-02 | Yes | One account's data shown under another |
| Unknown transaction shown as Unknown, never resent | U-03, S-09 | Yes | Double submission. The contract still rejects a second payment for the same items |
| Balance cap per organization | H-11 | Yes, but bypass untested, gap G-14 | Organization exceeds the pilot cap |

## 7. Risks the owner must accept

This list does not accept anything. Each item needs an entry in `docs/Decision.md` by the owner before H-12.

| # | Risk | Rows | Why no control exists |
|---|---|---|---|
| R-01 | A stolen or hostile Admin key can drain unallocated funds, and available budgets through deallocation | T-03 | Admin must be able to manage money. Reserved funds are protected. Multisig is the organization's job |
| R-02 | If every Admin key is lost, unallocated funds can never be withdrawn | T-03, G-17 | No admin override or recovery function, by rule C1 |
| R-03 | Contested money stays locked for good if the arbiter is silent and both sides refuse every way out | T-13 | A timeout would reward a fake arbiter or pay for unconfirmed goods (D-006) |
| R-04 | The token issuer can freeze the contract or claw back funds, stopping every payment and release | T-20, G-08 | USDC is issuer-controlled. Proviso cannot override it |
| R-05 | Real collusion between receiver and seller, or one person behind several addresses | T-08, G-18 | Addresses do not prove people. Evidence hashes help after the fact only |
| R-06 | A biased arbiter within the accepted-to-claimed bounds | T-09 | Sellers accept the arbiter. Bounds limit the loss |
| R-07 | Refunds are voluntary. Goods that fail after payment may never be refunded | T-21 | Payments cannot be reversed by the contract |
| R-08 | A phishing site can obtain a real signature on `set_payout` or `set_member` | T-31, G-12 | A genuine signature on a genuine call is valid. Only the wallet display stands in the way |
| R-09 | A lying RPC provider can show a false confirmation or balance | T-32, G-13 | The app has one source of chain data |
| R-10 | Purchase splitting and balance caps are enforced only in the app | T-06, T-33, G-03, G-14 | On-chain enforcement was cut from v1 scope |
| R-11 | A bug in the settlement path cannot be escaped by freezing. Money may be stuck until settled or lost | T-12 | No upgrades (D-002). Audit, small code and a capped pilot reduce the odds |
| R-12 | A compromised wallet extension or pinned package can sign something other than what was shown | T-30 | No server key exists to protect. Review and pinning reduce the odds |
| R-13 | Amounts and wallet addresses are public | T-46 | Stellar is a public ledger (D-018) |
| R-14 | Reviewer error on money code | T-11 | Process control only. The audit (H-02) is the second line |
| R-15 | Descriptions lost if the database and its backup both fail | T-16 | The chain holds hashes, not content |

## 8. Where the documents disagree

Found while writing this map. Not fixed here, because this task changes one file.

1. Architecture 6.5 says sellers must see the no-timeout limit before acknowledging. PRD section 6 does not list it, so U-13 will not show it (G-15).
2. Architecture section 8 names encrypted storage and two reviews. No roadmap "Done when" proves either (G-05, G-06).
3. `docs/Constraints.md` section 6 requires a banned-package check in CI. No roadmap task creates it (G-10).
4. Architecture 5.5 says `reconcile()` credits surplus. Nothing defines what happens when the token balance is below `custody` (G-08).

## Sources

`docs/ARCHITECTURE.md` sections 5.2, 5.5 to 5.9, 6, 7.4, 7.5, 8, 9, 10, 12. `docs/FLOW.md` sections 3, 6, 9, 11, 12. `docs/PRD.md` sections 6, 8, 12. `docs/Constraints.md`. `docs/Decision.md` D-002, D-005, D-006, D-017, D-018, D-022. `ROADMAP.md`. `SECURITY.md`.
