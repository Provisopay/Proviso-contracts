# Runbook: move an organization to a new contract

Task: H-05. Design: `ARCHITECTURE.md` sections 5.5 to 5.8, 6.5 and 12.1 row 3. Decision: D-002.

Proviso contracts cannot be upgraded. If a live contract has a bug, the only way out is to freeze it, settle every open order, withdraw the money and deploy a new contract. This runbook lists the steps. It contains no scripts and no addresses.

Every function named here exists in `contracts/org/src/lib.rs`. Role names come from `ARCHITECTURE.md` section 5.2. Error numbers come from `contracts/org/src/errors.rs`. The interface is not frozen until C-03 and the contract is a scaffold until C-15, so the error named for each failure is the expected one. Confirm each during the testnet practice, and check both files before a real move.

Practice this on testnet before any mainnet deployment. Do not practice on a contract that holds real money.

## 1. When to move

Move when one of these is true:

| Trigger | Example |
|---|---|
| A bug in the contract can lose, lock or misdirect money | An audit finding, a failed property test on the deployed code hash, or a custody mismatch alert |
| A bug blocks a normal action with no workaround | A valid delivery cannot be reviewed |
| A security problem in the organization's keys | An Admin or Finance key is stolen. See `incidents.md` (H-06) first; it may be enough to change members with `set_member` |
| The organization needs a function that only a newer release has | A release with a new rule the organization wants |

Do not move for a bug that only affects the API, indexer or web app. Fix those off-chain. The contract is the authority on money; the rest can be rebuilt from contract views.

## 2. Who decides

| Decision | Who | How to record it |
|---|---|---|
| Whether to move | An Admin of the organization. Proviso maintainers advise; they hold no key that can move money | A dated note with the reason, the old address and the new address |
| When to freeze | The same Admin | The `frozen_set` event on-chain |
| Which new release to deploy | Proviso maintainers name the release and its code hash. The Admin accepts it | The release tag and code hash in the decision note |
| Whether to wait for a locked order or proceed without it (section 7) | An Admin and Finance together | Added to the decision note |

Nobody at Proviso can freeze, settle or withdraw for the organization. Only its members can sign.

Before starting, confirm the organization has enough people. Every step below names a role. Withdrawal needs a Finance member and a different Admin. Do not remove anyone from the old contract until it is empty. A receiver who loses the role cannot review, and that blocks settlement.

## 3. Steps in order

Do the steps in this order. Each step has a check. Do not start the next step until the check passes.

If the bug threatens money that is not reserved (unallocated or available), do steps 1, 5 and 6 first for that money, then come back to steps 2 to 4. Freeze does not block deallocation or withdrawal, so this is always possible.

### Step 1. Freeze the old contract

| Item | Value |
|---|---|
| Role | Admin |
| Function | `set_frozen(caller, true)` |
| What it does | Blocks `deposit`, `allocate`, `submit_po` and `approve_po`. Nothing else. See section 5.8 |
| Check | `config()` returns `frozen = true`. A test `submit_po` by a Requester fails with error 46 `Frozen` |
| If it fails | Error 1 `NotAuthorized`: the caller is not an Admin. Check with `member(caller)`. If no Admin key works, this is an incident, not a move. Stop and follow `incidents.md` |

Freezing is safe and reversible. If the move is called off, the Admin calls `set_frozen(caller, false)`.

### Step 2. Tell members and sellers

| Item | Value |
|---|---|
| Role | Admin or Finance, off-chain |
| Function | None |
| What to send | The templates in section 9. Fill in the blank fields. Send nothing private |
| Check | Every member and every seller on an Approved or Active order has been told. Get the order list from the indexer, then confirm each with `po(po_id)`. The contract cannot list orders |
| If it fails | A seller cannot be reached: continue. The rules in step 3 still let the order settle or close. Note the order ID in the decision note |

Tell sellers before cancelling anything. A seller who checked the reserve may have started producing goods.

### Step 3. Settle every open order

Work through every order that is Pending, Approved or Active. Use the tables in section 4 to pick the exit for each state. The goal is that every order is Closed, Rejected or Cancelled, and every budget shows `reserved = 0`.

