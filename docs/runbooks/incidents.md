# Incident and lost-key plan

Roadmap task H-06. Sources: `ARCHITECTURE.md` sections 5.2, 5.4, 5.5, 5.8, 7.4, 7.5, 8, 10 and 12.1; `FLOW.md` sections 3 and 12; `PRD.md` section 6; `SECURITY.md`.

This plan is for the people who run a Proviso deployment and for the organizations that use it. It says what to do when an alert fires or a key is lost or stolen. It also says what nobody can do.

**Status:** the contract is still a scaffold (see `SECURITY.md`). Function names below come from `contracts/org/src/lib.rs` and section 5.5. Walk through this plan again after C-15 and H-05, and before H-12.

## 1. Three facts to read first

1. **Nobody can recover a key.** Not Proviso, not a maintainer, not the token issuer. A lost key stays lost.
2. **Nobody can reverse a payment.** Once `pay_accepted()` has run, the money belongs to the seller. A seller may choose to `refund`. Nobody can force it.
3. **Nobody can change a deployed contract.** There is no upgrade function and no admin override. The only fixes are the functions that already exist, and moving to a new contract (H-05).

Everything below follows from these three facts.

## 2. Severity levels

| Level | Meaning | Examples | Respond within | Who decides |
|---|---|---|---|---|
| S1 | Money is moving, or can move, to the wrong place | Stolen Admin key, stolen Receiver key, token balance below custody | 15 minutes, any hour | Incident lead |
| S2 | Money is safe but people cannot act, or the app may show wrong money data | RPC down, contract state marked stale, stolen Finance key, lost key on an order with a deadline today | 1 hour | Incident lead |
| S3 | Money is safe and actions work, but parts of the app are degraded | Indexer lag, failed jobs, API down, lost Requester key | Same working day | On-call |
| S4 | No user effect yet | A single failed job that retried, a warning that cleared itself | Next working day | On-call |

Rules:

- When unsure, pick the higher level. Lower it later.
- S1 and S2 get an incident lead, a log and a message to the affected organization.
- The level describes the effect on money and users, not how hard the fix is.

## 3. First 15 minutes, every incident

| Step | Do | Do not |
|---|---|---|
| 1 | Name an incident lead. One person. | Let several people act on the contract at once |
| 2 | Open an incident log (template in section 10). Write the time and what was seen. | Paste keys, session tokens or private order details into the log |
| 3 | Set a severity level. | Wait for full understanding before setting one |
| 4 | Read the contract, not the database: `treasury()`, `budget(id)`, `po(id)`, `delivery(po, n)`, `member(address)`. The contract is the authority on money. | Trust API lists or screens for money figures during an incident |
| 5 | Decide whether to freeze. `set_frozen(admin, true)` blocks deposits, allocations, submissions and approvals. It never blocks delivery, review, escalation, resolution, refunds, closing, deallocation or withdrawal. | Expect freeze to stop a payment. It cannot, on purpose |
| 6 | Tell the affected organization using a template from section 9. | Promise a fix that does not exist (see section 8) |
| 7 | Keep the log going until the incident is closed. | Close the incident without a written review |

Any transaction whose result is unknown: read the contract before doing anything else. Never resend it automatically.

## 4. Alert runbooks

These are the five alerts listed in `ARCHITECTURE.md` section 10. H-07 tests them.

### 4.1 Custody mismatch

The hourly comparison (A-12) checks two things. Find out which one fired.

**Case A: the token balance differs from `custody`.** `custody = unallocated + sum(available + reserved)`.

| Finding | Severity | Steps |
|---|---|---|
| Balance is above custody | S4 | Someone sent tokens straight to the contract address. Anyone may call `reconcile()` to credit the surplus to unallocated. Tell the organization's Finance. Ask who sent it before reconciling, because the contract cannot return a wrong transfer. |
| Balance is below custody | **S1** | Section 5.4: this can happen only through a token issuer action or a bug. 1. Freeze: `set_frozen(admin, true)`. 2. Stop all deposits. 3. Read the token issuer's status page and the contract's trustline. A clawback or an issuer freeze shows there. 4. If the issuer acted, contact the issuer (section 9, template T5) and tell the organization. Nobody can override the issuer. 5. If the issuer did not act, treat it as a contract bug: collect the transactions since the last good comparison, open a private security report (`SECURITY.md`), and start the move to a new contract (H-05). 6. Do not unfreeze until the cause is written in the log. |

