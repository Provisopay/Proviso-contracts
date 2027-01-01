# Proviso: Architecture

Draft v2, 2027-01-01. v2 fixes a stuck-order attack, removes the factory contract and joint agreements, and adds refunds (section 12). Implements `PRD.md`. Related: `FLOW.md` (data movement), `Decision.md` (reasons), `Constraints.md` (limits), `project_structure.md` (layout), `ROADMAP.md` (remaining work, updated with every contribution). For a short version, use `ARCHITECTURE_ESSENTIALS.md`. If the two disagree, this file wins.

## 1. Principles

1. **The contract is the authority on money.** The API and web app can be wrong or offline without putting funds at risk.
2. **Each organization is isolated.** One organization's contract never holds another's funds.
3. **The seller must be able to trust the reserve.** The buyer cannot drain, upgrade or pause it away.
4. **Silence never pays and never traps.** Each waiting state has a way out, except a silent arbiter with no agreed replacement (section 6.5).
5. **Private data stays off-chain.** The chain gets a salted fingerprint.
6. **One way in.** The API and web app reach contracts only through `proviso-sdk`.

## 2. System overview

```mermaid
flowchart LR
  U[Buyer, seller, arbiter<br/>with own wallet] --> W[proviso-web]
  W --> S[proviso-sdk]
  W -->|private data, search| A[proviso-api]
  S -->|signed transactions| R[Stellar RPC]
  R --> O[Org contract<br/>one per organization]
  O <-->|transfer| T[USDC token contract]
  A --> S
  A -->|reads events| R
  A --> P[(PostgreSQL)]
  A --> B[(Private object storage)]
```

Money actions travel wallet → SDK → RPC → contract. The API is not in that path and holds no key that can move money. It has one key that only signs sign-in challenges (section 7.5).

## 3. Repositories

| Repo | Owns | Publishes | Depends on |
|---|---|---|---|
| `proviso-contracts` | Org contract, tests, scenarios, deploy scripts | Wasm, its hash, interface spec | None |
| `proviso-sdk` | Generated bindings, transaction helpers, types, event decoder, `examples/` | npm package `@provisopay/sdk` (D-026; scope not yet reserved) | Contract spec, by release |
| `proviso-api` | Indexer, private data, search, notifications | HTTP API, OpenAPI file | SDK |
| `proviso-web` | User interface | Website | SDK, API |

**Release order:** contracts → SDK → API → web. Each repo pins an exact version of what it depends on. Nobody imports from another repo's source.

**Contract release files:** `org.wasm`, `spec.json`, `checksums.txt`, `CHANGELOG.md`. SDK CI fails if its generated bindings differ from the pinned spec.

Start with the first two repos. Add the other two at milestone M3.

### 3.1 Built for outside contributors

| Rule | How |
|---|---|
| Repos never block each other | Publish interface spec v1 before the contract is finished. `proviso-sdk` ships `MockOrgClient`, an in-memory version with the same interface and the same 15 scenarios |
| Interface changes are deliberate | After the freeze, any change needs a written decision, a version bump and a mock update |
| Setup takes one command | `make setup` then `make check` in contracts; `pnpm setup:dev` then `pnpm check` elsewhere. CI runs the same check. Agent rules are in `AGENTS.md` |
| Money code stays with maintainers | CODEOWNERS paths in section 8. Contributors write tests, attack cases, adapters, docs and screens |
| Every issue is checkable | Use the template and scenarios in `PRD.md` appendices A and B |

Two small extension points keep contributor work away from money code:

```ts
interface EvidenceAdapter {          // photo first; signed note and QR later
  kind: string;
  prepare(input: unknown): Promise<{ sha256: string; files: File[] }>;
  render(evidence: EvidenceRecord): EvidenceView;
}
interface ExportFormatter {          // CSV first; QuickBooks and Xero later
  format: string;
  write(payments: PaymentRecord[]): Promise<Uint8Array>;
}
```

The contract stores only the evidence hash, so new proof types never need a contract change.

## 4. Technology

Versions were current on npm and crates.io on 2027-01-01. Pin exact versions in lockfiles, and check compatibility when scaffolding.

