# Arbiter pack: criteria, outreach and replacement plan

Roadmap task V-06. Requirements DIS-1 to DIS-4. Prepared by an agent for the maintainer. Nobody has been contacted. No final contract is here. The agreement outline needs a lawyer.

Sources: `ARCHITECTURE.md` sections 5.2, 5.5, 5.7, 6.4, 6.5 and 12.1 row 5; `PRD.md` DIS-1 to DIS-4 and section 12; `Decision.md` D-005, D-006 and D-008.

## 1. Why the arbiter matters

The contract pays a seller only for accepted items. When the buyer's receiver rejects items, or says nothing, the seller can escalate. Then the arbiter decides each line. Nothing is paid automatically (D-005).

If the arbiter goes silent, there is no timeout (D-006). The contested money can stay locked. The choice of arbiter is therefore a safety control, not a formality.

## 2. The locked-money risk, stated plainly

**If the arbiter is silent and the buyer and seller both refuse every other way out, the contested money stays in the order and nobody can move it. There is no timeout. This is on purpose, and the contract cannot be changed after deployment.**

What "contested money" means: the reserved value of the lines in the escalated delivery that the receiver did not accept. Already paid items are not affected. Unreserved budget is not affected.

Why no timeout: a timeout that favors the buyer rewards a buyer who names a fake arbiter. A timeout that favors the seller pays for goods nobody confirmed (section 6.5).

Three ways out exist (section 4 below). All three need the buyer, the seller, or both to act. A careful choice of arbiter makes silence unlikely. A replacement plan (section 9) makes it short when it happens.

Sellers must see this limit before they acknowledge an order (PO-6, section 6.5).

## 3. Selection criteria

Use these to choose the pilot arbiter. "Must" items are required. "Should" items break ties.

### 3.1 Independence

- Must not be the seller, and must not be a member of the buyer organization. The contract checks this by address at submission and acknowledgement (section 5.2).
- Must have no ownership, employment, family, lending or current client link with the buyer or the seller. The contract cannot check this. Different addresses do not prove different people.
- Must have no money riding on the outcome, other than a fixed fee (section 7).
- Must agree to disclose any link before accepting each order, and to refuse when linked (section 6).
- Should be known to sellers in the pilot country, so a seller is willing to accept it.

### 3.2 Response time

- Must commit in writing to acknowledge an escalation within 2 business days and decide within 10 calendar days, with a hard limit of 30 calendar days. See section 5 for why.
- Must name a backup contact inside the organization for holidays and absence.
- Should be able to serve organizations whose inspection or contest window is at the short end, 1 to 5 days, without missing its own limits.

### 3.3 An organization, not one person

- Must be a legal entity: a firm, chamber, association, trade body or mediation centre. One person can fall ill, leave or lose a key. Section 6.5 says to prefer an organization.
- Must have at least two named people who can review a case and sign a decision.
- Should have a record of handling trade or goods disputes, and a written procedure.

### 3.4 Wallet capability

- Must control a Stellar account that can sign Soroban contract calls. The arbiter calls `resolve` itself. Nobody can call it on its behalf.
- Must keep enough XLM on that account for transaction fees.
- Must keep the same address for the life of each order. The arbiter address is fixed at submission and changes only through `propose_arbiter` and `accept_arbiter`.
- Must never share a secret key with Proviso or with either party. We never hold keys.
- Should use an account with more than one signer, under the organization's control, so the address survives staff changes. Verify on testnet that the chosen setup can sign `resolve` before the pilot.
- Should complete a rehearsal on testnet: receive an escalation, read the evidence, sign `resolve`.

### 3.5 Other

- Must be willing to be paid off-chain by a fixed fee (section 7).
- Must accept that its decision pays the seller at once and cannot be reversed.
- Should be able to read the private evidence through the web app with its own sign-in, and keep it private.

### 3.6 Scoring sheet

| Criterion | Weight | Fails if |
|---|---|---|
| Independence from buyer and seller | Required | Any undisclosed link |
| Response time commitment | Required | No written commitment inside 30 days |
| Legal entity with two reviewers | Required | One person, or no named backup |
| Wallet that can sign `resolve` | Required | Cannot complete the testnet rehearsal |
| Known to local sellers | High | Sellers in interviews would refuse it |
| Experience with goods disputes | Medium | No written procedure |
| Accepts fixed off-chain fee | Required | Wants a share of the outcome |