**Case B: the database totals differ from the contract.** `allocated = available + reserved + spent` must hold in both.

| Finding | Severity | Steps |
|---|---|---|
| Contract equations hold, database differs | S2 | The indexer is wrong. 1. Mark the organization stale so screens show "updating". 2. Check for a duplicate or missing event by `event_id`. 3. Rebuild that organization's chain tables from the contract views (A-09). 4. Compare again. 5. Write the cause in the log. Only the indexer writes chain tables. Nobody fixes rows by hand. |
| Contract equations do not hold | **S1** | This is a contract bug. Follow Case A, balance below custody, steps 1 to 6. |

### 4.2 Indexer lag

Alert fires when the cursor is more than 5 minutes behind the chain.

| Step | Do |
|---|---|
| 1 | Severity S3. Screens show "updating"; order detail still reads from the contract. |
| 2 | Check the indexer process and its logs. Restart it if it is not running. It saves events, rows and the cursor in one transaction, so a restart loses nothing. |
| 3 | Check the RPC provider. If RPC is failing, follow 4.4. |
| 4 | Check the database for locks or a full disk. |
| 5 | Watch the lag fall. Close the alert when it is under 5 minutes. |
| 6 | **Deadline:** RPC keeps about 7 days of events. If lag is over 24 hours, raise to S2 and plan for 4.3 before the window closes. |

### 4.3 Stale contract state

Alert fires when the indexer's cursor is outside the RPC event window, or the comparison marked an organization stale.

| Step | Do |
|---|---|
| 1 | Severity S2. Money is safe. Lists and timelines may be wrong. |
| 2 | Confirm the organization is marked stale. Screens must say so. |
| 3 | Rebuild current state from the contract views for that organization (A-09). This restores balances, members, orders and deliveries. |
| 4 | Fetch the missing event history from an archive-capable provider. Without it, timelines have a gap but balances are still right. |
| 5 | Run the comparison (4.1). Clear the stale mark only when it matches. |
| 6 | Write why the cursor fell behind and fix that cause. |

### 4.4 RPC failures

| Step | Do |
|---|---|
| 1 | Severity S2. Private data already stored still shows. No money action can run. |
| 2 | Confirm with a read call against the provider. Check the provider's status page. |
| 3 | Switch to the backup provider if one is configured (contact sheet, section 9). |
| 4 | Tell users: screens must say money actions are unavailable. |
| 5 | For any transaction sent just before the failure: read the contract to learn its result. Never resend automatically. |
| 6 | When RPC returns, check indexer lag (4.2). |

### 4.5 Failed jobs

`pg-boss` jobs: indexing batches, hourly comparison, document scanning, exports, notifications.

| Step | Do |
|---|---|
| 1 | Severity S4 if one job failed and retried. S3 if a job keeps failing. S2 if the comparison job itself cannot run, because then 4.1 is blind. |
| 2 | Read the job's error. Check it contains no private data. If it does, that is a separate A6 incident: remove it from logs and report it. |
| 3 | Fix the cause. Retry the job. |
| 4 | If the failed job was a notification, nothing on-chain changed. If it was an indexing batch, check 4.2. |
| 5 | Close the alert when the job completes. |

## 5. Lost keys and stolen keys

A **lost** key: nobody has it. The risk is that something cannot be done.
A **stolen** key: someone else may have it. The risk is that something wrong will be done, and speed matters.

The steps differ. Read the right column.

General rules:

- A role is removed with `set_member(admin, member, 0)`. A new address is added with `set_member(admin, address, roles)`. Only an Admin can do either.
- Removing a role takes effect at once. The contract rechecks roles at every step, so a removed Receiver cannot review and a removed Approver's stored approval no longer counts.
- A seller and an arbiter are addresses on an order, not members. They are replaced per order, never with `set_member`.
- Different addresses do not prove different people. After any theft, check whether other keys of the same person are at risk.

