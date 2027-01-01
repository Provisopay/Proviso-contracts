# Proviso: Product Requirements

| | |
|---|---|
| Status | Draft v2 |
| Date | 2027-01-01 |
| Name | "Proviso" is a working name. Domain, GitHub and trademark not checked |
| Related | `ARCHITECTURE.md` (full design), `ARCHITECTURE_ESSENTIALS.md` (quick reference) |

Items marked **[ASSUMPTION]** are defaults chosen to keep the spec moving. Confirm or change them in section 13.

## 1. What we are building

Proviso is a purchasing and budgeting tool on Stellar. An organization puts money into department budgets. An approved purchase order reserves money from one budget. The seller is paid directly from that reserve, only for what was accepted. Anything unspent goes back to the same budget.

**One-line pitch:** approved purchases reserve the budget, sellers are paid only for accepted goods, and the remainder returns automatically.

### The loop that must work

1. A department has a budget of 1,000 USDC.
2. Someone requests 10 items at 50 USDC each.
3. Two approvers approve. 500 USDC is reserved; 500 stays available.
4. The seller checks that the money is reserved, then agrees to supply.
5. The seller delivers. The receiver accepts 8 of 10.
6. The seller is paid 400 USDC immediately.
7. The order is closed short. 100 USDC returns to the budget.
8. The budget now shows 600 available, 0 reserved, 400 spent.

If a feature does not support this loop, it is not in version 1.

## 2. The problem

| Who | Today |
|---|---|
| Organization | Budgets live in spreadsheets, so money is promised twice. Payments go out before goods are checked. |
| Seller | Delivers first, then chases payment. Cannot tell if the buyer has the money. |
| Funder or auditor | Has to reconstruct who approved what from emails and bank statements. |

Existing Stellar projects cover parts of this. Based on public pages and listings reviewed on 2027-01-01, we found none that closes the full loop:

- Treasury tools handle budgets and approvals, but not delivery.
- Escrow tools hold and release money, but not department budgets.
- ProcureSettle pays by accepted quantity, but has no budgets or multi-person approval.

This gap is narrow. Others could close it.

## 3. Who it is for

**Primary customer [ASSUMPTION]:** NGOs and grant-funded organizations with 5 to 100 staff that already hold, or can hold, USDC on Stellar. They must prove to funders how money was spent, which makes the audit trail worth paying attention to.

**Not for v1:** governments (tender law), large enterprises (ERP integration), individual shoppers.

### Users

| User | Needs to |
|---|---|
| **Admin** | Set up the organization, people and rules |
| **Finance** | Add money, split it into budgets, close orders |
| **Requester** | Ask for a purchase and track it |
| **Approver** | See the cost and budget effect, then approve or reject |
| **Receiver** | Record what actually arrived |
| **Seller** | See that money is reserved, submit deliveries, get paid |
| **Arbiter** | Decide contested quantities |
| **Auditor** (read-only) | Trace every payment to its approvals and delivery |

## 4. Goals and non-goals

### Goals

- G1. A department can never commit more than its budget.
- G2. No seller is paid without accepted goods or a decision by the arbiter or the buyer's Admin.
- G3. A seller can verify the reserve before doing any work.
- G4. Neither side can trap the other's money by going silent. One known exception: a silent arbiter with no agreed replacement.
- G5. Every payment can be traced to its request, approvals and receipt.

### Non-goals for v1

- Holding keys or money on a user's behalf
- Converting between USDC and local currency
- Tenders, bidding, supplier discovery or catalogs
- Loans, invoice financing, yield on idle funds
- More than one currency per organization
- Recurring orders, deposits or prepayment to sellers
- Proving physically that goods arrived. We record who said so.
- Mobile apps (the website must work on a phone)

## 5. Functional requirements

P0 = required for first release. P1 = soon after. P2 = later.

### Organization and people

| ID | Requirement | Priority |
|---|---|---|
| ORG-1 | Create an organization with its own on-chain contract and one settlement token | P0 |
| ORG-2 | Add and remove members and assign roles | P0 |
| ORG-3 | Set approval tiers: purchase amount up to X needs N approvals | P0 |
| ORG-4 | Set inspection and contest windows, each from 1 to 30 days | P0 |
| ORG-5 | Limit requesters and approvers to chosen departments | P1 |

### Budgets

