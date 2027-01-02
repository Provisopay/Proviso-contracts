# Decision log

Records **why** a library or pattern was chosen. What the system does is in `ARCHITECTURE.md`.

## How to use this

- Add an entry when choosing a dependency, pattern, data format or trade-off that would be costly to reverse.
- Do not rewrite an old entry. Add a new one and mark the old one `Superseded by D-xxx`.
- AI may write an entry as **Proposed**. Only a maintainer marks it **Accepted**.
- State the evidence. If it is only judgment, say "Judgment".
- Keep each entry short. If there was no real alternative, it does not need an entry.

**D-001 to D-026 were proposed by AI and accepted by the project owner on 2027-01-01, using `plans/decision-sheet.md`. None has been tested in working code yet.**

Four were accepted with a follow-up:
- **D-014:** look again before building screens (U-01).
- **D-016:** two wallet packages have license problems that must be solved before release (U-19).
- **D-024:** confirm event size in C-02.
- **D-026:** a trademark lawyer should check the name before any public launch.

## Index

| ID | Decision | Status | Confidence |
|---|---|---|---|
| D-001 | One contract per organization | Accepted | High |
| D-002 | Contracts cannot be upgraded | Accepted | Medium |
| D-003 | Own escrow, not Trustless Work | Accepted | Medium |
| D-004 | Code hash check, no factory | Accepted | High |
| D-005 | Silence leads to the arbiter, never payment | Accepted | Medium |
| D-006 | No dispute timeout | Accepted | Medium |
| D-007 | No deliveries after the deadline | Accepted | High |
| D-008 | One-sided actions, no joint agreements | Accepted | High |
| D-009 | Four repos, two at first | Accepted | Medium |
| D-010 | TypeScript outside contracts | Accepted | High |
| D-011 | Fastify | Accepted | Medium |
| D-012 | PostgreSQL with Drizzle | Accepted | Medium |
| D-013 | `pg-boss`, not Redis | Accepted | High |
| D-014 | Next.js | Accepted | Low |
| D-015 | TanStack Query, no global store | Accepted | High |
| D-016 | Stellar Wallets Kit | Accepted | Medium |
| D-017 | SEP-10 sign-in with a cookie session | Accepted | High |
| D-018 | Salted hash on-chain, private data off-chain | Accepted | High |
| D-019 | Own indexer using RPC events | Accepted | Medium |
| D-020 | One roadmap file, enforced by CI | Accepted | Medium |
| D-021 | Biome for formatting and linting | Accepted | Medium |
| D-022 | Private names kept out of chain-derived tables | Accepted | High |
| D-023 | Salted hash for budget names | Accepted | High |
| D-024 | Money events carry balances directly | Accepted | Medium |
| D-025 | Apache-2.0 license | Accepted | High |
| D-026 | Proviso as the product, Provisopay for packages and domain | Accepted | Medium |
| D-027 | Interface spec is generated from the built contract | Accepted | High |
| D-028 | Limits test keeps 25% headroom on every network limit | Accepted | Medium |
| D-029 | Seller may drop a contestable delivery | Accepted | Medium |

## Entries

### D-001: One contract per organization
- **Why:** a bug or stolen key in one organization does not directly expose another's money.
- **Rejected:** one shared contract. Cheaper to run and easier to index, but one mistake affects everyone.
- **Cost:** more deployments, and the indexer follows many contracts.
- **Revisit if:** deployment cost or indexing becomes a measured problem.

### D-002: Contracts cannot be upgraded
- **Why:** a buyer who can replace the code can take back money a seller is relying on.
- **Rejected:** upgrade by Admin (breaks seller trust); upgrade with a delay (open orders can outlast the delay).
- **Cost:** bugs cannot be patched in place, and live organizations cannot gain functions.
- **Revisit if:** pilots refuse it, or the audit advises otherwise.