### 5.1 Admin

| | Lost | Stolen |
|---|---|---|
| Severity | S2 (S1 if it is the only Admin, see 5.2) | **S1** |
| Who can act | Another Admin | Another Admin, fast |
| Steps | 1. Another Admin removes the address: `set_member(admin, lost, 0)`. 2. Add the person's new address with the same roles. 3. Check that at least two Admins remain. 4. Check open withdrawals: a request waiting for this Admin's approval needs a different Admin. | 1. **Immediately**, another Admin removes the stolen address: `set_member(admin, stolen, 0)`. This is the only control. Minutes matter. 2. Read `member()` for every known address and look for members the thief added, especially new Finance members. Remove them. 3. Read `treasury()` and every budget. Look for `deallocate` calls and withdrawal requests since the theft. Do not approve any open withdrawal until each is confirmed by voice with the person who requested it. 4. Freeze: `set_frozen(admin, true)` to stop new deposits and approvals while you check. 5. Check orders: the thief may have reassigned receivers or proposed arbiters. Read `po()` on each open order. 6. Tell the organization (template T2). 7. Review what left. Withdrawn money is gone. |
| What the thief can do (section 8) | Nothing; the key is not in use | **Add their own Finance member, have it request a withdrawal, and approve it with the stolen Admin key.** That drains `unallocated`. A Finance member can also `deallocate`, which moves `available` budget money to `unallocated`, so the drain extends to every unreserved budget. A Finance member can also `cancel_po` on Approved orders the seller has not yet acknowledged, which returns their reserve to `available`. |
| What stays safe | Everything | **Reserved money on Active orders.** No function moves it anywhere except to the order's seller or back to its own budget. The thief cannot pay it to themselves unless they also control the Receiver or the seller. Money already paid to sellers is the seller's. |

**Multisig.** The Admin address should be a Stellar account with several signers and a threshold of at least two, so one stolen key cannot act alone. Withdrawals already need a Finance requester and a different Admin approver. Set this up before the first deposit. It cannot be added to an address after a theft.

### 5.2 The only Admin loses the key

The last Admin cannot be removed (section 5.2). No one can add a new Admin, because only an Admin can call `set_member`.

| Still works | Never works again |
|---|---|
| Orders: submit, approve, reject, cancel, acknowledge, deliver, review, escalate, resolve, refund, close | Adding or removing any member. When a Requester, Approver or Receiver leaves, their role can never be filled by a new address |
| Finance: create budgets, allocate, deallocate, extend deadlines, close after the deadline | Approving a withdrawal. Unallocated money, including anything deallocated, can never leave the contract except by being allocated to a budget and spent through orders |
| Money to sellers for accepted items | `reassign_receiver`, `raise_acceptance`, `propose_arbiter`, `set_config`, `set_frozen` |
| Reads, the API, the indexer | Winding down with freeze |

Steps:

1. Severity S1, because future money is at risk of being stuck, even though nothing is stolen.
2. Stop all deposits today. Every new deposit becomes money that can never be withdrawn.
3. Tell the organization (template T3). Be exact: spending through real orders still works; withdrawing does not.
4. Finish open orders normally. Sellers are paid for accepted items. Closing returns unpaid reserves to budgets.
5. Deploy a new contract with a multisig Admin and at least two Admin addresses (H-05 guide). Move future purchasing there.
6. Money already in the old contract: spend it on real orders with real sellers through the old contract, or accept that it stays. There is no other path.

If the only Admin key is **stolen**, the thief cannot be removed by anyone. Follow 5.1 stolen steps 3 to 7, expect to lose all unreserved money, and move to a new contract at once.

### 5.3 Finance