## 4. Duties and limits in plain language

This section matches `ARCHITECTURE.md` sections 5.7 and 6.5. If it ever differs, those sections win.

### 4.1 When the arbiter acts

- The arbiter acts only after the seller escalates a delivery. There are two ways that happens:
  1. The receiver said nothing for the whole inspection window. The seller escalates.
  2. The receiver accepted some or none of the items. The seller contests within the contest window.
- Each order has at most one unresolved delivery at a time. The arbiter decides that one.
- The arbiter can decide after the order deadline. The deadline stops new deliveries, not decisions. Finance cannot close the order while the delivery is unresolved.
- A freeze by the buyer's Admin never blocks the arbiter's decision.

### 4.2 What the arbiter decides

- For each line of the escalated delivery, the arbiter sets a final accepted quantity.
- That quantity must be at least what the receiver already accepted on that line, and at most what the seller claimed on that line. In contract terms: `already_accepted[i] <= final[i] <= claimed[i]`.
- The arbiter cannot go below what was already accepted. Paid items stay paid.
- The arbiter cannot go above what was claimed, and never above the ordered quantity.
- The arbiter records a hash of its written decision on-chain with the call. The written decision itself stays off-chain and private. No names, descriptions or links go on-chain.

### 4.3 Where the money goes

- The contract pays the seller for the increase only: for each line, the final quantity minus what was already accepted, times the unit price fixed at submission.
- Anything not awarded stays reserved in the order. When the order closes, it returns to the same budget it came from.
- The arbiter cannot send money anywhere else. Not to itself, not to the buyer, not to a third party (DIS-2).
- The arbiter cannot change prices, add items, add a fee, order a refund, or reverse a payment. Refunds are voluntary and only the seller can make them.
- Payment happens in the same transaction as the decision and cannot be undone.

### 4.4 What the arbiter must do

- Acknowledge each escalation within the agreed time.
- Ask both sides for evidence, give both a chance to respond, and decide inside the agreed time.
- Decide each line on the evidence: what was delivered, what was claimed, what was rejected and why.
- Sign `resolve` with the named account within the agreed time.
- Keep the evidence and the written decision private, and keep a copy for the retention period.
- Tell the buyer's Admin at once if it cannot act, for any reason.

### 4.5 What the arbiter must not do

- Act on an order where it has a link to the buyer or seller (section 6).
- Take any payment tied to the outcome.
- Delegate the signing key to anyone outside its organization.
- Stay silent. Silence is the one thing the contract cannot recover from.

### 4.6 If the arbiter is silent: three ways out

Three ways out, in order (section 6.5):

1. The buyer's Admin proposes a new arbiter with `propose_arbiter`. The seller accepts with `accept_arbiter`, naming the same address. The new arbiter then decides.
2. The buyer's Admin pays part or all of the contested items with `raise_acceptance`. The seller can then drop the rest. An Admin who requested the order cannot do this.
3. The seller drops the dispute with `drop_dispute`, which ends the delivery at its current accepted amounts, or closes the order with `seller_close`.

If the arbiter is silent and both sides refuse all three, the contested money stays locked. There is no timeout.

## 5. Response times that fit the contract windows

The contract has two configurable windows, each 1 to 30 days, set by the buyer's Admin and copied into every order at submission:

| Window | Who it limits | Range |
|---|---|---|
| Inspection | The receiver, to review a delivery | 1 to 30 days |
| Contest | The seller, to contest a partial review | 1 to 30 days |

The contract sets no window for the arbiter. The agreement must. The rule: the arbiter should never take longer than the parties were given.

| Step | Default | Hard limit | Why |
|---|---|---|---|
| Acknowledge escalation | 2 business days | 5 calendar days | Shows the arbiter is alive. Starts the replacement clock if missed |
| Request and receive evidence | 5 calendar days from escalation | 10 calendar days | Both sides already have evidence from delivery and review |
| Decide and sign `resolve` | 10 calendar days from escalation | 30 calendar days | 30 days is the longest window the contract allows for either party |

Match the arbiter to the buyer's settings:

- If the buyer sets windows of 1 to 5 days, it wants fast turnaround. The arbiter should commit to deciding within the buyer's inspection window or 10 days, whichever is longer.
- If the buyer sets windows near 30 days, the default 10 days is fine.
- Record the buyer's windows and the arbiter's commitment in the agreement schedule. If the buyer changes its windows, it tells the arbiter. Changes affect new orders only.

The order deadline can be up to 365 days out. The arbiter's clock starts at escalation, not at the deadline.

## 6. Arbiter linked to the buyer or seller

The contract checks only addresses. It rejects an arbiter that is the seller, or that is a member of the buyer organization at submission or acknowledgement. It cannot see companies, families or bank accounts. The web app warns if a member later joins who is also an open order's arbiter, but it cannot block it.

Handle links off-chain:

1. **Disclosure per order.** Before each order is submitted, the buyer tells the arbiter who the seller is. The arbiter checks for links and replies in writing: clear, or linked.
2. **What counts as a link.** Ownership or control of either party. Employment or a board seat. Family of a director or owner. Lending to or borrowing from either party. Acting for either party in another matter in the last 12 months. Any share of the order's value. Control of a wallet used by either party.
3. **If linked, refuse.** The buyer names the backup arbiter (section 9) on that order instead.
4. **Seller's consent.** The seller sees the arbiter before acknowledging (PO-6). The buyer's web app must show the arbiter's name and how it is paid. A seller that objects can decline the order.
5. **Link found after acknowledgement.** The arbiter tells both sides at once and does not decide. The Admin proposes the backup and the seller accepts. If the seller refuses, the order falls back to the three ways out in section 4.6.
6. **Buyer and arbiter are related by design.** Some buyers may want a trade body they belong to. That is allowed only if the seller is told plainly, in writing, before acknowledging, and the fee is fixed. Prefer not to do this in the pilot.
7. **Biased decisions are bounded.** Even a biased arbiter can only move a line between already accepted and claimed, and money can only go to the seller or stay in the order. That limits the damage, but does not remove it.

## 7. Payment for the arbiter

The contract does not pay the arbiter and cannot. Adding a fee is forbidden (Constraints M9). All arbiter payment is off-chain, under the agreement.

Recommendation for the pilot:

- **Who pays:** the buyer organization, as the party that chose the arbiter and set up the contract.
- **How much:** a fixed fee per escalated delivery, agreed before any order is submitted, plus an optional small monthly retainer for availability. Never a share of the amount in dispute, and never a fee that depends on who wins.
- **When:** the retainer monthly in advance. The per-case fee within 14 days of the arbiter signing `resolve`, whatever the decision.
- **Disclosure:** the seller is told who pays and that the fee is fixed, before acknowledging.
- **Alternative:** split the per-case fee between buyer and seller. Fairer in appearance, harder to collect from a seller that lost. Decide per pilot country with the lawyer.
- **Non-payment:** if the buyer stops paying, the arbiter may refuse new orders but must still decide orders it already accepted. Walking away from an open escalation is the locked-money case.

Placeholders for amounts are in the agreement outline. Do not put amounts in this file.

## 8. Outreach message

Short. Send from a named person at Proviso after the maintainer approves. Do not send yet.

> Subject: Acting as a neutral arbiter for a small purchasing pilot
>
> Hello [name],
>
> We are building Proviso, a purchasing tool where a buyer's approved order reserves money on the Stellar network and the seller is paid only for items the buyer's receiver accepts.
>
> When the buyer and seller disagree about what was delivered, a neutral arbiter decides the accepted quantity per item. The arbiter's decision pays the seller directly from the reserve. The arbiter cannot move money anywhere else and is paid a fixed fee off-chain.
>
> We are looking for an organization in [country] to act as arbiter for a pilot of a few buyers and sellers. The work is small: we expect few disputes. The commitment that matters is to respond within 10 days of an escalation, because the system has no timeout if an arbiter goes silent.
>
> Could we have 30 minutes to walk you through the one-page explainer and answer questions?
>
> Thank you,
> [name, role, contact]

## 9. Replacement plan: when the arbiter stops responding

Agree this plan before the pilot. Name the backup arbiter in the agreement and tell sellers about it.

### 9.1 Prepare before any order