| Item | Value |
|---|---|
| Role | Depends on the state. See section 4 |
| Function | See section 4 |
| Check | For each order, `po(po_id)` returns `status` of `Closed`, `Rejected` or `Cancelled`. For each budget, `budget(budget_id)` returns `reserved = 0` |
| If it fails | See the "If it fails" column in section 4. If an order stays open because an arbiter is silent, go to section 7 |

Finance cannot force an Active order closed before its deadline. `close_po` needs the deadline to have passed and no unresolved delivery. Until then only the seller can end it. Plan the move around the latest deadline, or ask the seller to close. Do not call `extend_deadline` during a move; it only delays closing.

### Step 4. Settle remaining sellers' money

Check every Closed order for an expected refund. Refunds are voluntary and the contract cannot force them. Ask now, while the seller still sees the old contract. A refund after the move still works. See section 8.

### Step 5. Move budgets back to unallocated

| Item | Value |
|---|---|
| Role | Finance |
| Function | `deallocate(caller, budget_id, amount)` for each budget, with `amount` equal to its `available` |
| Check | `budget(budget_id)` returns `available = 0` and `reserved = 0` for every budget. `treasury()` returns `unallocated = custody` |
| If it fails | Error 42 `InsufficientBudget`: the amount is above `available`. Reread `budget(budget_id)` and use the exact value. Error 46 `Frozen` would mean the code disagrees with section 5.8. Report it and stop |

Then call `set_budget_active(caller, budget_id, false)` for each budget. This is optional under a freeze, but it makes the old contract's state clear to anyone who reads it later.

### Step 6. Withdraw

Two different people sign. The requester cannot be the approver.

| Item | Value |
|---|---|
| Role | Finance requests. An Admin who is not the requester approves |
| Function | `request_withdrawal(caller, to, amount)` returns an ID. Then `approve_withdrawal(caller, withdrawal_id)` |
| Where to send it | An account the organization controls, not the new contract. Step 8 deposits from that account. Tokens sent straight to a contract address are not counted until someone calls `reconcile()` |
| Check | `withdrawal(withdrawal_id)` returns `done = true`. `treasury()` returns `unallocated = 0` and `custody = 0`. The old contract's token balance, read from the token contract, is 0 |
| If it fails | Error 2 `RoleConflict`: the approver is the requester. Use a different Admin. Error 43 `InsufficientUnallocated`: an amount is above `unallocated`; reread `treasury()`. Error 45 `WithdrawalDone`: already paid; check `withdrawal(withdrawal_id)`. The transfer reverts if the `to` account cannot hold the token; fix that account and request again |

If the token balance is above `custody` after withdrawal, someone sent tokens straight to the contract. Anyone calls `reconcile()`, then repeat this step for the amount it credited.

### Step 7. Deploy the new contract

| Item | Value |
|---|---|
| Role | Proviso maintainer deploys. The organization's Admin is named in the constructor |
| Function | `__constructor(admin, token, tiers, inspection_secs, contest_secs)` runs on deployment |
| Check | The deployed code hash matches the published release. The token is the same token as the old contract. `config()` on the new contract returns the intended tiers and windows and `frozen = false`. `member(admin)` returns the Admin role |
| If it fails | Deployment reverts if the constructor rejects its input: error 23 `InvalidTiers` or 24 `InvalidWindow`. Fix the input and deploy again. A wrong code hash means the wrong build; do not use it |

Record the new address and code hash in `deployments/testnet.json` or, after approval, `deployments/mainnet.json`. Register the new contract with the API so sellers' pages verify it. Keep the old address indexed until its custody is 0 and no order is open.

### Step 8. Set up members, budgets and rules

| Item | Value |
|---|---|
| Role | Admin for members and rules. Finance for budgets. The deposit comes from the account that received step 6 |
| Function | `set_member(caller, member, roles)` for each member. `set_config(caller, tiers, inspection_secs, contest_secs)` only if the constructor values need changing. `deposit(from, amount)`. `create_budget(caller, name_hash)` for each budget, reusing the same `name_hash` so the API can match names. `allocate(caller, budget_id, amount)` for each budget |
| Check | `member(address)` returns the expected roles for every member. `budget(budget_id)` shows the intended `allocated` and `available`. `treasury()` shows `custody = unallocated + sum(available)` |
| If it fails | Error 4 `InvalidRoles`: the role bits are wrong; see `role` in `types.rs`. Error 3 `LastAdmin`: you tried to remove the only Admin. Error 41 `BudgetInactive` or 40 `BudgetNotFound`: wrong ID; budget IDs on the new contract start again from the beginning |