| | Lost | Stolen |
|---|---|---|
| Severity | S3 (S2 if a deadline or close is due today) | S2 |
| Steps | 1. Admin removes the address and adds the new one. 2. Check open withdrawal requests; a new Finance member may need to request again. | 1. Admin removes the address at once. 2. Admins: approve **no** withdrawal until each requester is confirmed by voice. 3. List budgets changed since the theft (allocate, deallocate, set inactive). Reverse them with the new Finance address. 4. List orders cancelled or closed since the theft. Cancelled Approved orders need a new order. 5. Check for deadline extensions the seller did not ask for. |
| What the thief can do | Nothing | Move money between unallocated and budgets, request a withdrawal, cancel Pending or Approved orders, close orders after the deadline, extend deadlines, make budgets inactive |
| What stays safe | Everything | Money cannot leave the contract through Finance alone. A withdrawal needs a different Admin. Reserves on Active orders are untouched |

### 5.4 Requester

| | Lost | Stolen |
|---|---|---|
| Severity | S3 | S3 |
| Steps | 1. Admin removes the address and adds the new one. 2. The person's open orders continue. Finance can cancel them before acknowledgement if needed. | 1. Admin removes the address. 2. Approvers reject any order submitted since the theft that nobody recognizes. 3. Check for orders the thief cancelled. |
| What the thief can do | Nothing | Submit orders, which need approval before anything is reserved. Cancel that address's own Pending or Approved orders |
| What stays safe | Everything | All money. A submitted order reserves nothing until the final approval |

### 5.5 Approver

| | Lost | Stolen |
|---|---|---|
| Severity | S3 | S2 |
| Steps | 1. Admin removes the address and adds the new one. 2. Pending orders that counted this approver now have one less valid approval. Another Approver must approve. The app should warn if too few eligible approvers remain. | 1. Admin removes the address. 2. List orders approved since the theft. For any that reached Approved and are not yet acknowledged, the requester or Finance calls `cancel_po`. The reserve returns to the budget. 3. For orders already Active, the money can only go to the seller for accepted items. Tell the Receiver to accept nothing they did not check. 4. Check for orders the thief rejected; the requester submits them again. |
| What the thief can do | Nothing | Approve or reject Pending orders. A final approval reserves the budget |
| What stays safe | Everything | Reserved money goes only to the seller for items the Receiver accepts, or back to the budget |

### 5.6 Receiver

| | Lost | Stolen |
|---|---|---|
| Severity | S2 | **S1** |
| Steps | 1. Admin removes the address. 2. For each open order assigned to it, Admin calls `reassign_receiver(admin, po, new)`. Separation rules apply: not the requester, not an approver. 3. Do this before any inspection window ends. A silent receiver lets the seller escalate. | 1. **Immediately**, Admin removes the address. A receiver who has lost the role cannot review. 2. Admin reassigns every open order. 3. List reviews since the theft. Every accepted item was paid. That cannot be reversed. 4. Ask each affected seller for a voluntary `refund` (template T4). 5. Tell the organization (template T2). |
| What the thief can do | Nothing | Accept delivered items on assigned orders, which pays the seller |
| What stays safe | Everything | Orders not assigned to this receiver. Amounts above the claimed quantity. Money on orders with no open delivery |

### 5.7 Seller

The seller has two addresses: the signing address on the order, and the payout address. They may be the same. Treat them separately.

| | Lost | Stolen |
|---|---|---|
| Severity | S2 | S2 |
| Before acknowledgement | The requester or Finance calls `cancel_po`. Submit a new order with the seller's new address. | Same. The thief could acknowledge, so cancel first. |
| After acknowledgement, seller signing key | The seller can no longer submit deliveries, escalate, change payout, refund or close. Deliveries already submitted can still be reviewed and paid to the current payout address. Finance calls `extend_deadline` only if the seller asks for time to finish through a new order. Otherwise, after the deadline and with nothing unresolved, Finance calls `close_po`. Unpaid reserve returns to the budget. Submit a new order for the remaining goods with the seller's new address. | 1. The seller tells the buyer by a known channel. 2. The Receiver accepts nothing the seller has not confirmed by voice. Accepting pays whoever holds the payout address. 3. Finance does not extend the deadline. 4. After the deadline, Finance calls `close_po`. The thief can also end the order with `seller_close`; that only releases money back to the budget. 5. New order, new address. |
| Payout key mid-order, signing key still held | The seller calls `set_payout(seller, po, new_address)` **before the next review**. Payments already sent to the lost payout address are gone. Payments after the change go to the new address. | The seller calls `set_payout` at once to a safe address. Ask the Receiver to hold reviews until the change is confirmed on-chain by reading `po()`. |
| Payout key and signing key both lost | No more deliveries and no payout change. Reviews of open deliveries pay the lost payout address, so the Receiver should review only what is owed and the seller should weigh whether to ask for acceptance at all. Finance closes after the deadline. New order, new address. | Cancel or close as above. |
| What the thief can do | Nothing | Change the payout address, submit deliveries, accept a new arbiter, escalate, refund, close. Submitting a delivery pays nothing by itself |
| What stays safe | Everything | Nothing is paid unless the Receiver, the Arbiter or an Admin (`raise_acceptance`) accepts items. No delivery is possible after the deadline |