- Sign agreements with a primary arbiter and a backup arbiter, both meeting section 3.
- Confirm both can sign `resolve` on testnet.
- Record both addresses and both named contacts in the buyer's runbook, not on-chain.
- Show sellers the primary arbiter and the backup before they acknowledge.

### 9.2 Triggers

Any of these starts the plan:

- No acknowledgement within 5 calendar days of escalation.
- No decision within the hard limit in section 5.
- The named contact and the backup contact are both unreachable for 5 business days.
- The arbiter says it cannot act, or reports a link (section 6).
- The arbiter loses control of its signing account.

### 9.3 Steps

| Day | Who | Action |
|---|---|---|
| 0 | Seller | Escalates. The app notifies the arbiter and the buyer's Admin |
| 2 | Buyer's Admin | If no acknowledgement, reminder to the named contact and the backup contact |
| 5 | Buyer's Admin | If still silent, written notice: "replacement starts in 5 days" |
| 10 | Buyer's Admin | Calls `propose_arbiter` with the backup arbiter's address, and tells the seller in writing |
| 10 to 15 | Seller | Calls `accept_arbiter` naming the same address. The backup then has the section 5 times, starting from acceptance |
| 15 | Buyer's Admin | If the seller has not accepted, decides whether to pay part or all of the claim with `raise_acceptance`. An Admin who requested the order must not be the caller |
| 15 onward | Seller | Can drop the dispute with `drop_dispute` or close with `seller_close` if it prefers the money back in the order over waiting |
| 30 | Maintainer | If nothing has moved, record the case in `Decision.md` as a review trigger for D-006 |

Each escalated order needs its own `propose_arbiter` and `accept_arbiter`. Replacement is per order, not per organization. If several orders are open, the Admin proposes on each.

### 9.4 After replacement

- The primary arbiter is removed from all new orders until it explains the silence.
- If the silence was a lost key, the arbiter sets up a new account and proves control on testnet before it is named again.
- New orders name the backup as primary until a new backup is in place.

### 9.5 If both sides refuse everything

The money stays locked. The buyer's budget shows it as reserved. The seller is not paid for it. Nobody at Proviso can move it. Say this to both sides in writing at day 30, with the three ways out listed again.

## 10. One-page explainer

Give this to a candidate arbiter. Plain language, no contract terms.

---

**Proviso: what the arbiter does**

**The setup.** A buyer organization keeps purchasing money in a contract on the Stellar network. When an order is approved, the money for it is reserved. The seller can see the reserve before accepting the order.

**Delivery.** The seller delivers and says how many of each item were delivered. The buyer's receiver checks and says how many were accepted. The contract pays the seller for the accepted items at once. Unaccepted items stay reserved.

**When you are needed.** Two cases. The receiver says nothing for the whole inspection window. Or the receiver rejects some items and the seller disagrees. In both cases the seller can escalate to you. Nothing is paid automatically while you decide.

**What you decide.** For each item line, the final accepted quantity. It cannot be lower than what the receiver already accepted. It cannot be higher than what the seller claimed. You sign the decision with your organization's Stellar account. The contract then pays the seller for the extra accepted items. Anything you do not award stays in the order and returns to the buyer's budget when the order closes.

**What you cannot do.** Move money anywhere except to the seller or leave it in the order. Change prices. Add items. Reverse a payment. Order a refund. Take a fee from the order. The contract enforces all of this.

**What we need from you.** Reply within 2 business days of an escalation. Decide within 10 days, 30 at the very most. Name two people who can handle a case. Tell us before each order if you have any link to the buyer or seller, and refuse if you do. Keep the same account for the life of an order. Never share its key.

**Why the time limit matters.** If an arbiter goes silent, the contract has no timeout. The buyer can propose a replacement and the seller can accept it. The buyer can pay the claim. The seller can drop it. If nobody does any of those, the money stays locked. We chose this over a timeout, because a timeout would reward bad arbiters or pay for unconfirmed goods. It means your responsiveness is the safety control.

**How you are paid.** A fixed fee per case, paid off-chain by the buyer organization, whatever you decide. Never a share of the dispute.

**What you see.** A private web page per escalated order: the claim, the evidence, the receiver's notes, and a decision form. Names and documents are never written to the public network. Only a fingerprint of your written decision is.