| Layer | Choice | Version seen | Why |
|---|---|---|---|
| Contracts | Rust, `soroban-sdk` | 30.1.0 | Standard for Stellar contracts |
| Contract tests | SDK test utilities, `proptest` | 1.12.0 | Randomized sequences find accounting bugs |
| Language | TypeScript, strict | 7.1.2 | Shared types across SDK, API and web |
| Chain client | `@stellar/stellar-sdk` | 17.5.0 | Official client |
| Wallets | `@creit.tech/stellar-wallets-kit` | 2.8.0 | Several wallets through one interface |
| API | Fastify, Zod | 5.12.10, 4.6.7 | Small, with typed validation |
| Database | PostgreSQL, Drizzle ORM | 0.45.4 | Relational data, readable SQL |
| Jobs | `pg-boss` | 12.44.1 | Queues in PostgreSQL, so no Redis |
| Web | Next.js, React | 16.5.3, 19.3.1 | Common skills for contributors |
| Data fetching | TanStack Query | 5.109.0 | Caching and refresh after transactions |
| Styling | Tailwind CSS | 4.3.5 | Common and quick |
| Tests | Vitest, Playwright | 5.1.2, pin at setup | Unit and browser tests |
| Files | S3-compatible storage | n/a | Avoids provider lock-in |

**Considered and rejected**

| Option | Reason |
|---|---|
| Trustless Work as the v1 escrow | We need reserve, per-quantity payment and budget return in one transaction. An outside escrow splits that state. Revisit only as the research task in section 11 |
| One shared contract for all organizations | One bug would expose everyone |
| Upgradeable contracts | The buyer could replace the rules under a seller's reserve |
| Factory contract | The SDK can verify an org contract by its code hash, so a second contract adds risk without adding trust |
| Microservices, Kafka, Redis | No need at pilot scale |
| GraphQL | REST is enough |

## 5. On-chain design

### 5.1 Contracts

**Org contract** (the only contract in v1)
- One per organization, deployed from the SDK or CLI and configured in its constructor.
- Holds all of the organization's funds and state.
- No upgrade function and no function that pauses settlement.

**How a seller knows it is genuine.** The SDK reads the contract's code hash from the ledger and compares it with the published release hashes. Because the code cannot be upgraded, a match stays valid.

A matching hash proves the code, not that the token is real USDC or that the organization is honest. The app must also check the token against a known list and show a warning otherwise.

**Immutability has a cost:** functions cannot be added to a live organization later. Anything an organization may need to recover from a mistake must exist at launch. That is why `refund`, `reconcile`, `extend_deadline` and arbiter replacement are in v1.

### 5.2 Roles

A member has one or more roles. Roles are organization-wide in v1.

| Role | May |
|---|---|
| Admin | Manage members and rules, approve withdrawals, replace receivers, pay escalated items, propose a new arbiter |
| Finance | Create and fund budgets, request withdrawals, extend deadlines, close orders |
| Requester | Submit orders, cancel own orders before acknowledgement |
| Approver | Approve or reject |
| Receiver | Review deliveries on assigned orders |

Seller and arbiter are addresses on an order, not members.

**Separation rules, enforced on-chain**
- Requester ≠ approver on the same order.
- Receiver ≠ requester, and receiver ≠ any approver, on the same order.
- Seller ≠ arbiter. Neither is a member when the order is submitted or acknowledged.
- Withdrawal requester ≠ withdrawal approver.
- An Admin who requested an order cannot use `raise_acceptance` on it.
- These checks run on approval, on receiver replacement and on review, not only at submission. A receiver who has lost the role cannot review.
- The last Admin cannot be removed.

Different addresses do not prove different people. Organizations must manage that themselves.

An order needing two approvals therefore needs at least four people. A one-approval tier needs three.

### 5.3 Data model