Payment can also fail because the payout account cannot receive the token (no trustline). The transaction reverts safely. Fix the account or call `set_payout`.

### 5.8 Arbiter

| | Lost | Stolen |
|---|---|---|
| Severity | S3 (S2 if a delivery is Escalated) | S2 if a delivery is Escalated; otherwise S3 |
| Steps | Replacing an arbiter needs both sides: Admin calls `propose_arbiter(admin, po, new)` and the seller calls `accept_arbiter(seller, po, new)` with the same address. Do this on every open order that names the arbiter. | 1. Replace as for lost, on every open order, fast. 2. Until replaced, the thief can `resolve` escalated deliveries. The outcome is bounded: `already_accepted <= final <= claimed`. The worst case pays the full claim on that delivery. 3. Check `delivery()` on each escalated order for a resolution since the theft. That payment cannot be reversed. |
| If the seller will not accept a new arbiter | Section 6.5: Admin pays part or all with `raise_acceptance`, or the seller drops the dispute or closes. If nobody moves, the contested money stays locked. There is no timeout, on purpose. | Same |
| What stays safe | Everything | Orders with no escalated delivery. Amounts above the claim |

Prefer an arbiter that is an organization with its own key management, not one person.

### 5.9 API sign-in key

This key signs SEP-10 challenges only. Its account holds no funds and has no contract role (section 7.5, `FLOW.md` section 3). It cannot move money. A session never authorizes a contract action.

| | Lost | Stolen |
|---|---|---|
| Severity | S3 | S2 |
| Steps | 1. Generate a new key on a separate account with no funds. 2. Update the API configuration. Never write the secret to a log, an issue or this file. 3. Restart the API. 4. End all sessions. Users sign in again with their wallets. | 1. Replace the key as for lost, at once. 2. **End all sessions.** 3. Check access logs for document links issued since the theft. Private documents may have been read; names and descriptions are the exposure. 4. Check the wallet-signed side of the flow was not bypassed: the API must verify the user's signature, expiry and single use for every token. 5. Tell affected organizations what private data may have been seen (template T6). |
| What the thief can do | Nothing | Sign challenges. With a user's cooperation or a phishing site, gain a session and read private data |
| What stays safe | Everything | All money. Every contract action needs a wallet signature |

## 6. Incident while the API is down

From `FLOW.md` section 12: when the API is down, contract reads and actions still work through the SDK. Names, documents, lists and notifications do not.

| Step | Do |
|---|---|
| 1 | Do not wait for the API to come back before acting on a key theft. Every function in section 5 is a contract call. |
| 2 | Use the SDK (a script or the SDK command line) against the organization's contract address. Verify the contract address and code hash against the deployment record before signing anything. Never call through a copied website. |
| 3 | Find IDs from the contract views. `po(id)` returns amounts, parties and state. Descriptions cannot be verified, so confirm by voice which order is which before acting on it. |
| 4 | After each transaction, reread the contract. Do not assume it succeeded. Write the transaction hash in the log. |
| 5 | When the API returns, check indexer lag (4.2). The indexer will pick up the actions. Nobody writes them into the database by hand. |

Functions most likely needed without the API: `set_member`, `set_frozen`, `reassign_receiver`, `cancel_po`, `close_po`, `set_payout`, `propose_arbiter`, `accept_arbiter`.

## 7. Incident in the API or database only