| ID | Requirement | Priority |
|---|---|---|
| BUD-1 | Deposit funds into the organization's unallocated balance | P0 |
| BUD-2 | Create department budgets and move money in or out of them | P0 |
| BUD-3 | Show allocated, available, reserved and spent for each budget | P0 |
| BUD-4 | Withdraw unallocated money only with Finance and Admin, as two different people | P0 |
| BUD-5 | Reserved money cannot be withdrawn or moved | P0 |
| BUD-6 | Budget periods with year-end close | P2 |

### Purchase orders

| ID | Requirement | Priority |
|---|---|---|
| PO-1 | Create an order: budget, seller, receiver, arbiter, deadline, 1 to 10 lines with whole quantities and unit prices | P0 |
| PO-2 | Attach private documents such as quotes, with only a fingerprint stored on-chain | P0 |
| PO-3 | Warn at request time if the budget looks too small | P0 |
| PO-4 | Requester cannot approve their own order; each approver counts once | P0 |
| PO-5 | The final approval reserves the full amount, or fails with no changes if the budget is short | P0 |
| PO-6 | Seller sees the reserve, terms, windows and arbiter before acknowledging | P0 |
| PO-7 | Buyer may cancel freely before the seller acknowledges | P0 |
| PO-8 | After acknowledgement, the buyer cannot end the order before the deadline. Only the seller can | P0 |
| PO-9 | After the deadline, Finance can close the order if no delivery is unresolved | P0 |
| PO-10 | Seller can end the order at any time, giving up undelivered items | P0 |
| PO-11 | Finance can extend the deadline. Deliveries after the deadline are refused | P0 |
| PO-13 | Warn when similar orders to one seller within 30 days may be avoiding an approval tier | P1 |
| PO-12 | Order terms cannot be edited after submission. Cancel and re-request instead | P0 |

### Delivery and payment

| ID | Requirement | Priority |
|---|---|---|
| DEL-1 | Seller submits delivered quantities with evidence | P0 |
| DEL-2 | Receiver accepts all, some or none, per line | P0 |
| DEL-3 | Accepted items are paid in the same transaction | P0 |
| DEL-4 | Multiple partial deliveries, one unresolved at a time | P0 |
| DEL-5 | Receiver must not be the requester or an approver of that order | P0 |
| DEL-6 | If the receiver is silent past the inspection window, the seller can escalate. **Silence never triggers automatic payment** | P0 |
| DEL-7 | If the seller disagrees with rejected items, they can escalate within the contest window | P0 |
| DEL-8 | Photo evidence at launch; signed note and QR can be added later without contract changes | P0 photo, P1 others |
| DEL-9 | Admin can replace an unavailable receiver under the same separation rules | P0 |

### Disputes

| ID | Requirement | Priority |
|---|---|---|
| DIS-1 | Arbiter sets a final quantity between what was accepted and what was claimed | P0 |
| DIS-2 | Arbiter can only direct money to the seller or leave it in the order | P0 |
| DIS-3 | Admin can pay more of a contested claim; the seller can drop a dispute; both can agree a new arbiter | P0 |
| DIS-4 | Seller can refund money to the same budget, including after the order closes | P0 |

### Visibility

| ID | Requirement | Priority |
|---|---|---|
| VIS-1 | Dashboard of work waiting for the signed-in user | P0 |
| VIS-2 | Full timeline per order with links to on-chain transactions | P0 |
| VIS-3 | Email notification for approvals, deliveries, deadlines and payments | P1 |
| VIS-4 | CSV export of payments and budgets | P1 |
| VIS-5 | QuickBooks, Xero and other accounting formats | P2 |
| VIS-6 | Read-only auditor access to private documents | P1 |

## 6. Rules users must understand

These must be stated in the interface, not hidden in docs.

- **Amounts and wallet addresses are public.** Names, item descriptions and documents are not put on-chain.
- **Payments cannot be reversed.** A seller can choose to refund, but nobody can force it.
- **Proviso cannot recover lost keys or move anyone's money.**
- **The Admin account is powerful.** It should require several signatures.
- **A USDC issuer can freeze an account or contract.** We cannot override that.

## 7. Key screens

1. Dashboard: tasks waiting for me, budget totals
2. Budget detail: available, reserved, spent, linked orders
3. New request: lines, seller, documents, budget effect
4. Order detail: status, timeline, approvals, deliveries, actions allowed for this user
5. Seller view: "Is the money reserved?" answered at the top, then terms and actions
6. Receive goods: phone-friendly, quantity per line
7. Arbiter view: claim, evidence, decision per line
8. Settings: people, roles, tiers, windows