Budget IDs and order IDs are not carried over. Old order IDs refer to the old contract only.

### Step 9. Check balances and unfreeze nothing

| Item | Value |
|---|---|
| Role | Finance and Admin, each reading independently |
| Function | `treasury()`, `budget(budget_id)`, `config()` and `member(address)` on both contracts |
| Check | Old contract: `custody = 0`, token balance 0, every order Closed, Rejected or Cancelled, `frozen = true`. New contract: `custody` equals the amount deposited, every budget has `reserved = 0` and `spent = 0`, `allocated = available` |
| If it fails | A mismatch on the old contract means an order or a refund was missed. Go back to section 4 or section 8. A mismatch on the new contract before any order is a deployment or setup error. Do not submit orders until it is explained |

Leave the old contract frozen for good. Never call `set_frozen(caller, false)` on it after the move.

## 4. Exit for every state

These tables follow section 5.8: freeze blocks deposits, allocations, submissions and approvals, and nothing else. Every exit below stays open under a freeze.

### Order states

| Order state | Money held | Exit | Role | Function | Check | If it fails |
|---|---|---|---|---|---|---|
| Pending | Nothing reserved | Reject | Approver | `reject_po(caller, po_id)` | `po(po_id)` shows `Rejected` | Error 61 `WrongPoStatus`: already left Pending; reread |
| Pending | Nothing reserved | Cancel | Own requester or Finance | `cancel_po(caller, po_id)` | `po(po_id)` shows `Cancelled` | Error 1 `NotAuthorized`: wrong caller |
| Pending | Nothing reserved | Let it expire | Nobody | None. After `approval_expires_at` it cannot be approved, and `approve_po` is blocked by the freeze anyway | `po(po_id)` still shows `Pending`, nothing reserved | Harmless. It holds no money. Prefer reject or cancel so the record is clean |
| Approved | Total reserved | Seller declines | Seller | `decline_po(seller, po_id)` | `po(po_id)` shows `Cancelled`; the budget's `reserved` fell by the total | Seller does not act: use cancel |
| Approved | Total reserved | Buyer cancels | Own requester or Finance | `cancel_po(caller, po_id)` | `po(po_id)` shows `Cancelled` | Error 61 `WrongPoStatus`: the seller acknowledged first; treat as Active |
| Approved | Total reserved | Seller goes ahead | Seller | `acknowledge_po(seller, po_id)` | `po(po_id)` shows `Active` | Error 65 `DeadlinePassed`: the seller cannot acknowledge; cancel instead. Then settle as Active |
| Active | Total minus paid reserved | Seller delivers and is paid, then closes | Seller, Receiver | `submit_delivery`, `review_delivery`, then `seller_close` or `close_po` | `po(po_id)` shows `Closed`; `paid` matches accepted items | See delivery states below |
| Active | Total minus paid reserved | Seller closes now | Seller | `seller_close(seller, po_id)` | `po(po_id)` shows `Closed`; unpaid amount returned to the budget | Seller does not act: wait for the deadline |
| Active | Total minus paid reserved | Finance closes after the deadline | Finance | `close_po(caller, po_id)` | `po(po_id)` shows `Closed`; budget `reserved` fell by the unpaid amount | Error 66 `DeadlineNotPassed`: wait, or ask the seller to close. Error 82 `DeliveryUnresolved`: settle the delivery first |
| Closed | Nothing reserved. Paid money is with the seller | No exit needed | Nobody | None. `refund` stays possible; see section 8 | `po(po_id)` shows `Closed` | Nothing to fail |
| Rejected | Nothing | No exit needed | Nobody | None | `po(po_id)` shows `Rejected` | Nothing to fail |
| Cancelled | Nothing | No exit needed | Nobody | None | `po(po_id)` shows `Cancelled` | Nothing to fail |