**The pilot.** A few buyers and sellers in one country, small amounts, for a limited time. We expect few disputes. We will rehearse one with you on the test network first.

---

## 11. Outline agreement for a lawyer to complete

Headings and placeholder clauses only. Not legal advice. Fill in with a lawyer in the pilot country. Check escrow and money-transmission rules first (V-04).

### Parties

- [Buyer organization], "the Buyer".
- [Arbiter organization], "the Arbiter".
- Proviso is not a party. [Lawyer: decide whether Proviso signs a separate letter about the software, and whether the seller must sign anything.]

### 1. Purpose

- [The Arbiter agrees to decide escalated deliveries on orders created by the Buyer in its Proviso organization contract at address [contract address], under the rules of the contract and this agreement.]

### 2. Definitions

- [Order, delivery, escalation, line, claimed quantity, accepted quantity, final quantity, inspection window, contest window, the Account. Reference the explainer in section 10, not the source code.]

### 3. Appointment and term

- [Start date. End date or notice period. The Arbiter must still decide any escalation open at the end date.]

### 4. The Account

- [The Arbiter controls Stellar account [address]. It will keep the account funded for fees and will not share its keys. It will tell the Buyer within [one business day] if it loses control of the account.]

### 5. Duties on each escalation

- [Acknowledge within [2 business days]. Request evidence from both sides. Allow each side [N days] to respond. Decide each line within [10 calendar days] of escalation, never later than [30 calendar days]. Sign the decision from the Account. Provide a written decision to both sides and keep it for [N years].]

### 6. Limits

- [Final quantity per line between already accepted and claimed. No other remedy. The Arbiter acknowledges that the contract pays the seller at once on its decision and that this cannot be reversed.]

### 7. Independence and conflicts

- [Definition of a link, per section 6 of this pack. Disclosure before each order. Duty to refuse. What happens if a link is found later.]

### 8. Fees

- [Fixed fee per escalated delivery: [amount] [currency]. Optional retainer: [amount] per month. Payment terms: [N days] after the decision is signed. No fee depends on the outcome. Who pays: [Buyer / split].]

### 9. Silence and replacement

- [What counts as silence, per section 9.2. The Buyer may propose a replacement on any affected order after [N days]. The Arbiter accepts that it has no claim against the Buyer or the seller for being replaced.]

### 10. Confidentiality and data

- [Evidence and decisions are confidential. Retention period. Deletion on request after retention. No personal data on-chain. Access only through the Arbiter's own sign-in.]

### 11. Liability

- [Lawyer to draft. Note the locked-money case and who bears that risk. Cap, exclusions, no liability for the contract's own behaviour.]

### 12. Governing law and disputes about this agreement

- [Country, courts or arbitration body.]

### 13. Schedule A: the Buyer's settings

- [Inspection window: [N] days. Contest window: [N] days. Backup arbiter: [name, address]. Named contacts on both sides.]

### 14. Schedule B: the explainer

- [Attach section 10 of this pack.]

## 12. Checks against the issue

| Done when | Status |
|---|---|
| Limits match `ARCHITECTURE.md` sections 5.7 and 6.5 | Section 4 restates the per-line bound, the payment rule, the one-unresolved-delivery rule, the deadline rule, the three ways out and the no-timeout rule, in the same order and with the same function names |
| The locked-money risk is stated clearly | Section 2, repeated in sections 4.6, 9.5, 10, and clause 11 of section 11 |
| Response times fit 1 to 30 day windows | Section 5: default 10 days, hard limit 30 days, matched to the buyer's window settings |
| `make setup && make check` passes | Not run by the author of this file. Docs only |

## 13. Open items for the maintainer

- Who pays the fee, buyer or split. Decide with the lawyer per country.
- Whether a multi-signer Stellar account can sign `resolve` in the chosen wallet setup. Verify on testnet.
- Whether the web app must show the arbiter's name and fee to the seller before acknowledgement. PO-6 says the seller sees the arbiter. Consider adding the fee disclosure to that requirement.
- Candidate types to research in the first country: chamber of commerce, trade association mediation service, law firm with a fixed-fee mediation desk, accountancy body. Record candidates without personal data.