## 8. Non-functional requirements

| Area | Requirement |
|---|---|
| Correctness | Budget and custody invariants hold under randomized testing of every contract action |
| Independence | If our API is offline, users can still complete contract actions through the SDK |
| Freshness | Confirmed on-chain changes appear in the app within 15 seconds at the 95th percentile |
| Privacy | No personal data, descriptions or document links on-chain |
| Accessibility | WCAG 2.2 AA for core flows |
| Mobile | Receiving and approving work at 360 px width |
| Security | Independent audit before any mainnet release |

## 9. Success measures

Targets are starting points to test, not forecasts.

**Testnet**
- The full loop in section 1 runs from the SDK with one command.
- 5 organizations interviewed, and at least 3 complete a trial purchase.

**First mainnet pilot**
- 3 organizations complete 10 real orders each.
- At least 80% of orders close without a dispute.
- Zero accounting mismatches between contract and token balance.

**Stop signal:** if fewer than 2 of 10 interviewed organizations would hold purchasing funds in USDC, pause the build and revisit the customer or funding method.

## 10. Release plan

Tasks, status and dependencies are in `ROADMAP.md`. Update it with every contribution.

| Milestone | Scope | Done when |
|---|---|---|
| **M0 Validate** | 10 customer interviews | Stop signal not triggered |
| **M1 Core** | `proviso-contracts`, `proviso-sdk`, demo screen in `examples/` | The section 1 loop and all 15 scenarios pass on testnet; the mock client and one-command setup work |
| **M2 Wave entry** | Apply those two repos to Drips Wave; up to 10 scoped issues (section 11) | Repos approved, issues resolved in time |
| **M3 App** | `proviso-api`, `proviso-web`, all P0 screens | A non-technical user completes an order unaided |
| **M4 Harden** | Audit, fixes, recovery drills | No unresolved critical or high findings |
| **M5 Pilot** | Mainnet with capped balances | Pilot measures met |

M0 and M1 can run together. Code that moves money is written by maintainers only; outside contributors can add tests, adapters, docs and interface work.

## 11. Drips Wave plan: the 10 ideas

| # | Idea | Where it lives | When |
|---|---|---|---|
| 1 | Apply with two repos, after one purchase works on testnet | M1, M2 | Now |
| 2 | Maintainers write money code; contributors test and attack it | Architecture 3.1, `Constraints.md` | Now |
| 3 | First Wave capped at 10 issues, or 5 if review time is under two hours a day | Below | M2 |
| 4 | One issue template | Appendix B | M1 |
| 5 | 15 real purchase cases | Appendix A | M1 |
| 6 | Frozen interface and mock client | Architecture 3.1 | M1 |
| 7 | One-command setup with the same checks in CI | Architecture 3.1 | M1 |
| 8 | Pluggable delivery proof | Photo in M3; others as issues | M3 on |
| 9 | Accounting exports | CSV first; others as issues | After M3 |
| 10 | Trustless Work as an alternative escrow | Research task, not a feature | Only if its conditions are met |

**Do not apply until** the demo runs from a clean clone with one command, the README shows a short video of 8 of 10 items being accepted, and the 10 issues are written. A rejected repo can only come back through a limited appeal process.

**Suggested first 10 issues:** scenario tests in groups (3), attack tests for double payment, missing trustline and stale roles (3), mock client parity test (1), error messages in plain language (1), demo screen for budget totals (1), quick-start guide (1).

Check the live Wave rules before applying. They change between cycles.

## 12. Risks

| Risk | Severity | Response |
|---|---|---|
| Organizations do not want to hold USDC | **Highest** | Interview before building the app (M0) |
| Receiver and seller collude | High | Separation of roles, evidence trail. Cannot be fully prevented |
| Contract bug locks or loses funds | High | Small contract, randomized tests, audit, capped pilot |
| Contracts cannot be upgraded, so bugs cannot be patched in place | High | Freeze new activity, settle open orders, move to a new contract |
| Seller cannot convert USDC to local money | High | Check for a working off-ramp in each pilot country first |
| Arbiter goes silent | Medium | Agree a replacement, pay, or drop the claim. If both refuse, money stays locked |
| Escrow or money-transmission rules apply | Medium to high | Legal advice per pilot country before mainnet |
| A competitor adds the missing piece | Medium | Ship the full loop early |