Unpaid reserved money leaves Approved or Active only by payment to the seller or release to the same budget, in the same transaction. No step here moves it anywhere else.

### Delivery states

A delivery belongs to an Active order. An order can close only when its last delivery is Final, or Contestable with the window passed. Only one delivery can be unresolved at a time.

| Delivery state | Exit | Role | Function | Check | If it fails |
|---|---|---|---|---|---|
| Submitted | Receiver reviews. All accepted gives Final; otherwise Contestable | Assigned receiver | `review_delivery(receiver, po_id, accepted, review_hash)` | `delivery(po_id, number)` shows `Final` or `Contestable`; `po(po_id).paid` rose by the accepted value | Error 1 `NotAuthorized`: the receiver lost the role or is no longer assigned. Admin calls `reassign_receiver(caller, po_id, receiver)` to a member who is not the requester or an approver. A transfer failure on the payout account reverts; seller fixes it or calls `set_payout` |
| Submitted | Receiver silent past the inspection window | Seller | `escalate(seller, po_id)` | `delivery(po_id, number)` shows `Escalated` | Error 84 `InspectionStillOpen`: wait for `inspection_ends_at`. Late reviews are still allowed until the seller escalates |
| Submitted | Seller gives up the claim | Seller | `seller_close(seller, po_id)` | Delivery `Final` at its current accepted amounts; order `Closed` | Seller does not act: the receiver reviews instead |
| Contestable | Window passes | Nobody | None. After `contest_ends_at` it counts as Final without a transaction | `delivery(po_id, number).contest_ends_at` is in the past | Nothing to fail |
| Contestable | Seller contests in time | Seller | `escalate(seller, po_id)` | Shows `Escalated` | Error 85 `ContestWindowClosed`: too late; the delivery is Final already |
| Contestable | Seller moves on | Seller | `submit_delivery` waives the contest, or `seller_close` | Previous delivery `Final` | Error 65 `DeadlinePassed` on `submit_delivery`: no new delivery after the deadline, which is what a move wants. Wait out the window instead |
| Escalated | Arbiter rules | Arbiter | `resolve(arbiter, po_id, accepted, ruling_hash)` | Shows `Final`; `paid` rose by the increase only | Error 83 `InvalidQuantities`: `accepted` must be between what is already accepted and what was claimed. Arbiter silent: section 7 |
| Escalated | Admin pays the contested items | Admin who did not request the order | `raise_acceptance(caller, po_id, accepted)` | Shows `Final` only if the full claim is now paid; otherwise stays `Escalated` with a higher `accepted` | Error 2 `RoleConflict`: this Admin requested the order; use another Admin. Partial raise: seller then calls `drop_dispute` |
| Escalated | Seller drops the dispute | Seller | `drop_dispute(seller, po_id)` | Shows `Final` at the current accepted amounts | Seller does not act: section 7 |
| Escalated | Seller closes the order | Seller | `seller_close(seller, po_id)` | Delivery `Final`, order `Closed` | Seller does not act: section 7 |
| Escalated | Replace a silent arbiter, then resolve | Admin proposes, seller accepts, new arbiter rules | `propose_arbiter(caller, po_id, arbiter)`, `accept_arbiter(seller, po_id, arbiter)`, then `resolve` | `po(po_id).arbiter` is the new address; then as for "Arbiter rules" | Error 86 `ArbiterMismatch`: the seller named a different address than the proposal. Error 25 `InvalidAddress`: the proposed arbiter is the seller or a member |
| Final | None needed | Nobody | None. The order can close | Shows `Final` | Nothing to fail |

## 5. Settlement under a freeze

Everything in section 4 works while frozen. The contract must not return error 46 `Frozen` for any of those functions. If it does, the code disagrees with section 5.8. Stop, report it as a bug, and treat the move as section 10 until it is explained.

## 6. The move waits on deadlines

The only thing a buyer cannot force is closing an Active order before its deadline. The freeze stops new orders, so the longest remaining deadline sets the earliest date the old contract can be empty. Read `po(po_id).delivery_deadline` for every Active order and plan for the latest one. Sellers can shorten this by closing early. Nothing else can.