### D-003: Own escrow, not Trustless Work
- **Why:** reserving a budget, paying by accepted quantity and returning the remainder should succeed or fail together.
- **Evidence:** its public material describes milestone releases. We did not test whether it can pay by quantity.
- **Rejected:** Trustless Work. It is live and already handles escrow, so this choice gives up proven code.
- **Cost:** we must write, test and audit money code ourselves.
- **Revisit if:** the conditions in `ARCHITECTURE.md` section 11 are met.

### D-004: Code hash check, no factory
- **Why:** comparing the deployed code hash with published releases gives sellers the same proof, without a second contract.
- **Replaces:** the factory in the first draft.
- **Cost:** new organizations must be registered with the API instead of being discovered.
- **Revisit if:** hash lists become hard to distribute safely.

### D-005: Silence leads to the arbiter, never payment
- **Why:** automatic payment would let a seller be paid for goods that never arrived.
- **Rejected:** automatic payment after the inspection window. Friendlier to honest sellers.
- **Cost:** honest sellers wait longer when a receiver is careless.
- **Revisit if:** seller interviews show they will not accept it.

### D-006: No dispute timeout
- **Why:** a timeout favoring the buyer rewards a fake arbiter. One favoring the seller pays for unconfirmed goods.
- **Cost:** contested money can stay locked if the arbiter is silent and both sides refuse other options.
- **Revisit if:** a pilot hits this, or a trusted backup arbiter becomes available.

### D-007: No deliveries after the deadline
- **Why:** otherwise a seller can submit fake deliveries forever and block closing.
- **Evidence:** in a simulation of the earlier rule, the order was still open after 200 attempts. With this rule it closed.
- **Rejected:** limiting the number of deliveries. It would also punish honest partial deliveries.
- **Cost:** late goods need Finance to extend the deadline.

### D-008: One-sided actions, no joint agreements
- **Why:** nearly every joint action is one side giving something up, so that side can act alone. Less code holds money.
- **Replaces:** the four-action agreement system in the first draft.
- **Exception:** changing the arbiter still needs both sides.

### D-009: Four repos, two at first
- **Why:** the project owner asked for multiple repos. Starting with contracts and SDK limits coordination work and proves the core first.
- **Rejected:** a monorepo. Simpler for a small team, but against the request.
- **Cost:** a contract change can need four releases in order.
- **Revisit if:** most changes touch three or more repos.

### D-010: TypeScript outside contracts
- **Why:** contract bindings can be generated as TypeScript and shared by the SDK, API and web.
- **Rejected:** Go or Rust for the API. Faster, but adds a language and duplicate types.
- **Evidence:** Judgment. Speed is not a known problem at pilot size.

### D-011: Fastify
- **Why:** small, with request validation built into its design. The API is mostly reads and file access.
- **Rejected:** NestJS (more structure than needed); Express (more parts to assemble).
- **Evidence:** Judgment. No benchmark was run.
- **Revisit if:** the API grows well beyond the planned routes.

### D-012: PostgreSQL with Drizzle
- **Why PostgreSQL:** orders, lines and payments are relational. The indexer needs to save events and its position together.
- **Why Drizzle:** queries stay close to SQL, which makes financial queries easier to review.
- **Rejected:** MongoDB (weaker fit for related records); Prisma (good tools, but SQL is less visible).
- **Risk:** Drizzle was still below version 1.0 when checked (0.45.4), so expect breaking changes. Pin it.

### D-013: `pg-boss`, not Redis
- **Why:** it runs jobs in the database we already need, so there is one less service to secure and back up.
- **Cost:** lower peak throughput than a dedicated queue.
- **Revisit if:** job delay regularly passes one minute.

### D-014: Next.js
- **Why:** widely known, which helps outside contributors.
- **Rejected:** Vite with React. **Nearly as good:** most screens need a wallet and sign-in, so server rendering adds little.
- **Confidence:** Low. This is the easiest choice here to challenge.
- **Revisit:** before M3, while switching is still cheap.

### D-015: TanStack Query, no global store
- **Why:** most screen data belongs to the chain or API. A second copy in a global store would go stale and show wrong balances.
- **Rejected:** Redux or Zustand.
- **Cost:** complex form state must stay local.