```rust
struct Config {
    token: Address,
    tiers: Vec<Tier>,          // ascending by max_amount, 1..=3 entries
    inspection_secs: u64,      // 1..=30 days
    contest_secs: u64,         // 1..=30 days
    frozen: bool,              // blocks new deposits, allocations, submissions, approvals
}
struct Tier { max_amount: i128, approvals: u32 }   // approvals 1..=5

struct Treasury {
    unallocated: i128,
    custody: i128,             // total funds the contract accounts for
}

struct Budget {
    id: u32,
    name_hash: BytesN<32>,
    allocated: i128,
    available: i128,
    reserved: i128,
    spent: i128,
    active: bool,
}

struct PurchaseOrder {
    id: u64,
    budget_id: u32,
    requester: Address,
    receiver: Address,
    seller: Address,
    payout: Address,           // starts as seller; only seller can change it
    arbiter: Address,
    pending_arbiter: Option<Address>,
    lines: Vec<Line>,          // 1..=10
    total: i128,
    paid: i128,
    refunded: i128,            // 0..=paid
    approvals_needed: u32,     // copied from the tier at submission
    approvals: Vec<Address>,
    approval_expires_at: u64,
    delivery_deadline: u64,
    inspection_secs: u64,      // copied at submission
    contest_secs: u64,         // copied at submission
    metadata_hash: BytesN<32>,
    status: PoStatus,
    delivery_count: u32,
}
struct Line { quantity: u64, unit_price: i128, accepted: u64 }

struct Delivery {
    po_id: u64,
    number: u32,
    claimed: Vec<u64>,         // one per order line
    accepted: Vec<u64>,
    evidence_hash: BytesN<32>,
    review_hash: Option<BytesN<32>>,
    inspection_ends_at: u64,
    contest_ends_at: Option<u64>,
    status: DeliveryStatus,
}

struct Withdrawal { id: u64, to: Address, amount: i128, requested_by: Address, done: bool }
```

**Value rules**
- Amounts are `i128` in the token's smallest unit. USDC on Stellar has 7 decimals. Never use floating point.
- Quantities are whole numbers in the smallest unit sold. Sell 2.5 kg as 2,500 g.
- Shipping or tax is a line with quantity 1.
- Quantity and unit price must both be above zero.
- An order above the highest tier fails. There is no implied "unlimited" tier.
- `now < approval_expires_at < delivery_deadline <= now + 365 days`.
- Payout and withdrawal addresses cannot be the org contract itself.
- All arithmetic is checked. Overflow fails the transaction.
- Times are ledger timestamps in seconds.

**Storage**

| Key | Type | Notes |
|---|---|---|
| `Config`, `Treasury`, counters, `AdminCount` | Instance | Small and bounded |
| `Member(Address)` | Persistent | Role bitmask |
| `Budget(u32)` | Persistent | |
| `Po(u64)` | Persistent | |
| `Delivery(u64, u32)` | Persistent | |
| `Withdrawal(u64)` | Persistent | |

Never keep money state in temporary storage, because expired temporary entries are deleted for good. Archived persistent entries can be restored. Extend entry lifetimes on write, and have the SDK handle restoration when simulation asks for it. Do not store growing lists in instance storage. Listing is the indexer's job.

### 5.4 Accounting

For each budget:

```
allocated = available + reserved + spent
reserved  = sum of (total - paid) over its Approved and Active orders
spent     = sum of (paid - refunded) over all its orders
```

For the contract:

```
custody = unallocated + sum(available + reserved over all budgets)
token balance >= custody
```

| Action | unallocated | available | reserved | spent | custody |
|---|---|---|---|---|---|
| Deposit x | +x | | | | +x |
| Allocate x | -x | +x | | | |
| Deallocate x | +x | -x | | | |
| Reserve (final approval) | | -total | +total | | |
| Pay x | | | -x | +x | -x |
| Refund x | | +x | | -x | +x |
| Cancel or close | | +unpaid | -unpaid | | |
| Withdraw x | -x | | | | -x |

`allocated` changes only on allocate and deallocate.

Tokens sent straight to the contract address make the balance exceed `custody`. `reconcile()` may credit that surplus to `unallocated`; anyone can call it. A balance below `custody` can happen only through a token issuer's action or a bug. Alert on it immediately.

### 5.5 Contract functions

Every caller listed must pass `require_auth()`.

