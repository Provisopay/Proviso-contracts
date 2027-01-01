# Plan: close the event and data gaps

**Status: approved by the owner on 2027-01-01.** Steps 1 to 3 are prepared. Steps 4 and 5 wait for C-03.

Fix these before C-03 freezes the interface. Afterwards, each event change needs a version bump, and contracts already deployed can never gain the missing fields.

## Summary

| # | Gap | Fix | Repos |
|---|---|---|---|
| 1 | `raise_acceptance` has no event for the new accepted quantities | Add `acceptance_raised` | contracts, sdk |
| 2 | `payment_made` has no delivery number, but `payments.delivery_number` is required | Add `number` to the event | contracts, sdk |
| 3 | Organization and budget names sit in tables described as rebuildable from the chain | Move names to private tables | api |
| 4 | Three events that change a budget do not carry its resulting balances | Add the balances | contracts, sdk |
| 5 | How a budget's `name_hash` is made is not defined | Use a salted hash, as orders do | contracts docs, sdk, api |

Gaps 4 and 5 were found while writing this plan.

## 1. Report raised acceptance

**Problem.** Admin can pay more of an escalated claim. `delivery_reviewed` and `delivery_resolved` report accepted quantities, but nothing does so for this action. The indexer sees a payment and cannot tell which lines it covers.

**Change** in `contracts/org/src/events.rs`:

```rust
pub struct AcceptanceRaised {
    #[topic]
    pub po_id: u64,
    #[topic]
    pub number: u32,
    /// Total accepted per line for this delivery, not the increase.
    pub accepted: Vec<u64>,
    pub version: u32,
}
```

- `accepted` holds totals, so processing the event twice gives the same result. Define it the same way in `DeliveryReviewed` and `DeliveryResolved`.
- If every line equals its claim, the delivery is Final. Otherwise it stays Escalated.

**Rejected:** reusing `delivery_resolved`. The timeline would show an arbiter ruling that never happened.

## 2. Link each payment to its delivery

**Problem.** `payments` has a required `delivery_number` and a foreign key to `deliveries`. The event does not supply it. Guessing from nearby events is fragile.

**Change:** add `pub number: u32` to `PaymentMade`, as data rather than a topic. Every payment comes from `pay_accepted()`, which always acts on one delivery, so the value always exists.

**Rejected:** making the column optional. That weakens goal G5, tracing every payment to its receipt.

## 3. Keep private names out of rebuildable tables

**Problem.** `chain.ts` says all its tables can be rebuilt and only the indexer may write them. But:

- `orgs.name` is typed in by a user and is not on-chain.
- `budgets.name` is private. The chain holds only a hash.
- `POST /orgs` must save a name, which would break rule A3.
- `po_drafts` and `documents` reference `orgs`, so emptying the chain tables (A-09) would fail or delete private data.

**Change** in `proviso-api/src/db/schema/`:

| Table | File | Columns |
|---|---|---|
| `org_profiles` (new) | `private.ts` | `contract_id` PK, `name`, `registered_by`, `created_at` |
| `budget_names` (new) | `private.ts` | (`contract_id`, `name_hash`) PK, `name`, `salt`, `created_by`, `created_at` |
| `orgs` | `chain.ts` | Remove `name`. Reference `org_profiles` |
| `budgets` | `chain.ts` | Remove `name`. Keep `name_hash` |
| `po_drafts`, `documents` | `private.ts` | Reference `org_profiles` instead of `orgs` |

- Chain tables may reference private tables, never the reverse. Emptying chain tables then cannot touch private data.
- `POST /orgs` writes `org_profiles`. The indexer creates the `orgs` row.
- If no name matches a budget's hash, show "Budget 3", not an error.
- No migration exists yet, so this costs only a schema edit today.

**Limit:** an organization's name has no on-chain proof. The seller page must not present it as verified.

## 4. Carry resulting balances

**Problem.** Architecture 5.10 says money events carry the resulting budget balances so the indexer can check its totals. `PoReserved`, `PoCancelled` and `PoClosed` do not.

**Change:**

| Event | Add |
|---|---|
| `PoReserved` | `available`, `reserved` |
| `PoCancelled` | `budget_id`, `available`, `reserved` |
| `PoClosed` | `budget_id`, `available`, `reserved` |

`PaymentMade` and `Refunded` already carry the balances they change. Cancelling a Pending order releases 0 and reports unchanged balances.

**Rejected:** also emitting `budget_changed` each time. It adds a second event to every action, before C-02 has measured the limits.

## 5. Define the budget name hash

**Problem.** `create_budget` takes a `name_hash`, but no document says how to make it. A plain hash of "Marketing" is easy to guess, which D-018 set out to prevent.

**Change:**

```
name_hash = SHA-256( canonical_json({ version, salt, name }) )
```

- Use the same RFC 8785 rules and 32-byte random salt as order details, with shared test vectors.
- The API stores the name and salt and returns the hash. The SDK recalculates it before the user signs.
- This needs a new route, such as `POST /orgs/:id/budget-names`.

## Order of work

Each step is its own pull request.

1. **Decide.** Approve this plan. Add decision entries for the private-name tables and the budget name hash.
2. **Contracts** (C-05): `events.rs`, then `ARCHITECTURE.md` 5.10, 7.2, 7.3 and 7.5.
3. **API schema** (A-02): the table changes above. Done as scaffold work. Feature code still waits for V-07.
4. **SDK** (S-06, S-07): event decoding and the budget name hash, after C-03 and the spec.
5. **Indexer** (A-08, A-09): uses the new fields.

Steps 2 and 3 do not depend on each other.

## Checks

| Check | Task |
|---|---|
| Raising 8 to 9 emits `acceptance_raised` with 9 and `payment_made` with the right delivery number | C-12 |
| An order with two deliveries (S03) produces payments numbered 1 and 2 | C-16 |
| Balances in each event equal the budget view after the action | C-17 |
| Processing an event twice changes nothing | A-08 |
| Emptying and rebuilding chain tables leaves names, drafts and documents intact | A-09 |
| Budget name hash matches the shared vectors in SDK and API | S-07 |
| The largest order still fits network limits with the extra fields | C-02 |

## Approval needed

These paths are locked in `Constraints.md`:

- `contracts/org/src/events.rs`
- `proviso-api/src/db/schema/**`
- `proviso-sdk/src/hash/**` (later, in step 4)

## Effect on money and access

No change to who can act, what is paid or when. Events and private storage only.
