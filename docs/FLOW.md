# Flow: how data moves

Shows how user data crosses the web app, API, sign-in, contract and screen state. Rules are in `ARCHITECTURE.md`.

## 1. The whole system

```mermaid
flowchart TB
  subgraph Browser
    UI[Screens]
    Q[TanStack Query cache]
    SDK[proviso-sdk]
    WAL[User wallet<br/>holds the key]
  end
  subgraph Server
    API[proviso-api]
    IDX[Indexer]
    DB[(PostgreSQL)]
    OBJ[(Private files)]
  end
  subgraph Stellar
    RPC[RPC server]
    ORG[Org contract]
    TOK[USDC contract]
  end
  UI --> Q
  Q -->|names, documents, lists| API
  Q -->|balances and order state| SDK
  UI -->|build action| SDK
  SDK -->|ask to sign| WAL
  SDK -->|signed transaction| RPC
  RPC --> ORG
  ORG --> TOK
  RPC -->|events| IDX
  IDX --> DB
  API --> DB
  API --> OBJ
```

**Two separate paths:**
- **Money:** screen → SDK → wallet → RPC → contract. The API is not involved.
- **Private data:** screen → API → database or files. The chain sees only a hash.

## 2. Where each kind of data goes

| Data | Browser | API database | Files | On-chain (public) |
|---|---|---|---|---|
| Private key | In the wallet only | Never | Never | Never |
| Wallet address | Yes | Yes | No | Yes |
| Name, email | Yes | Yes | No | Never |
| Item descriptions, notes | Yes | Yes | No | Salted hash only |
| Quotes, photos | While viewing | Hash and location | Yes | Hash only |
| Quantities, prices, budgets | Yes | Copy | No | Yes |
| Approvals, deliveries | Yes | Copy | No | Yes |
| Session | HTTP-only cookie | Session record | No | Never |

Anyone can see amounts and addresses on-chain. The interface must say so.

## 3. Sign-in

```mermaid
sequenceDiagram
  actor U as User
  participant W as Web
  participant K as Wallet
  participant A as API
  U->>W: Connect wallet
  W->>A: POST /auth/challenge (address)
  A-->>W: Challenge signed by API sign-in key
  W->>W: Check challenge is for our site
  W->>K: Ask to sign
  K-->>W: Signed challenge
  W->>A: POST /auth/token
  A->>A: Check signatures, expiry, single use
  A-->>W: HTTP-only session cookie
  W->>A: GET /me/tasks
```

- The challenge is never sent to the network and cannot move money.
- The API sign-in key only signs challenges. Its account holds no funds and has no contract role.
- The session gives access to private data. **It never authorizes a contract action.** Each of those needs its own wallet signature.
- If the user switches wallet account, end the session and clear cached data.
- Protect requests that change data with same-site cookies and an origin check.

## 4. Create a purchase request

```mermaid
sequenceDiagram
  actor R as Requester
  participant W as Web and SDK
  participant A as API
  participant C as Org contract
  participant I as Indexer
  R->>W: Lines, seller, documents
  W->>A: Upload documents
  W->>A: POST draft (private details)
  A-->>W: salt and metadata_hash
  W->>W: Recalculate hash, stop if different
  W->>C: submit_po, signed by wallet
  C-->>I: po_submitted event
  I->>I: Link order to draft by hash
  W->>C: Reread order
```

Nothing is reserved yet. If signing is cancelled, only a private draft exists.

## 5. Approve and reserve

```mermaid
flowchart TD
  A[Approver opens request] --> B[SDK reads order and budget from contract]
  B --> C[Approver signs]
  C --> D{Allowed to approve<br/>and not expired?}
  D -->|No| E[Fails, nothing changes]
  D -->|Yes| F{Enough active approvals?}
  F -->|No| G[Save approval, stay Pending]
  F -->|Yes| H{Enough available budget?}
  H -->|No| E
  H -->|Yes| I[Available goes down<br/>Reserved goes up<br/>Order is Approved]
```

## 6. Seller checks the money