| Function | Caller | Effect |
|---|---|---|
| `deposit(from, amount)` | `from` | Adds to unallocated. `from` cannot be the contract |
| `create_budget(caller, name_hash)` | Finance | New empty budget |
| `allocate` / `deallocate(caller, budget, amount)` | Finance | Moves between unallocated and available |
| `set_budget_active(caller, budget, active)` | Finance | Inactive budgets accept no new orders |
| `request_withdrawal(caller, to, amount)` | Finance | Records request only |
| `approve_withdrawal(caller, id)` | Admin, not the requester | Checks unallocated, then pays |
| `set_member(caller, member, roles)` | Admin | Adds, changes or removes |
| `set_config(caller, tiers, windows)` | Admin | Affects new orders only |
| `set_frozen(caller, frozen)` | Admin | See 5.8 |
| `submit_po(caller, input) -> id` | Requester | Creates Pending order |
| `approve_po(caller, po)` | Approver | Final approval reserves funds |
| `reject_po(caller, po)` | Approver | Ends Pending order |
| `cancel_po(caller, po)` | Own requester or Finance | Pending or Approved only |
| `acknowledge_po(seller, po)` | Seller | Approved → Active. Fails if the deadline has passed |
| `decline_po(seller, po)` | Seller | Approved → Cancelled |
| `extend_deadline(caller, po, time)` | Finance | Later only. Needs no seller consent, because it only helps the seller |
| `set_payout(seller, po, address)` | Seller | Changes payout address |
| `submit_delivery(seller, po, claimed, hash)` | Seller | Opens a delivery. **Fails after the deadline** |
| `review_delivery(receiver, po, accepted, hash)` | Assigned receiver | Pays accepted items |
| `escalate(seller, po)` | Seller | Sends open delivery to arbiter |
| `resolve(arbiter, po, final, hash)` | Arbiter | Pays the difference |
| `raise_acceptance(caller, po, accepted)` | Admin, not the requester | Escalated only. Pays more of the claim; stays open unless fully paid |
| `drop_dispute(seller, po)` | Seller | Ends the open delivery at its current accepted amounts |
| `propose_arbiter(caller, po, address)` | Admin | Records a replacement |
| `accept_arbiter(seller, po, address)` | Seller | Must name the same address, then takes effect |
| `refund(seller, po, amount)` | Seller | Returns paid money to the same budget. Allowed after closing |
| `close_po(caller, po)` | Finance | After deadline, nothing unresolved |
| `seller_close(seller, po)` | Seller | Any time while Active |
| `reassign_receiver(caller, po, receiver)` | Admin | Same separation rules |
| `reconcile()` | Anyone | Credits surplus |

Views: `config`, `treasury`, `member`, `budget`, `po`, `delivery`, `withdrawal`.

**Why there is no joint-agreement system.** Almost every joint action is really one side giving something up, so that side can act alone: the seller cancels with `seller_close`, Finance gives more time with `extend_deadline`, and Admin pays contested items with `raise_acceptance`. Only changing the arbiter needs both sides.

### 5.6 Order states

```mermaid
stateDiagram-v2
  [*] --> Pending: submit
  Pending --> Approved: final approval, funds reserved
  Pending --> Rejected: reject
  Pending --> Cancelled: cancel
  Approved --> Active: seller acknowledges
  Approved --> Cancelled: cancel or decline
  Active --> Closed: all accepted
  Active --> Closed: close after deadline
  Active --> Closed: seller closes
```

- Pending orders past `approval_expires_at` cannot be approved. Nothing is reserved, so nothing needs cleaning up.
- On the final approval, recount only approvers who still hold the role. If the count is short, store the approval and stay Pending.
- Leaving Approved or Active releases the unpaid amount to the same budget in the same transaction.
- Closing keeps payments already made.
- A refund never reopens an order.

### 5.7 Delivery states

```mermaid
stateDiagram-v2
  [*] --> Submitted: seller submits
  Submitted --> Final: all accepted
  Submitted --> Contestable: some or none accepted
  Submitted --> Escalated: receiver silent past window
  Contestable --> Escalated: seller contests in time
  Contestable --> Final: window passes or seller moves on
  Escalated --> Final: arbiter rules
  Escalated --> Final: full claim paid or seller drops
```