### D-016: Stellar Wallets Kit
- **Why:** supports several wallets through one interface, so users are not tied to one.
- **Rejected:** Freighter only. Simpler, but excludes other wallet users.
- **Risk:** it is an outside package near the signing step. Keep it behind `src/lib/wallet` and pin it.

### D-017: SEP-10 sign-in with a cookie session
- **Why:** it is the Stellar standard for proving control of an account, so users need no password.
- **Why a cookie:** page scripts cannot read an HTTP-only cookie, unlike `localStorage`.
- **Correction:** the first draft said no server holds a signing key. SEP-10 needs one to sign challenges. That account holds no money and has no contract role.
- **Cost:** contract accounts need SEP-45 later.

### D-018: Salted hash on-chain, private data off-chain
- **Why:** on-chain data is public and permanent. A hash proves the details did not change without showing them.
- **Why salted:** short descriptions could otherwise be guessed and matched.
- **Cost:** if the database and backups are lost, descriptions cannot be recovered.

### D-019: Own indexer using RPC events
- **Why:** our records need private details joined to on-chain events, and the event list is small.
- **Evidence:** Stellar's docs say RPC servers keep about 7 days of events by default, so events must be saved continuously.
- **Rejected:** a hosted indexer. Less work, but another company to depend on.
- **Revisit if:** keeping it running takes more than a few hours a month.

### D-020: One roadmap file, enforced by CI
- **Why:** the project owner wants it updated with every contribution. Written rules alone are easy to skip.
- **Rejected:** one roadmap per repo (no single view of readiness); GitHub Projects only (agents cannot read it from the code).
- **Cost:** extra pull requests from other repos, and occasional conflicts in the totals table.
- **Revisit if:** conflicts slow down a Wave.

### D-021: Biome for formatting and linting
- **Why:** one tool and one config do both jobs, and it can block direct Stellar imports in the API and web app.
- **Rejected:** ESLint with Prettier. More rules available, but two tools to keep in step across three repos.
- **Evidence:** Judgment.
- **Revisit if:** we need a rule it does not have.

### D-022: Private names kept out of chain-derived tables
- **Date / author:** 2027-01-01, agent. The owner approved the plan in `docs/plans/event-and-data-gaps.md`.
- **Why:** names are not on-chain, so a rebuild could not restore them. Private tables also referenced a chain-derived table, which would block emptying it.
- **Rejected:** keeping names in `orgs` and `budgets` and skipping them in a rebuild. That relies on everyone remembering the exception.
- **Cost:** a join to show a name.
- **Revisit if:** names are ever published on-chain.

### D-023: Salted hash for budget names
- **Date / author:** 2027-01-01, agent. The owner approved the plan in `docs/plans/event-and-data-gaps.md`.
- **Why:** budget names are short and easy to guess, so a plain hash would reveal them. This extends D-018.
- **Rejected:** a plain hash (guessable); no hash (nothing ties a name to its budget).
- **Cost:** if the salt is lost, the name cannot be verified.
- **Revisit if:** D-018 changes.

### D-024: Money events carry balances directly
- **Date / author:** 2027-01-01, agent. The owner approved the plan in `docs/plans/event-and-data-gaps.md`.
- **Why:** the indexer can check its totals from one event.
- **Evidence:** Judgment. The size cost is measured in C-02.
- **Rejected:** also emitting `budget_changed` for every action, which adds a second event each time.
- **Cost:** slightly larger events.
- **Revisit if:** C-02 shows events use too much of the limit.

### D-025: Apache-2.0 license
- **Date / author:** 2027-01-01, agent. Accepted by the owner.
- **Why:** others can use the code freely, contributors also grant patent rights, and it matches `soroban-sdk`.
- **Evidence:** every direct dependency in the four repos is MIT, Apache-2.0 or a choice of the two.
- **Rejected:** MIT (says nothing about patents); AGPL-3.0 (some companies avoid it, and it makes a closed paid version harder).
- **Cost:** a competitor can copy everything.
- **Revisit if:** the business model needs a closed or restricted part. Released versions stay Apache-2.0.