## 7. Escalated delivery with a silent arbiter

This is the one state that can block the move with nobody at fault except the arbiter. Section 6.5 gives three ways out. Try them in order.

| Way out | Who acts | Functions | Result |
|---|---|---|---|
| 1. Replace the arbiter | Admin and seller agree on a new one | `propose_arbiter`, `accept_arbiter`, then the new arbiter calls `resolve` | Delivery Final; order can close |
| 2. Buyer pays the contested items | An Admin who did not request the order | `raise_acceptance` for part or all of the claim. If part, the seller then calls `drop_dispute` | Delivery Final |
| 3. Seller gives up the rest | Seller | `drop_dispute` or `seller_close` | Delivery Final at current accepted amounts |

If both sides refuse all three, the contested money stays locked in that order's reserve. There is no timeout, on purpose (D-005 and section 6.5). Nobody, including Proviso, can release it.

Then the Admin and Finance choose:

| Choice | What to do | Cost |
|---|---|---|
| Wait | Keep the old contract frozen and keep trying the three ways out. Do steps 5 to 9 for everything else only when the order closes | The move is delayed for as long as the standoff lasts |
| Proceed without it | Do steps 5 to 9 for every other budget and for this budget's `available`. `deallocate` takes only `available`, so the locked `reserved` stays on the old contract. Keep the old contract indexed, keep its members in place, and keep the Admin, Finance and seller keys for it | Two contracts stay live. When the standoff ends, the unpaid part returns to the old budget's `available`. Finance then calls `deallocate`, and Finance plus a different Admin withdraw it, as in steps 5 and 6 |

Record the choice and the order ID in the decision note. Before the move, tell sellers that this limit exists. Section 6.5 requires that they see it before acknowledging.

## 8. A refund sent to the old contract after the move

A seller can refund after an order is closed, and a freeze never blocks it. The seller calls `refund(seller, po_id, amount)` on the contract that holds the order, which is the old one. The money goes to the order's own budget on the old contract: `spent` falls, `available` rises, `custody` rises. It never reaches the new contract by itself.

Recover it with the same steps as a normal withdrawal:

| Step | Role | Function | Check |
|---|---|---|---|
| 1 | Finance | `deallocate(caller, budget_id, amount)` on the old contract, amount equal to the refund | `budget(budget_id).available = 0` |
| 2 | Finance | `request_withdrawal(caller, to, amount)` on the old contract, to the organization's account | Returns an ID |
| 3 | A different Admin | `approve_withdrawal(caller, withdrawal_id)` | `withdrawal(withdrawal_id).done = true`; `treasury().custody = 0` |
| 4 | The organization's account | `deposit(from, amount)` on the new contract, then Finance calls `allocate` to the matching budget | New contract `treasury()` and `budget()` rose by the amount |

Error 67 `RefundTooLarge` means the seller tried to refund more than was paid. Ask for the right amount.

If the seller instead sends tokens straight to the new contract address, nothing records them. Anyone calls `reconcile()` on the new contract, and the surplus is credited to `unallocated`. Then Finance allocates it to a budget. Do not ask sellers to do this; a plain `refund` on the old contract leaves a clearer record.

For this reason, keep the old contract's address registered in the API for as long as any seller might refund. Watch `treasury().custody` on the old contract. Any rise after the move is a refund to recover.

## 9. Notice templates

Fill every blank. Send no names of goods, no prices, no descriptions and no private documents. Order IDs and contract addresses are already public on-chain.

### Notice to members

```
Subject: [Organization] is moving to a new Proviso contract

What is happening
We are moving our purchasing contract from
  old address: [old contract address]
to
  new address: [new contract address]
Reason: [short reason, no private details]
Decided by: [role, not name] on [date]

What this means for you
- The old contract is frozen from [date and time, with time zone].
- New orders cannot be submitted or approved on the old contract.
- Open orders still settle on the old contract. Receivers: keep reviewing
  deliveries on your assigned orders. Do not wait for the move.
- Approvers: orders still Pending on [date] will be rejected or cancelled.
  Requesters can resubmit them on the new contract after [date].
- Your roles on the new contract: [same as before / listed below].

Dates
- Freeze: [date]
- Last deadline of an open order: [date]
- New contract ready for orders: [date]

Who to ask
[role or team, and how to reach them]
```