- **Unresolved** means Submitted, Escalated, or Contestable with its window still open.
- An expired Contestable delivery is treated as Final without a transaction.
- The seller can submit a new delivery only if the last one is Final or Contestable. Submitting waives the contest.
- `claimed[i] <= quantity[i] - accepted_so_far[i]`, and at least one value is above zero.
- On review: `0 <= accepted[i] <= claimed[i]`.
- On resolve or `raise_acceptance`: `already_accepted[i] <= final[i] <= claimed[i]`. Pay only the increase.
- Late reviews are allowed until the seller escalates.
- **No new delivery after the deadline.** Late goods need `extend_deadline` first. Without this rule a seller could submit fake deliveries forever and block closing.
- If nothing is escalated, the buyer can always close an order after the deadline: review any open delivery, wait out the contest window, then close.
- `seller_close` finalizes any open delivery at its current accepted amounts.

Payment for an action is `sum(newly_accepted[i] * unit_price[i])`.

### 5.8 Freeze

Freezing blocks deposits, allocations, submissions and approvals. It never blocks acknowledgement, delivery, review, escalation, resolution, raised acceptance, deadline extension, arbiter replacement, refunds, closing, deallocation or withdrawal. This lets an organization wind down a faulty contract without trapping sellers.

### 5.9 Money-moving pattern

1. Authorize the caller.
2. Load and validate state.
3. Calculate with checked arithmetic.
4. Write the new state.
5. Transfer tokens.
6. Emit the event.

Any failure reverts the whole transaction. Put this logic in one internal `pay_accepted()` function used by review, resolve and `raise_acceptance`.

A transfer can fail if the payout account has no USDC trustline or is not authorized. The review then reverts and nothing is lost. The seller can fix the account or call `set_payout`. The SDK checks this before acknowledgement and before review.

### 5.10 Events

Names: `org_initialized`, `deposited`, `budget_created`, `budget_changed`, `withdrawal_requested`, `withdrawn`, `member_set`, `config_set`, `frozen_set`, `po_submitted`, `po_approved`, `po_reserved`, `po_rejected`, `po_cancelled`, `po_acknowledged`, `payout_set`, `delivery_submitted`, `delivery_reviewed`, `delivery_escalated`, `delivery_resolved`, `acceptance_raised`, `payment_made`, `deadline_extended`, `dispute_dropped`, `arbiter_proposed`, `arbiter_replaced`, `refunded`, `receiver_reassigned`, `po_closed`, `reconciled`.

Each event carries a schema version and the affected IDs. Events that change a budget also carry the balances they changed, so the indexer can verify its own totals. `payment_made` names the delivery it pays for. Accepted quantities in events are totals for that delivery, not increases.

### 5.11 Errors

Use numbered errors and never reuse a number: 1–19 authorization and roles, 20–39 input, 40–59 budgets and treasury, 60–79 order state, 80–99 delivery and disputes. The SDK maps each one to plain language.

## 6. Key flows

### 6.1 Request to reserve
1. The web app sends private details to the API, which stores a draft and returns the salt and `metadata_hash`. The SDK recalculates the hash and stops if it differs.
2. The requester signs `submit_po`. The indexer links the order to the draft by hash.
3. Approvers sign. The last approval reserves funds or fails with `InsufficientBudget`.

### 6.2 Seller checks the reserve
The seller's page reads the contract directly through the SDK, not the API. It checks:
- the contract code hash matches a published release
- the token is on the known list
- the order is Approved and names this seller
- the payout account can receive the token
- the private details match `metadata_hash`, so the API cannot show altered terms
- the number of descriptions equals the number of on-chain lines

### 6.3 Delivery and partial acceptance

```mermaid
sequenceDiagram
  participant S as Seller
  participant C as Org contract
  participant R as Receiver
  participant T as Token
  S->>C: submit_delivery(claimed 10)
  R->>C: review_delivery(accepted 8)
  C->>C: reserved -400, spent +400
  C->>T: transfer 400 to seller
  Note over C: 2 items contestable until window ends
  Note over C: after deadline, close_po returns 100
```

### 6.4 Receiver goes silent
The inspection window ends. The seller escalates and the arbiter decides each line. Nothing is paid automatically.

### 6.5 Arbiter goes silent
Three ways out, in order:
1. Admin proposes a new arbiter and the seller accepts.
2. Admin pays part or all of the contested items with `raise_acceptance`. The seller can then drop the rest.
3. The seller drops the dispute or closes the order.

