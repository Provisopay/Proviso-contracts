# Project structure

Where things go in each repo. The folders exist as a scaffold. Most files are placeholders that name their roadmap task.

**Build order:** `proviso-contracts` and `proviso-sdk` first. `proviso-api` and `proviso-web` are scaffolded to show scope, but feature work there waits for V-07.

## Shared by every repo

```
<repo>/
├── AGENTS.md                      # Agent rules
├── CLAUDE.md                      # Claude Code notes, imports AGENTS.md
├── README.md                      # What it is, one-command setup, demo
├── CONTRIBUTING.md
├── LICENSE                        # Apache-2.0 (D-025). Not added yet
├── .env.example                   # Names only, never real values
├── .github/
│   ├── CODEOWNERS                 # Locked paths from Constraints.md
│   ├── ISSUE_TEMPLATE/wave.md     # PRD appendix B
│   ├── pull_request_template.md   # Includes the roadmap line
│   └── workflows/
│       ├── check.yml              # Runs the same check as local
│       └── roadmap.yml            # Fails if the roadmap is skipped
├── scripts/roadmap.py             # Roadmap check, same in every repo
└── docs/
    ├── ARCHITECTURE_ESSENTIALS.md # Copied into every repo
    └── Constraints.md             # Copied into every repo
```

**One home per document.** `ROADMAP.md` lives at the root of `proviso-contracts` and covers all repos. Every contribution updates it.

These live only in `proviso-contracts/docs/`; other repos link to them:

`PRD.md`, `ARCHITECTURE.md`, `Decision.md`, `FLOW.md`, `project_structure.md`

Edit the two copied files in `proviso-contracts`, then copy them out. CI in other repos compares them with the pinned contracts release and fails if they differ.

## proviso-contracts

```
proviso-contracts/
├── ROADMAP.md                     # All remaining work
├── Cargo.toml
├── rust-toolchain.toml
├── Makefile                       # setup, check, build, wasm, generate, limits
├── contracts/org/
│   ├── Cargo.toml
│   ├── src/                       # LOCKED
│   │   ├── lib.rs                 # Public functions only, no logic
│   │   ├── types.rs               # Config, Budget, PurchaseOrder, Delivery
│   │   ├── storage.rs             # Keys, reads, writes, lifetimes
│   │   ├── roles.rs               # Roles and separation checks
│   │   ├── org/                   # Constructor, config, freeze, members
│   │   ├── treasury/              # Deposit, reconcile, withdrawal
│   │   ├── budget/                # Create, activate, allocate, deallocate
│   │   ├── order/                 # Submit, approve, cancel, acknowledge, amend, receiver, close
│   │   ├── delivery/              # Submit, review, escalate, resolve, raise, arbiter
│   │   ├── payment/               # pay_accepted() and refund
│   │   ├── events.rs
│   │   └── errors.rs              # Numbers never reused
│   └── tests/
│       ├── common/               # Fixture, JSON reader, scenario runner, reference model
│       ├── <group>.rs             # One file per function group: org, treasury, budget,
│       │                          #   order_*, delivery_*, payment_refund, roles
│       ├── scenarios_s01_s05.rs   # S01 to S15, replayed from scenarios.json
│       ├── invariants_*.rs        # Random sequences vs the model; buyer can always close
│       ├── attacks_*.rs           # Payment, role and delivery attacks
│       ├── archive.rs             # Expired entries restored
│       └── limits.rs              # Largest order vs Mainnet limits
├── spec/                          # LOCKED, frozen interface
│   └── org.v1.json
├── scenarios/
│   ├── scenarios.json             # Shared with the SDK mock
│   └── trace.json                 # What the contract did at every step, for the mock's parity test
├── deployments/
│   ├── testnet.json
│   └── mainnet.json               # FORBIDDEN to AI
├── scripts/                       # deploy*.sh is LOCKED
└── docs/
```

## proviso-sdk