### Notice to sellers

```
Subject: Change of contract for your order [order ID] with [organization]

What is happening
[Organization] is moving to a new purchasing contract.
Your order [order ID] stays on the current contract at
  [old contract address]
until it is closed. Nothing about your order changes: the reserved
amount, the deadline and the payment rules stay the same.

What you can still do on this order
- Deliver and be paid as normal, until the deadline [date].
- Close the order yourself at any time if you will not deliver.
- Contest a review, or escalate if the receiver does not respond.
- Refund after closing. Send refunds to this order on the current
  contract, not to the new address.

What you cannot do
- Receive a new order on this contract. New orders will come from
  [new contract address] after [date]. Check its code hash on the
  seller page before you acknowledge one.

If you have an open dispute
The arbiter for your order is unchanged. If the arbiter does not respond,
you can accept a replacement arbiter proposed by [organization], accept a
partial payment, or drop the dispute. If none of these happens, the
contested amount stays locked. No one can release it by waiting.

Dates
- Contract frozen: [date]
- Your delivery deadline: [date]

Who to ask
[role or team, and how to reach them]
```

## 10. When the bug affects settlement itself

Everything above assumes that the functions which pay or release money still work. If the bug is in those, be honest about what is left.

| What is broken | What still works | What to do | What cannot be done |
|---|---|---|---|
| Payment, meaning `review_delivery`, `resolve` or `raise_acceptance` (the shared internal payment path from section 5.9) | `seller_close`, `drop_dispute`, `close_po` after the deadline, `deallocate`, withdrawal | Ask the seller to call `seller_close`, or wait for the deadline and call `close_po` with nothing unresolved. The unpaid amount returns to the budget. Then deallocate and withdraw, and pay the seller from the organization's account or with a new order on the new contract. This needs the seller's trust, because the contract no longer pays them for accepted goods | Nobody can pay the seller from the old contract |
| Release on close, meaning `seller_close`, `close_po`, `cancel_po` or `decline_po` do not return unpaid money | Payment, if it works. `deallocate` and withdrawal of `available` and `unallocated` | Pay sellers for everything they deliver, so as little as possible stays reserved. Move `available` and `unallocated` out with steps 5 and 6 | Reserved money that cannot be paid or released is locked in the old contract for good |
| `deallocate` or withdrawal | Settlement of orders | Settle every order so sellers are paid | Money in `available` or `unallocated` is locked in the old contract for good |
| The bug lets money leave wrongly | Everything that is not broken | Speed matters. Freeze, then move `unallocated` and `available` out first (steps 1, 5, 6). Ask sellers to close and be paid as fast as possible. Reserved money is exposed until each order closes | Nothing can stop a transfer the contract itself allows |

State these plainly to the organization:

- There is no upgrade function and no admin override. This is by design (D-002). Proviso cannot add one after deployment.
- Nobody at Proviso, no maintainer and no Stellar operator can move tokens out of the contract. Only the contract's own functions can.
- Some tokens let the issuer claw back or freeze balances. Proviso does not control the issuer and has no agreement with one. Do not plan on it.
- Locked money stays visible in `treasury()` and `budget()` forever. Record the amount, the order IDs and the reason in the decision note.

Freeze first, even when settlement is broken. The freeze stops new reservations, so the amount at risk stops growing while people decide.

## 11. After the move

| Item | Who | Check |
|---|---|---|
| Old contract stays frozen | Admin | `config().frozen = true`, and nobody calls `set_frozen(caller, false)` |
| Old contract is watched | Indexer, Finance | Alert if `treasury().custody` rises (a refund) or if any order is still open |
| Members on the old contract stay until it is empty | Admin | Do not call `set_member` with zero roles on the old contract while any order is open |
| Decision note is complete | Admin | Reason, dates, addresses, code hash, locked amounts if any, and the names of the roles that signed |
| Evidence for H-05 | Maintainer | The section 4 table, the check outputs from step 9, and the testnet addresses |