If the arbiter is silent and both sides refuse all three, the contested money stays locked. **There is deliberately no timeout.** A timeout that favors the buyer rewards choosing a fake arbiter; one that favors the seller pays for goods nobody confirmed. Sellers must see this limit before acknowledging. Prefer an arbiter that is an organization, not one person.

## 7. Off-chain design

### 7.1 Who is right about what

| Data | Authority | If the database is lost |
|---|---|---|
| Balances, states, approvals, quantities | Contract | Rebuild from events and contract reads |
| Descriptions, names, documents | API database and storage | Restore from backup. The chain can verify but not recreate them |
| Notifications, sessions | API | Recreate |

### 7.2 Tables

| Table | Main columns |
|---|---|
| `org_profiles` | `contract_id` PK, `name`, `registered_by`, `created_at` |
| `budget_names` | (`contract_id`, `name_hash`) PK, `name`, `salt`, `created_by`, `created_at` |
| `orgs` | `contract_id` PK, `token`, `code_hash`, `created_ledger` |
| `users` | `id` PK, `address` unique, `email` nullable, `display_name` |
| `sessions` | `token_hash` PK, `user_id`, `expires_at` |
| `auth_challenges` | `nonce_hash` PK, `address`, `expires_at`, `used_at` |
| `org_members` | (`contract_id`, `address`) PK, `roles` |
| `budgets` | (`contract_id`, `budget_id`) PK, `name_hash`, `allocated`, `available`, `reserved`, `spent`, `active` |
| `po_drafts` | `id` PK, `contract_id`, `metadata_hash` (unique per contract), `metadata` JSONB, `salt`, `created_by` |
| `purchase_orders` | (`contract_id`, `po_id`) PK, `budget_id`, party addresses, `total`, `paid`, `status`, `deadline`, `metadata_hash` |
| `po_lines` | (`contract_id`, `po_id`, `line_no`) PK, `quantity`, `unit_price`, `accepted` |
| `approvals` | (`contract_id`, `po_id`, `approver`) PK, `tx_hash`, `approved_at` |
| `deliveries` | (`contract_id`, `po_id`, `number`) PK, `status`, `evidence_hash`, window times |
| `delivery_lines` | (`contract_id`, `po_id`, `number`, `line_no`) PK, `claimed`, `accepted` |
| `payments` | (`tx_hash`, `event_index`) PK, `contract_id`, `po_id`, `delivery_number`, `to`, `amount`, `paid_at` |
| `refunds` | (`tx_hash`, `event_index`) PK, `contract_id`, `po_id`, `amount`, `refunded_at` |
| `documents` | `id` PK, `contract_id`, `po_id` nullable, `kind`, `storage_key`, `sha256`, `uploaded_by` |
| `chain_events` | `event_id` PK, `contract_id`, `ledger`, `tx_hash`, `name`, `payload` JSONB |
| `indexer_cursor` | `stream` PK, `cursor`, `ledger` |
| `audit_log` | `id` PK, `actor`, `action`, `target`, `at` |

Store amounts as `NUMERIC(39,0)` and send them in JSON as strings. Only the indexer writes to chain-derived tables.

Organization and budget names are private, so they live in `org_profiles` and `budget_names`. Chain-derived tables may reference private tables, never the reverse. Emptying them for a rebuild then leaves private data untouched. An organization's name has no on-chain proof, so never show it as verified.

### 7.3 Metadata fingerprint

```
metadata_hash = SHA-256( canonical_json({ version, salt, title, lines[].description,
                         notes, documents[].sha256 }) )
```

Use RFC 8785 canonical JSON and a random 32-byte salt. Without the salt, short descriptions could be guessed. Publish shared test vectors in `proviso-sdk`.

Budget names use the same rules:

```
name_hash = SHA-256( canonical_json({ version, salt, name }) )
```

The API stores the name and salt and returns the hash. The SDK recalculates it before the user signs `create_budget`.

### 7.4 Indexer