| Event | Effect on money | Steps |
|---|---|---|
| Database lost | None | Restore from backup (A-14). Chain tables are rebuilt from the contract and from event history. Private names and documents exist only in backups. |
| Database breach | None | Section 8: names, descriptions and documents may be exposed. End all sessions, rotate the sign-in key (5.9), tell affected organizations (template T6). Amounts and addresses were already public. |
| Files down | None | Documents cannot be viewed or uploaded. Reviews can still record an evidence hash. |

## 8. What cannot be fixed

Say these plainly to users. Do not soften them.

| Cannot be done | Why | What can be done instead |
|---|---|---|
| Recover a lost key | Keys exist only with their owner | Replace the role or the order party (section 5) |
| Take back a stolen key | Same | Remove its role. Replace it on orders |
| Reverse a payment | Paid money belongs to the seller | Ask for a voluntary `refund` |
| Force a refund | Same | Nothing on-chain. Contract terms between the organizations |
| Change the contract code | No upgrade function, by design | Freeze, settle and move to a new contract (H-05) |
| Override a freeze or clawback by the token issuer | The issuer controls its token | Contact the issuer. Tell the organization |
| Stop a payment with freeze | Freeze never blocks settlement, by design | Remove the Receiver's role before they review |
| Remove the last Admin | By design, so an organization cannot lock itself out | Keep at least two Admins and use multisig from day one |
| Add an Admin when none is left | Only Admins manage members | New contract for new money (5.2) |
| Decide a dispute when the arbiter is silent and both sides refuse to move | No timeout, by design | The three ways out in section 6.5 |
| Withdraw reserved money | Reserves go only to the seller or back to the budget | Wait for close or cancel |
| Replay events older than the RPC window | Providers keep about 7 days | Archive provider, or rebuild balances from views with a gap in the timeline |
| Change fixed order terms | Terms are copied at submission | Cancel before acknowledgement, or a new order. Only a later deadline, payout, receiver and arbiter may change |

## 9. Contact sheet and message templates

Fill in before the first deposit. Keep a copy off-line. No real values belong in this repository.

### 9.1 Contact sheet

| Role | Name | Reach by (primary) | Reach by (backup) | Hours | Notes |
|---|---|---|---|---|---|
| Incident lead (first) | | | | | |
| Incident lead (second) | | | | | |
| On-call operator | | | | | |
| Contract maintainer | | | | | |
| Organization Admin 1 | | | | | Multisig signer |
| Organization Admin 2 | | | | | Multisig signer |
| Organization Finance | | | | | |
| RPC provider support | | | | | Backup provider: |
| Archive event provider | | | | | |
| Token issuer support | | | | | |
| Hosting and database provider | | | | | |
| Auditor | | | | | |
| Legal contact | | | | | |

| Reference | Value |
|---|---|
| Contract address (testnet) | |
| Contract address (mainnet, only after H-12) | |
| Expected code hash | |
| Token contract and issuer | |
| Deployment record path | `deployments/` |
| Where the incident log lives | |
| Where the H-05 move guide lives | |

### 9.2 Message templates

Replace every `____`. Send by the channel in the contact sheet. Never include a key, a session token or a document.

**T1. Alert acknowledged (internal)**

```
Incident ____ opened at ____ (UTC). Alert: ____. Severity: S_.
Lead: ____. Money status: ____ (safe / at risk / unknown).
Next update by ____.
```

**T2. Stolen key, to the organization**

```
We believe the ____ key for address ____ was stolen at about ____.
Done so far: role removed at ____ (transaction ____); ____.
What the key could do: ____.
What is safe: reserved money on active orders and money already paid to sellers.
What we need from you now: ____ (for example: confirm open withdrawal requests by phone; do not sign anything you did not start).
Next update by ____.
```

**T3. Only Admin key lost, to the organization**

```
The only Admin key for contract ____ is lost. Nobody can recover it.
Still works: orders, deliveries, payments to sellers, closing, budgets.
Never works again: adding or removing members, withdrawals, freezing.
Stop deposits now. Each new deposit can never be withdrawn.
Next steps: finish open orders; new contract with a multisig Admin; plan for money left in the old contract.
Call ____ to plan this.
```