## 13. Product decisions

The owner accepted every default below on 2027-01-01. They are what we build on, not proven facts. Interviews test 1, 3, 4 and 8 (V-02, V-03), and V-04 checks 7.

| # | Question | Default used here |
|---|---|---|
| 1 | Who is the first customer? | NGOs and grant-funded organizations |
| 2 | Who confirms delivery? | A named receiver on the buyer's side, with an arbiter if contested |
| 3 | What happens if the receiver is silent? | Seller escalates; no automatic payment |
| 4 | Can contracts be upgraded? | No. Protects sellers, but makes bugs harder to fix |
| 5 | Which token first? | USDC |
| 6 | How does the project earn money? | Not decided. No protocol fee in v1 |
| 7 | Does the pilot country require withholding tax on supplier payments? | Assumed no. If yes, v1 does not fit that country |
| 8 | Can a pilot team supply four different people per order? | Assumed yes for two-approval orders; three for one-approval orders |

## 14. Hard questions about the product

Technical answers are in `ARCHITECTURE.md` section 12.

| Question | Honest answer |
|---|---|
| Why would an organization lock money early when it can pay late? | Many will not want to. The best early customers must prove spending to a funder. If the funder does not care, the product is weak |
| Why would a seller accept this? | Only if the visible reserve is worth more than the trouble of a wallet and converting USDC. Interview sellers too, not just buyers |
| Why use a blockchain at all? | For one reason: the seller can verify the reserve without trusting the buyer or us. If sellers do not value that, ordinary software is cheaper |
| What stops StellarSafe or ProcureSettle from copying it? | Nothing technical. The advantage has to come from real customers |
| Does Drips Wave prove demand? | No. It brings contributors, not customers |
| What should we cut if time runs short? | Exports, notifications and extra proof types. Never the reserve, role separation or partial acceptance |

## Appendix A: 15 purchase scenarios

Each starts with a fresh budget of 1,000 USDC and an order of 10 × 50 unless stated. Results are available / reserved / spent. These are the shared tests for the contract and the mock client.

| ID | Scenario | Result | Order |
|---|---|---|---|
| S01 | All 10 accepted | 500 / 0 / 500 | Closed |
| S02 | 8 of 10 accepted, then closed after the deadline | 600 / 0 / 400 | Closed |
| S03 | Two deliveries: 4, then 6 | 500 / 0 / 500 | Closed |
| S04 | All rejected, not contested, then closed | 1,000 / 0 / 0 | Closed |
| S05 | 8 accepted, seller contests, arbiter decides 9, then closed | 550 / 0 / 450 | Closed |
| S06 | Receiver silent, seller escalates, arbiter decides 10 | 500 / 0 / 500 | Closed |
| S07 | Order for 1,200 exceeds the budget; final approval fails | 1,000 / 0 / 0 | Pending |
| S08 | Orders for 600 and 500 compete; the second fails | 400 / 600 / 0 | First Approved, second Pending |
| S09 | Seller declines | 1,000 / 0 / 0 | Cancelled |
| S10 | Late delivery refused, deadline extended, 10 accepted | 500 / 0 / 500 | Closed |
| S11 | Seller stops after 4 accepted | 800 / 0 / 200 | Closed |
| S12 | Payout account cannot receive USDC; review reverts, account fixed, 10 accepted | 500 / 0 / 500 | Closed |
| S13 | S01, then the seller refunds 100 | 600 / 0 / 400 | Closed |
| S14 | Requester tries to approve their own order; fails | 1,000 / 0 / 0 | Pending |
| S15 | Seller tries a fake delivery after the deadline; refused, then closed | 1,000 / 0 / 0 | Closed |

## Appendix B: Wave issue template

```markdown
## Why this matters
One or two sentences. Link the requirement (for example DEL-3) or scenario (S05).

## What to build
The exact outcome. List what is out of scope.

## Where
Files to change. Files that must not be touched.

## Done when
- [ ] Specific, testable result
- [ ] Tests added and the one-command check passes
- [ ] Docs updated if behavior changed

## Evidence to include in the PR
Test output, or a screenshot for interface work.

## Complexity
Trivial / Medium / High, with one line explaining why. Must fit within one Wave week.

## Rules
Wait to be assigned before starting. PR must include "Closes #<issue>".
```