- Organizations are registered through `POST /orgs`. The API checks the code hash, then follows that contract's events.
- Saves events, derived rows and the cursor in one database transaction.
- Ignores duplicates by `event_id`.
- RPC servers keep events for a limited window, about 7 days by default. Run continuously and alert if lag passes 5 minutes.
- If the cursor falls outside the window, mark affected organizations stale, rebuild current state from contract views, and fetch missing history from an archive-capable provider.
- Compares budget totals with the contract hourly.

After a transaction, the web app waits for RPC confirmation, rereads the contract, then refreshes API data.

### 7.5 API

REST under `/v1`. Main routes:

```
POST /auth/challenge        POST /auth/token
POST /orgs
GET  /orgs/:id              GET  /orgs/:id/budgets
POST /orgs/:id/budget-names
POST /orgs/:id/drafts       GET  /orgs/:id/orders
GET  /orgs/:id/orders/:po   GET  /orgs/:id/orders/:po/timeline
POST /orgs/:id/documents    GET  /orgs/:id/documents/:doc/url
GET  /me/tasks              GET  /orgs/:id/exports/payments.csv
GET  /health
```

- No route moves money or accepts a private key.
- SEP-10 requires a server key to sign challenges. Use a separate account with no funds and no contract role. If the key leaks, replace it and end all sessions. It cannot move money.
- Sign-in uses SEP-10 wallet challenges, then a short-lived session in an HTTP-only cookie. v1 supports standard `G...` accounts. Contract accounts (SEP-45) come later.
- Access is decided by indexed roles and by the parties on an order. Sellers and arbiters see only their own orders.
- Recheck membership on-chain before issuing a document link. Links expire within 5 minutes.
- Scan uploads, and limit their type and size.

## 8. Security

| Threat | Control | What remains |
|---|---|---|
| Buyer drains a seller's reserve | No function touches reserved funds except payment or release | Token issuer action |
| Buyer changes the rules mid-order | No upgrades; order terms are copied at submission | None known |
| Admin key stolen | Multisig Admin, second person for withdrawals | **Admin can add its own Finance member and drain unallocated funds.** Deallocation extends this to available budgets, but not reserves |
| Fake organization contract | Code hash check | Wrong hash list in a copied website |
| Seller blocks closing with fake deliveries | No delivery after the deadline | Escalation with a silent arbiter |
| Purchase split to dodge an approval tier | App warns on similar orders to one seller within 30 days | Not blocked on-chain |
| Fake token | Known-token list | User ignores the warning |
| Receiver colludes with seller | Role separation, evidence | Real collusion |
| Biased arbiter | Seller sees and accepts the arbiter; outcome is bounded | Bias within those bounds |
| Database breach | Encrypted storage, short-lived links, minimal personal data | Leaked descriptions |
| Malicious contribution | Protected branches, maintainer-only money code, two reviews | Reviewer error |

**Maintainer-only paths** are the locked files in `Constraints.md`. Enforce them with CODEOWNERS and branch protection.

**Before mainnet:** independent audit, legal review in each pilot country, incident plan, and per-organization balance caps in the app. Those caps are not enforced by the contract.

## 9. Testing

| Level | Must cover |
|---|---|
| Contract unit | Each function: success, wrong caller, wrong state, boundary values |
| Contract property | Random action sequences keep all section 5.4 equations true |
| Contract attack | Double payment, double approval, overflow, missing trustline, swapped arbiter proposal, stale role, endless deliveries, contract paying itself |
| Contract limits | 10 lines and 5 approvals fit within network resource limits |
| SDK | Hash vectors, event decoding, error mapping, restoration |
| API | Duplicate events, restart mid-batch, access rules |
| End to end | The PRD loop, plus all 15 scenarios in `PRD.md` appendix A |
| Liveness | From any state that is not Escalated, the buyer can close the order after the deadline |

**Canonical test:** allocate 1,000; order 10 × 50; accept 8; close. Expect available 600, reserved 0, spent 400, seller +400.

## 10. Environments

| Environment | Network | Purpose |
|---|---|---|
| Local | Local Stellar container | Development and CI |
| Staging | Testnet | Demos and Wave contributors |
| Production | Mainnet | Only after M4 |

Testnet is reset periodically, so deployment and seed scripts must be repeatable. Each repo needs a one-command setup.