### D-026: Proviso as the product, Provisopay for packages and domain
- **Date / author:** 2027-01-01, agent. Accepted by the owner.
- **Why:** "Proviso" is taken on npm, crates.io, GitHub and the main domains. "Provisopay" was not found on npm, crates.io or the .com, .org and .app domains.
- **Evidence:** registry lookups on 2027-01-01. US trademark application 97211789 and UK application UK00004378445 cover different products. The EU register was not checked.
- **Rejected:** renaming the product now. No clear conflict was found.
- **Cost:** two names to explain.
- **Revisit if:** a trademark lawyer finds a conflict, or an owner objects.
- **Update 2027-01-01, EU and wider search:** the risk is higher than first thought. Details and sources are in `research/trademark-search.md`. Experian holds "PROVISO" in Australia for electronic bank statements and financial data, which is close to our field. The EU register has two live "PROVISO" marks. "Provisopay" had no matches, but it contains "Proviso", so it does not remove the risk. The owner saw these findings and kept the name while building.

### D-027: The interface spec is the CLI's JSON of the contract spec entries
- **Date / author:** 2027-01-01, agent. Accepted by the owner on 2027-01-02.
- **Status:** Accepted
- **Why:** `spec/org.v1.json` must be reproducible by one command and readable by the SDK generator. The Stellar CLI already prints the spec entries (`ScSpecEntry`) read from the Wasm as JSON with `contract info interface --output json`; the same entries drive `contract bindings typescript`, so one file serves both.
- **Evidence:** `make generate` writes it; the first copy was produced from the same entries with `soroban-spec` and `serde_json` and has 39 functions, 92 entries.
- **Rejected:** a hand-written interface document (drifts from the code); the raw XDR custom section (not readable in review).
- **Cost:** the JSON names Rust type paths such as `::proviso_org::types::PurchaseOrder`, which the generator must strip.
- **Revisit if:** the CLI changes its JSON shape between versions.

### D-028: Limits test requires 25% headroom on every Mainnet limit
- **Date / author:** 2027-01-01, agent. Accepted by the owner on 2027-01-02.
- **Status:** Accepted
- **Why:** C-02 asks CI to fail when the largest order stops fitting or headroom drops below an agreed margin. The contract cannot be upgraded, so it must stay well under limits that the network can lower. The largest order today uses under 5% of every limit, so 25% costs nothing now and still catches a slow climb.
- **Evidence:** `contracts/org/tests/limits.rs` output; `InvocationResourceLimits::mainnet()` in soroban-sdk 30.1.0 (snapshot of 2026-07-10).
- **Rejected:** no margin (a network change could break deployed contracts with no warning); 50% (would refuse reasonable growth such as 10-line deliveries with long evidence).
- **Cost:** a deliberate change that needs more than 75% of a limit must first change this number here.
- **Revisit if:** Mainnet settings change, or a measured call passes 50%.

### D-029: The seller may drop a contestable delivery, not only an escalated one
- **Date / author:** 2027-01-01, agent. Accepted by the owner on 2027-01-02.
- **Status:** Accepted
- **Why:** Architecture 5.7 lets a Contestable delivery become Final when "the window passes or the seller moves on". Submitting the next delivery is one way to move on; `drop_dispute` is the other, and it lets Finance close earlier than the window end without a fake delivery.
- **Evidence:** Judgment; `tests/delivery_dispute.rs`.
- **Rejected:** Escalated only (the seller would have to escalate first to give up, which wastes an arbiter step).
- **Cost:** none for money: dropping never pays.
- **Revisit if:** the SDK needs a separate event name for the two cases.

## Template

```markdown
### D-0xx: Short decision
- **Date / author:** YYYY-MM-DD, name or agent
- **Status:** Proposed
- **Why:** the problem and the deciding reason
- **Evidence:** test, document or measurement, or "Judgment"
- **Rejected:** each option and why
- **Cost:** what we give up
- **Revisit if:** a specific, observable trigger
```