```mermaid
flowchart TD
  S[Seller opens order link] --> H{Contract code hash<br/>is a known release?}
  H -->|No| X[Warn and block acknowledge]
  H -->|Yes| T{Token on known list?}
  T -->|No| X
  T -->|Yes| O{Order Approved<br/>and names this seller?}
  O -->|No| X
  O -->|Yes| M{Private details<br/>match the hash?}
  M -->|No| X
  M -->|Yes| P{Payout account<br/>can receive token?}
  P -->|No| Y[Show how to fix it]
  P -->|Yes| K[Show money is reserved<br/>allow acknowledge]
```

The hash, token, order and payout checks read from the chain, not the API.

## 7. Deliver and pay

```mermaid
sequenceDiagram
  actor S as Seller
  actor R as Receiver
  participant A as API
  participant C as Org contract
  participant T as USDC contract
  participant I as Indexer
  S->>A: Upload photo
  A-->>S: File hash
  S->>C: submit_delivery (claimed 10, hash)
  C-->>I: delivery_submitted
  R->>A: View photo through short-lived link
  R->>C: review_delivery (accepted 8)
  C->>C: Reserved down 400, Spent up 400
  C->>T: Transfer 400 to payout account
  C-->>I: delivery_reviewed, payment_made
  I->>A: Update records
```

If the transfer fails, the whole review is undone.

## 8. When something is contested

```mermaid
flowchart TD
  D[Delivery submitted] --> R{Receiver reviews?}
  R -->|Accepts all| F[Final]
  R -->|Accepts some or none| C[Contest window]
  R -->|Silent past window| E[Seller may escalate]
  C -->|Window ends| F
  C -->|Seller contests| V[Escalated]
  E --> V
  V -->|Arbiter decides| F
  V -->|Admin pays full claim| F
  V -->|Seller drops it| F
  V -->|Nobody acts| L[Contested money stays locked]
```

## 9. Open a private document

```mermaid
sequenceDiagram
  actor U as User
  participant A as API
  participant C as Org contract
  participant O as Private files
  U->>A: GET document link (session cookie)
  A->>A: Check session and order access
  A->>C: Recheck role or order party
  alt Allowed
    A->>A: Write audit log
    A-->>U: Link valid for up to 5 minutes
    U->>O: Download
    U->>U: Compare file hash
  else Not allowed
    A-->>U: 404, without confirming it exists
  end
```

## 10. Chain data into the database

```mermaid
flowchart LR
  P[Saved position] --> R[Read next events]
  R --> D{Seen before?}
  D -->|Yes| S[Skip]
  D -->|No| T[One database transaction:<br/>save event, update rows,<br/>save position]
  T --> P
  S --> P
  R -->|Position too old| B[Mark data stale<br/>rebuild from contract]
  B --> P
```

## 11. State in the web app

| State | Lives in | Source of truth |
|---|---|---|
| Balances, order status, allowed actions | TanStack Query, read through the SDK | Contract |
| Lists, names, timeline, tasks | TanStack Query, read from the API | API, which may lag |
| Filters, tabs, selected order | URL | URL |
| Form input | The form component | User |
| Transaction progress | The action component | Network |
| Session | HTTP-only cookie | API |
| Theme | `localStorage` | Browser |

Never put balances, roles, private details or session tokens in `localStorage`.

### One transaction

```mermaid
stateDiagram-v2
  [*] --> Building
  Building --> Simulating
  Simulating --> Failed: contract error
  Simulating --> AwaitingSignature
  AwaitingSignature --> Cancelled: user declines
  AwaitingSignature --> Submitted
  Submitted --> Confirmed
  Submitted --> Failed: rejected
  Submitted --> Unknown: no answer in time
  Unknown --> Confirmed: found by hash
  Unknown --> Failed: expired and not found
  Confirmed --> Refreshed: reread contract, then refresh API data
```

**Unknown is not failed.** Look the transaction up by its hash. Never resend automatically.

Query keys start with network, contract and account, so data from one account never appears under another.

## 12. What the user sees when a part fails

| Failure | Still works | Not available |
|---|---|---|
| API down | Contract reads and actions through the SDK | Names, documents, lists, notifications |
| Indexer behind | Order detail from the contract | Up-to-date lists. Show "updating" |
| RPC down | Private data already stored | All money actions |
| Files down | Everything except documents | Viewing or uploading proof |
| Wallet locked | Viewing | Signing |
| Database lost | Money is unaffected | Private details until restored from backup |

When the API is down, the order ID and amounts still show, but descriptions cannot be verified. Warn the user before they sign.