Alert on: custody mismatch, indexer lag, stale contract state, RPC failures and failed jobs.

## 11. Deliberately left out

Multiple tokens, upgrades, department-scoped roles, prepayments, budget periods, fee sponsorship, contract accounts, tax withholding and outside escrow providers. Adding any of these needs a written decision, because each changes the trust or accounting model. Most also need a new org contract version, which existing organizations would have to move to.

**Trustless Work as an alternative escrow (research task only).** Do not build it until all three are true:
1. A pilot customer asks for it.
2. It can pay by accepted quantity.
3. Budget return stays correct if the second contract fails halfway.

## 12. Hard questions

### 12.1 What would break?

| # | What breaks | Severity | Answer |
|---|---|---|---|
| 1 | Seller submits fake deliveries after the deadline so the order never closes | **Critical** | **Fixed.** v1 rules allowed it, confirmed in simulation. Section 5.7 now blocks it |
| 2 | Nobody wants to hold purchasing money in USDC | **Critical** | Not a code problem. Test in M0 before building the app |
| 3 | A bug appears in a contract that cannot be upgraded | High | Freeze, settle, move. Practice this on testnet before mainnet |
| 4 | Admin key is stolen | High | Multisig Admin. Unreserved money is still exposed |
| 5 | Arbiter vanishes while an item is contested | High | Three ways out (6.5), then locked |
| 6 | An order with 10 lines exceeds network resource limits | Medium | Unknown. Measure in week one and lower the limit if needed |
| 7 | API database is lost | Medium | Money is safe, but descriptions are gone without backups |
| 8 | Event history expires while the indexer is down | Medium | Rebuild state from contract views; get history from an archive provider |
| 9 | Seller's account cannot receive USDC | Medium | Payment reverts safely; fix the account or change payout |
| 10 | Maintainers cannot review Wave contributions in time | Medium | Cap the first Wave at 10 issues |

### 12.2 What edge cases were missing?

| Case | Decision |
|---|---|
| Goods fail after payment, or the receiver accepts too many | `refund` by the seller. Voluntary: the contract cannot force it |
| Goods are late | Finance extends the deadline |
| Order is above the highest approval tier | Fails |
| Approval takes so long that the deadline passes | Seller cannot acknowledge. Cancel and request again |
| Too few eligible approvers exist | App warns before submission |
| Assigned receiver later becomes an approver, or loses the role | Checks run again at each step |
| Seller sends more than ordered, or a substitute | Claims stop at the ordered quantity. Anything else needs a new order |
| Services with no quantity | Use one line per milestone, quantity 1 |
| One large item arrives damaged | Quantity 1 is all or nothing. Agree a price change through a new order |
| Price quoted in local currency moves before payment | On-chain price is fixed in USDC. Keep the approval window short and record the rate in private metadata |
| Buyer must withhold tax from the seller | **Not supported.** Check before choosing a pilot country |
| API shows different terms from those on-chain | SDK verifies the metadata hash |
| Member joins who is also an open order's seller or arbiter | App warns. The contract cannot search orders cheaply |

### 12.3 What was overengineered?

| Item | Verdict |
|---|---|
| Factory contract | **Cut.** Code hash check does the same job |
| Joint-agreement system with four actions | **Cut.** Replaced with one-sided actions and arbiter replacement |
| Five approval tiers | **Reduced to three** |
| Trustless Work support | **Demoted** to a research task with entry conditions |
| Several proof and export types at launch | **Reduced** to photo and CSV. The interfaces stay |
| Four repos | **Kept because you asked for multi-repo.** One repo would be easier for a small team, so only two start now |
| `proviso-api` before customers exist | **Deferred** to M3 |
| Two configurable time windows | **Kept.** Cheap, and sellers need certainty |
| Role separation needing four people | **Kept, but the most likely to change.** If pilots have smaller teams, use the one-approval tier, which needs three |

## 13. Open questions

1. Will sellers accept that a silent receiver leads to arbitration, not automatic payment?
2. Are contracts that cannot be upgraded acceptable to pilot organizations?
3. Who can credibly act as arbiter in the first country?
4. Does that country require tax withholding on supplier payments?
5. Do 10-line orders fit comfortably within resource limits?