**T4. Refund request, to a seller**

```
Order ____ paid ____ on ____ for items that were not accepted by an authorized receiver.
The review was made with a stolen key. We removed it at ____.
We ask you to return ____ with the refund function on order ____, which sends it back to our budget.
We know the contract cannot require this. Contact: ____.
```

**T5. Token balance below custody, to the token issuer**

```
Contract ____ holds token ____. At ____ its balance fell below its recorded custody by ____.
No contract function can cause this. Please confirm whether a freeze or clawback was applied and why.
Contact: ____.
```

**T6. Private data exposure, to the organization**

```
Between ____ and ____, private data in our API may have been read by an unauthorized party.
Possibly affected: names, item descriptions, documents for ____.
Not affected: money. Amounts and addresses were already public on-chain.
Done: sessions ended, sign-in key replaced, ____.
Sign in again to continue. Questions: ____.
```

**T7. Incident closed (internal and organization)**

```
Incident ____ closed at ____. Cause: ____.
Money moved wrongly: ____ (amount or none). Recovered: ____.
Changes made: ____.
Review notes: ____ (link).
```

## 10. Incident log template

Keep one log per incident. Times in UTC.

| Time | Who | What was seen or done | Transaction hash | Money effect |
|---|---|---|---|---|
| | | | | |

Close with: cause, what worked, what was slow, what to change in this plan.

## 11. Practice exercise, 30 minutes

Run this on testnet or the local network, with the scaffold's mock where a function is not built yet. Run it once before H-06 is marked Done, and again after H-05. The person who runs it fills in section 11.3.

Needs: two people, this file, the contact sheet filled with practice values, a test organization with two Admins, one Finance, one Requester, one Approver, one Receiver, and one Active order with a delivery submitted.

| Minute | Step | Expected |
|---|---|---|
| 0 | The runner announces: "Receiver key for address X is stolen. The API is down." The responder starts. | Responder names themselves lead and opens a log |
| 2 | Responder sets severity. | S1, because a review pays money |
| 3 | Responder finds the right steps without help. | Section 5.6 stolen, then section 6 |
| 5 | Responder removes the role through the SDK, not the web app. | `set_member(admin, X, 0)` confirmed by reading `member(X)` |
| 9 | Responder reassigns the open order. | `reassign_receiver` to an address that is not the requester and not an approver. `po()` shows the new receiver |
| 12 | Runner adds: "Before you removed it, the thief accepted 3 of 10 items." Responder reads the delivery. | `delivery()` shows accepted 3. Responder says the payment cannot be reversed and drafts T4 |
| 16 | Runner adds: "Custody mismatch alert fired at the same time." Responder classifies it. | Reads `treasury()` and the token balance. Decides Case A or B of 4.1 and says the severity |
| 20 | Runner adds: "Now the only remaining Admin says their key is lost too." | Responder turns to 5.2 and lists what still works and what never works again |
| 24 | Responder sends T2 to the runner, with the practice contact sheet. | Message has no keys, no private descriptions, and a time for the next update |
| 27 | Both review the log. | Every action has a time and a transaction hash |
| 30 | Stop. Fill in 11.3. | |

Pass if: the role was removed within 10 minutes, nobody tried to "undo" the payment, the only-Admin case was answered correctly, and the message had no secrets in it.

### 11.1 Questions to ask at the end

1. Which step took longest, and why?
2. Was any function name or view missing from this plan?
3. Did the responder trust the database for any money figure?
4. What would have changed with a real seller waiting?

### 11.2 Variations for the next run

- Stolen Finance key with an open withdrawal request.
- Seller loses the payout key after two of five deliveries.
- Arbiter key stolen while one delivery is Escalated.
- Indexer 3 days behind with RPC failing.

### 11.3 Walkthrough notes

Filled in by the person who runs the exercise. Leave earlier runs in place.

| Field | Value |
|---|---|
| Date | |
| Network | |
| Runner | |
| Responder | |
| Role removed at minute | |
| Passed (yes or no) | |
| What was missing from this plan | |
| Changes made after the run | |

Notes:

```
(write here)
```