```
proviso-sdk/
├── package.json
├── src/
│   ├── index.ts                   # Public exports only
│   ├── generated/                 # Never edit by hand
│   ├── types.ts                   # Data models
│   ├── client.ts                  # OrgClient, shared with the mock
│   ├── tx/                        # LOCKED: build, simulate, submit, track
│   ├── hash/                      # LOCKED: metadata fingerprint
│   ├── verify/                    # LOCKED: code hash, token, payout checks
│   ├── mock/                      # LOCKED: MockOrgClient
│   ├── events/                    # Decode contract events
│   ├── errors/                    # Plain-language messages
│   ├── evidence/                  # photo.ts first; open to contributors
│   └── amounts.ts                 # bigint to text and back
├── test/
│   ├── scenarios.test.ts          # Same file as the contract uses
│   ├── vectors/                   # Hash test cases
│   └── parity.test.ts             # Mock and contract agree
└── examples/
    ├── full-loop.ts               # The PRD demo in one command
    └── demo-screen/               # Small page for the Wave application
```

## proviso-api

```
proviso-api/
├── package.json
├── drizzle/                       # Migrations, never edited once merged
├── src/
│   ├── app.ts                     # Builds the app and routes
│   ├── server.ts                  # Starts HTTP
│   ├── worker.ts                  # Starts indexer and jobs
│   ├── config.ts                  # Checks environment values at start
│   ├── plugins/
│   │   └── access.ts              # LOCKED: who can see what
│   ├── modules/
│   │   ├── auth/                  # LOCKED
│   │   ├── orgs/
│   │   ├── drafts/
│   │   ├── orders/                # Read-only
│   │   ├── documents/
│   │   ├── tasks/
│   │   └── exports/               # csv.ts first; open to contributors
│   ├── indexer/                   # LOCKED: only writer of chain tables
│   ├── jobs/                      # Notifications, hourly comparison
│   └── db/
│       ├── schema/                # LOCKED
│       │   ├── chain.ts           # Copies of on-chain data
│       │   └── private.ts         # Data that exists only here
│       └── client.ts
├── test/
└── openapi.json                   # Generated
```

Each module holds `routes.ts` (HTTP), `service.ts` (rules), `repo.ts` (queries) and `schema.ts` (Zod). Calls go in that order. Modules do not import another module's `repo.ts`.

## proviso-web

```
proviso-web/
├── package.json
├── src/
│   ├── app/                       # Routes only, little logic
│   │   ├── page.tsx               # Dashboard
│   │   ├── budgets/[contract]/[budget]/
│   │   ├── orders/new/
│   │   ├── orders/[contract]/[po]/
│   │   ├── orders/[contract]/[po]/receive/
│   │   ├── seller/[contract]/[po]/
│   │   ├── disputes/[contract]/[po]/
│   │   └── settings/
│   ├── features/
│   │   ├── budgets/
│   │   ├── orders/
│   │   ├── deliveries/
│   │   ├── disputes/
│   │   └── organization/
│   ├── components/                # Shared, with no business rules
│   └── lib/
│       ├── api/                   # API client and query keys
│       ├── tx/                    # LOCKED: transaction progress
│       ├── wallet/                # LOCKED: wallet connection
│       └── format/                # Money and dates
└── e2e/                           # Playwright: main loop and mobile size
```

Features do not import from each other. Move shared parts into `components` or `lib`.

## Where does my change go?

| I want to | Put it in |
|---|---|
| Add a purchase scenario | `proviso-contracts/scenarios/scenarios.json` |
| Add an attack test | `proviso-contracts/contracts/org/tests/attacks.rs` |
| Add a proof type | `proviso-sdk/src/evidence/` |
| Improve an error message | `proviso-sdk/src/errors/` |
| Add an export format | `proviso-api/src/modules/exports/` |
| Add a screen | `proviso-web/src/app/` for the route, `features/` for the content |
| Change a money rule | `proviso-contracts/contracts/org/src/`, with approval, then a `Decision.md` entry |

## Naming

| Item | Style | Example |
|---|---|---|
| Rust files and functions | `snake_case` | `submit_delivery` |
| TypeScript files | `kebab-case` | `budget-card.tsx` |
| Components and types | `PascalCase` | `BudgetCard` |
| Database names | `snake_case`, plural tables | `purchase_orders` |
| Unit tests | Beside the source | `amounts.test.ts` |

Use the product's words everywhere: budget, order, delivery, seller, receiver, arbiter. Do not mix in "vendor", "supplier" or "buyer's agent".
