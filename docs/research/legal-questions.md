# Legal and tax question pack

Roadmap task V-04. Feeds H-09 (legal approval, terms and privacy notice) and V-07 (continue, change or stop).

This pack is for a lawyer or tax adviser in any country. It has three parts:

1. A one-page description of how money moves in Proviso, who controls it and who can stop it.
2. The questions, grouped by topic. Each question names the product decision or requirement that depends on the answer.
3. A blank answer form to fill in once per country.

A topic checklist is at the end.

**This pack does not answer the questions and is not legal advice.** The answers belong in the answer form, and the decision they lead to belongs in `Decision.md`. The product decisions cited here are defaults the owner accepted on 2027-01-01 (`PRD.md` section 13). They are assumptions, not facts.

**How to use it**

- Give the adviser Part 1 and Part 2. Keep Part 1 as it is. It matches `docs/ARCHITECTURE.md` sections 5.4 and 5.5. If the adviser needs more detail, send those sections.
- Fill in one copy of Part 3 per country. Fill it in twice when the buyer and the seller are in different countries, once for each country, and mark the cross-border questions in both.
- Put no private data in the form: no names of people, no wallet addresses, no client documents, no account numbers.
- Record the result against V-04 in `ROADMAP.md`. Any change to a product decision becomes a Proposed entry in `Decision.md`.

**Words used below**

| Word | Meaning here |
|---|---|
| Organization | The buyer. A company, NGO or public body that deploys one contract and deposits its own money |
| Contract | The organization's on-chain program on the Stellar network. It holds the organization's USDC and moves it only through fixed functions |
| Seller | A supplier paid by the contract. Not a member of the organization |
| Arbiter | An address named on an order that can settle a contested delivery. Not a member |
| Project | Proviso, the people who publish the contract code, the SDK, the API and the web app |
| USDC | A US-dollar stablecoin issued by a third party. The only settlement token in v1 |

---

## Part 1: How money moves, who controls it, who can stop it

This page matches `docs/ARCHITECTURE.md` sections 5.4 (accounting) and 5.5 (contract functions). If they disagree, those sections win.

### The money itself

- The money is USDC, a stablecoin issued by a third party on the Stellar network. One organization uses one token (`ORG-1`, `PRD.md` 13.5).
- Each organization has its own contract. One organization's contract never holds another's money (`D-001`).
- The contract address holds the USDC. The contract's code decides when it moves. No person, including the project, has a key that can move the contract's funds outside its functions.
- The project never holds user keys. Each user signs with their own wallet. The project runs one server key that only signs sign-in challenges. That account holds no funds and has no role in any contract (`ARCHITECTURE.md` 7.5, `D-017`).
- The contract cannot be upgraded, paused for settlement, or overridden by an administrator (`D-002`, `Constraints.md` C1, C2). A bug can only be handled by freezing new activity, settling open orders and moving to a new contract.
- The contract charges no fee (`Constraints.md` M9). The project does not sponsor network fees. Each signer pays their own network fee.
- The USDC issuer can freeze an account or the contract. The project cannot override that (`PRD.md` section 6).

### The balances

Each contract keeps one unallocated balance and a set of budgets. Each budget has `available`, `reserved` and `spent`.

```
allocated = available + reserved + spent
custody   = unallocated + sum(available + reserved over all budgets)
token balance >= custody
```

### The movements

| Step | Who does it | What happens | Who can stop it |
|---|---|---|---|
| Deposit | Any address that holds USDC, signing with its own wallet. The contract cannot deposit into itself | USDC enters the contract. Unallocated rises | An Admin freeze blocks new deposits. The USDC issuer can freeze the depositor's account or the contract |
| Allocate or deallocate | A Finance member | Money moves between unallocated and a budget's available. Nothing leaves the contract | A freeze blocks allocation. A freeze never blocks deallocation |
| Reserve | The final approver on an order (an Approver member, never the requester) | The order's full total moves from available to reserved. If the budget is short, the approval fails and nothing changes (`PO-5`) | A freeze blocks approvals. Before the seller acknowledges, the requester or Finance can cancel and the money returns to available |
| Acknowledge | The seller | The order becomes Active. From here the buyer cannot end it before the deadline (`PO-8`). Fails after the deadline | The seller can instead decline, which returns the reserve to the budget |
| Pay | The assigned Receiver (review), the Arbiter (resolve) or an Admin who is not the requester (raise acceptance) | Accepted items are paid to the seller's payout address in the same transaction. Reserved falls, spent rises, custody falls. All payments go through one shared function (`DEL-3`, `Constraints.md` M8) | Nobody after it runs. Payment cannot be reversed. A freeze never blocks it. Only the USDC issuer can block the transfer |
| Close or cancel | The seller at any time while Active, or Finance after the deadline when no delivery is unresolved | Unpaid reserved money returns to the same budget's available. It goes nowhere else (`Constraints.md` M3) | A freeze never blocks it. Finance cannot close while a delivery is unresolved |
| Refund | The seller, voluntarily, including after the order closes | Paid money returns to the same budget. Spent falls, available rises, custody rises (`DIS-4`) | Nobody can force a refund (`PRD.md` section 6) |
| Withdraw | Two different people: a Finance member requests, an Admin who is not the requester approves (`BUD-4`) | Unallocated money leaves the contract to the named address. Reserved money can never be withdrawn or moved (`BUD-5`) | A freeze never blocks withdrawal. The USDC issuer can freeze |
| Reconcile | Anyone | USDC sent straight to the contract address, outside `deposit`, is credited to unallocated | Nobody |

### Who controls what

- **Admin** members manage members and rules, approve withdrawals, replace receivers, pay escalated items, propose a new arbiter, and can freeze. An Admin cannot touch reserved money. A stolen Admin key can add its own Finance member and drain unallocated money, and by deallocation the available part of budgets, but never reserves (`ARCHITECTURE.md` section 8).
- **Finance** members fund and empty budgets, request withdrawals, extend deadlines and close orders after the deadline.
- **Requesters** and **Approvers** create and approve orders. The same person cannot do both on one order. The receiver cannot be the requester or an approver (`DEL-5`).
- **Seller** and **Arbiter** are addresses on one order. They are not members. The seller cannot be the arbiter.
- **The project** controls none of the above. It cannot move, freeze or recover anyone's money, and it cannot recover lost keys.

### What "freeze" means

An Admin can freeze the contract. Freezing blocks deposits, allocations, order submissions and approvals. It never blocks acknowledgement, delivery, review, escalation, resolution, raised acceptance, deadline extension, arbiter replacement, refunds, closing, deallocation or withdrawal (`ARCHITECTURE.md` 5.8). A freeze lets an organization wind down. It cannot trap a seller's money.

### What can go wrong with the money

- **Silence never pays.** If the receiver does not review, the seller escalates to the arbiter. Nobody is paid because someone stayed silent (`DEL-6`, `D-005`).
- **Contested money can stay locked.** If the arbiter is silent and neither side takes one of the three ways out, the contested amount stays in the contract. There is no timeout by design (`D-006`, `ARCHITECTURE.md` 6.5).
- **The issuer can freeze.** A USDC balance below `custody` can only come from issuer action or a bug.
- **Payments cannot be reversed.** A refund is voluntary.

---

## Part 2: Questions

Answer each question for the country you are advising on. Questions marked **Cross-border** need an answer for the buyer's country and the seller's country, and a note on which law governs when they differ.

Each question ends with **Depends on**: the product decision (`D-xxx` from `Decision.md`, or `PRD 13.x` from `PRD.md` section 13), requirement (`ORG`, `BUD`, `PO`, `DEL`, `DIS`, `VIS` from `PRD.md` section 5), rule (`M`, `C`, `A` from `Constraints.md`) or roadmap task (`V`, `H`) that changes if the answer is unfavourable.

### A. Escrow

| ID | Question | Depends on |
|---|---|---|
| E-1 | Under your law, what is the contract when the organization deposits its own money and code pays a seller only for accepted items: an escrow, a trust, a deposit, a conditional payment, or something else? | `D-003`, `PRD.md` 12 ("Escrow or money-transmission rules apply"), `H-09` |
| E-2 | There is no third-party holder. The organization deposits, the code holds, the seller is paid by the code. Is there an "escrow agent" at all? If so, who: the organization, the project, or nobody? | `D-003`, `Constraints.md` M1, `ARCHITECTURE.md` section 1 principle 1 |
| E-3 | Does an escrow licence, registration, bond or trust-account rule apply to the organization that deploys the contract, to the project that publishes the code, or to neither? | `D-001`, `ORG-1`, `H-09` |
| E-4 | Reserved money can only go to the seller or back to the same budget. Nobody can upgrade, pause or override the contract. Does this fixed structure change the classification or reduce any duty? | `D-002`, `Constraints.md` C1, C2, M3, `BUD-5` |
| E-5 | When the seller acknowledges an order, what right does the seller get over the reserved money: a security interest, a pledge, a contractual promise, or nothing until delivery? This decides what the seller's screen may say about the reserve | `PO-6`, `PO-8`, `Constraints.md` A2, `ARCHITECTURE.md` 6.2 |
| E-6 | If the organization becomes insolvent while money is reserved, who owns the reserved money: the organization, the seller, or the creditors? Can an insolvency officer demand it, given that only the contract's functions can move it? | `PO-8`, `D-002`, `PRD.md` section 6 |
| E-7 | Must the order terms the seller sees before acknowledging (quantities, prices, deadline, windows, arbiter) form a written contract? What must be in it, and is a wallet signature a valid acceptance? | `PO-6`, `PO-12`, `Constraints.md` C4, `H-09` |
| E-8 | Are there limits on how long money may sit reserved? Deadlines can only be extended, never shortened | `PO-11`, `ARCHITECTURE.md` 5.5 (`extend_deadline`) |
| E-9 | Contested money can stay locked with no timeout if the arbiter is silent and both sides refuse the other ways out. Does your law require a way out, such as a court order or a time limit, and does its absence create liability for anyone? | `D-006`, `Constraints.md` C8, `ARCHITECTURE.md` 6.5 and 12 |
| E-10 | **Cross-border.** Buyer in one country, seller in another, contract on a public network. Which country's escrow or deposit rules apply, and can the parties choose? | `H-09`, `V-04`, `V-07` |

### B. Money transmission and payment services

| ID | Question | Depends on |
|---|---|---|
| MT-1 | Is the organization, the project, or any contributor a money transmitter, payment service provider, e-money issuer or virtual-asset service provider because the contract moves USDC from buyer to seller? | `Constraints.md` M1, M2, `PRD.md` 12, `H-09` |
| MT-2 | The project holds no key that can move money. Its only server key signs sign-in challenges and holds no funds. Does this remove the project from the regulated activity? | `D-017`, `ARCHITECTURE.md` 7.5, `Constraints.md` M2 |
| MT-3 | Does publishing open-source contract code and a web app that builds transactions for users to sign with their own wallets count as providing a payment service? | `D-025`, `Constraints.md` A1, `ARCHITECTURE.md` section 2 |
| MT-4 | The project runs an API and an indexer. They read chain events and store private data. They never move money. Does running them create a registration or reporting duty? | `Constraints.md` A3, `ARCHITECTURE.md` 7.4, 7.5 |
| MT-5 | The contract takes no fee. If a future contract version took a fee, would the answers to MT-1 to MT-4 change? | `PRD.md` 13.6, `Constraints.md` M9, section 5 |
| MT-6 | Do know-your-customer, sanctions-screening or anti-money-laundering duties fall on the organization when it pays a seller it chose itself? Must the app block certain addresses? | `PRD.md` section 6, `ARCHITECTURE.md` section 8, `H-09` |
| MT-7 | Any address can call `deposit`, and anyone can call `reconcile` to credit USDC sent straight to the contract. Does receiving money from unknown addresses create a duty to identify the sender or to refuse it? | `ARCHITECTURE.md` 5.4, 5.5 (`deposit`, `reconcile`), `BUD-1` |
| MT-8 | Withdrawals need two different people. Does your law require any further control, record or approval when an organization pays out from its own contract? | `BUD-4`, `ARCHITECTURE.md` 5.2 |
| MT-9 | **Cross-border.** Is paying a seller in another country in USDC a cross-border remittance, a foreign-exchange transaction, or a capital movement? Who must report it, and to whom? | `H-09`, `V-05`, `PRD.md` 12 |
| MT-10 | **Cross-border.** Does the seller need any licence or registration to receive USDC from a foreign buyer? | `V-05`, `H-09` |

### C. Stablecoin use

| ID | Question | Depends on |
|---|---|---|
| SC-1 | Is USDC on Stellar treated as money, e-money, a security, a crypto-asset, a payment instrument, or property in your country? | `PRD.md` 13.5, `ORG-1`, `D-001` |
| SC-2 | May organizations of the first-customer type (NGOs and grant-funded bodies) hold USDC and pay suppliers with it? Do public-funding, charity or grant rules forbid or limit it? | `PRD.md` 13.1, `PRD.md` 12 (highest risk), `V-02` |
| SC-3 | May a seller accept USDC as payment for goods or services? Must the invoice show a local-currency amount, and at which rate and time? | `DEL-3`, `VIS-4`, `V-05` |
| SC-4 | The USDC issuer can freeze an account or the contract. Who bears the loss between buyer and seller? Must users be warned in a particular form before they deposit or acknowledge? | `PRD.md` section 6, `ARCHITECTURE.md` section 8 ("Token issuer action"), `Constraints.md` A9 |
| SC-5 | Must the organization register its wallet, its contract or its USDC holdings with any authority before use? | `ORG-1`, `H-09` |
| SC-6 | Is converting USDC to local currency a regulated activity for the seller, and does that limit what the app may say about cash-out? | `V-05`, `PRD.md` 12 ("Seller cannot convert USDC") |
| SC-7 | How should the organization book unallocated, available, reserved and spent USDC in its accounts? Is reserved money still the organization's asset until it is paid? | `BUD-3`, `ARCHITECTURE.md` 5.4, `VIS-4`, `VIS-5` |
| SC-8 | Prices are fixed in USDC at submission and cannot change. If USDC loses its peg, does any rule decide who bears the loss? | `PO-12`, `Constraints.md` C4 |
| SC-9 | Amounts and wallet addresses are public on-chain. Does any procurement, confidentiality or competition rule forbid publishing purchase prices? | `PRD.md` section 6, `D-018`, `FLOW.md` section 2 |
| SC-10 | **Cross-border.** Does the seller's country limit receiving USDC from abroad: capital controls, declaration duties, or a ban on stablecoins? | `V-05`, `H-09` |

### D. Withholding tax and other tax

The contract pays the seller the full accepted amount in the same transaction and cannot withhold anything. v1 does not support withholding. If withholding is mandatory and cannot be met outside the contract, v1 does not fit that country (`PRD.md` 13.7, `Constraints.md` section 5).

| ID | Question | Depends on |
|---|---|---|
| WT-1 | Must a buyer withhold tax on payments to suppliers for goods or for services? At what rates, above what thresholds, and for which kinds of supplier? | `PRD.md` 13.7, `DEL-3`, `V-07` |
| WT-2 | If withholding applies, can the organization meet it outside the contract, for example by paying the tax separately from its own funds or by grossing up the price, while the seller still receives the full on-chain amount? Is that compliant? | `PRD.md` 13.7, `DEL-3`, `Constraints.md` M8, M9, `ARCHITECTURE.md` 5.9 |
| WT-3 | Is there an exemption route the pilot could use, such as goods-only purchases, small-supplier thresholds or registered suppliers? | `PRD.md` 13.7, `V-07` |
| WT-4 | **Cross-border.** Does withholding depend on where the seller is resident? Does a tax treaty change the rate? Which documents must the seller give the buyer, such as a residency certificate? | `PRD.md` 13.7, `H-09` |
| WT-5 | What is the tax point: the on-chain payment time, the delivery acceptance, or when the seller converts to local currency? Which exchange rate must be used for reporting? | `VIS-2`, `VIS-4`, `D-024` |
| WT-6 | Does paying in USDC change VAT, sales tax or reverse-charge treatment, including for cross-border supply? What must the invoice show? | `VIS-4`, `VIS-5` |
| WT-7 | An order may be paid in several partial payments, one per accepted delivery. Is each payment a separate taxable event, and what must the payment export record for each? | `DEL-2`, `DEL-3`, `DEL-4`, `VIS-4` |
| WT-8 | A seller can refund paid money to the budget, including after the order closes. How is a refund taxed and documented, for both sides? | `DIS-4`, `ARCHITECTURE.md` section 12 |
| WT-9 | If the arbiter is paid for its work outside the contract, is that payment subject to withholding or VAT? | `V-06`, `DIS-1` |
| WT-10 | Does holding USDC create tax events for the organization, such as gains or losses on the balance, or reporting of crypto-asset holdings? | `BUD-1`, `SC-7`, `VIS-4` |

### E. Data protection

The chain holds wallet addresses, amounts, quantities, prices, timestamps and salted SHA-256 hashes of names, descriptions and documents. It is public and permanent. Names, emails, descriptions, documents and the salts live only in the project's database and private file storage (`FLOW.md` section 2, `D-018`, `D-023`). Sellers and arbiters are not members but their addresses and order data are stored too.

| ID | Question | Depends on |
|---|---|---|
| DP-1 | Are wallet addresses personal data under your law, when they belong to a person, and when they belong to a company? | `D-018`, `FLOW.md` section 2, `Constraints.md` A6 |
| DP-2 | On-chain data cannot be changed or deleted. Does any of it fall under a right to deletion or correction? If the salt is deleted off-chain so the hash can no longer be linked to the description, does that satisfy a deletion request? | `D-018`, `D-023`, `Constraints.md` C7, `ARCHITECTURE.md` 7.3 |
| DP-3 | Who is the controller and who is the processor: the organization, the project, or both? Does the answer differ for members, sellers and arbiters? | `ARCHITECTURE.md` 7.5, `ORG-2`, `H-09` |
| DP-4 | What must the privacy notice say, and is the interface statement "amounts and wallet addresses are public" enough as a disclosure? | `PRD.md` section 6, `H-09` |
| DP-5 | When a deletion request arrives, the project can delete names, descriptions, documents and salts. Which records must instead be kept for accounting, tax or audit retention, and for how long? | `D-022`, `VIS-4`, `VIS-6`, `ARCHITECTURE.md` 7.4 |
| DP-6 | Evidence photos may show people, premises or signatures. What rules apply to uploading, storing and showing them, and what must the uploader be told? | `DEL-1`, `DEL-8`, `ARCHITECTURE.md` 7.5 ("Scan uploads") |
| DP-7 | Sign-in uses a wallet signature and an HTTP-only session cookie, with no password. Email is optional and used for notifications. Is consent or a cookie notice required for either? | `D-017`, `VIS-3`, `Constraints.md` A7 |
| DP-8 | Read-only auditor and funder access to private documents is planned. On what legal basis may the organization share a seller's data with its auditor or funder? | `VIS-6`, `PRD.md` section 14 (first row) |
| DP-9 | Logs must hold no private data. Does any rule require logs, such as access logs for security, that would conflict with that? | `Constraints.md` A6, `ARCHITECTURE.md` section 8 |
| DP-10 | **Cross-border.** If the database and files are hosted in a third country, which transfer rules apply for the buyer's and the seller's data? | `ARCHITECTURE.md` 7.2, 7.5, `FLOW.md` section 2, `H-09` |
| DP-11 | **Cross-border.** A seller's data is held by a buyer's organization in another country. Which country's rights does the seller have, and who must answer a request? | `ARCHITECTURE.md` 7.5, `H-09` |

### F. Arbitration

The arbiter is an address named on the order. The seller sees it before acknowledging. On a contested delivery, the arbiter sets a final accepted quantity between what the receiver accepted and what the seller claimed, and the contract pays only the increase. The arbiter can direct money only to the seller or leave it in the order. Both sides can agree a replacement arbiter. There is no timeout (`DIS-1`, `DIS-2`, `DIS-3`, `D-006`).

| ID | Question | Depends on |
|---|---|---|
| AR-1 | Is the arbiter's decision an arbitration award, an expert determination, or a plain contractual mechanism under your law? Which formal rules follow from that? | `DIS-1`, `DIS-2`, `D-006`, `V-06` |
| AR-2 | The arbiter's power is bounded: a number between accepted and claimed, money only to the seller or left in place. Does this bounded power still count as arbitration, and does that matter? | `DIS-1`, `DIS-2`, `ARCHITECTURE.md` 5.7 |
| AR-3 | Must the arbiter be licensed, accredited, independent by law, or from a recognised body? May an organization rather than a person act as arbiter? | `V-06`, `ARCHITECTURE.md` 6.5 |
| AR-4 | The seller sees and accepts the arbiter by acknowledging the order with a wallet signature. Is that a valid agreement to arbitrate? Must it be in writing, separate, or signed in a particular way? | `PO-6`, `ARCHITECTURE.md` 5.5 (`acknowledge_po`), `H-09` |
| AR-5 | Can either party go to court despite the arbiter? If a court orders the money moved, nobody can move it outside the contract's functions. What follows for the parties and for the project? | `D-002`, `Constraints.md` C1, C2, M3, `ARCHITECTURE.md` section 12 |
| AR-6 | If the arbiter is silent, the contested money can stay locked with no time limit. Is that term enforceable, and is it unfair or void for small sellers or consumers? | `D-006`, `Constraints.md` C8, `PRD.md` 12 |
| AR-7 | Replacing the arbiter needs an Admin proposal and the seller's acceptance of the same address. Does your law add formal steps? | `DIS-3`, `ARCHITECTURE.md` 5.5 (`propose_arbiter`, `accept_arbiter`) |
| AR-8 | An Admin can pay more of a contested claim without the arbiter, and the seller can drop a dispute. Do these one-sided settlements during a dispute raise any issue? | `DIS-3`, `D-008`, `ARCHITECTURE.md` 5.2 |
| AR-9 | Evidence is a photo or document whose hash and time are on-chain and whose content is off-chain. Are the hash and the on-chain timestamp admissible proof of what was delivered and when? | `DEL-1`, `DEL-8`, `D-018`, `ARCHITECTURE.md` 7.3 |
| AR-10 | Who pays the arbiter, and is the arbiter liable for a wrong decision within the bounded range? The contract pays no arbiter fee | `V-06`, `Constraints.md` M9 |
| AR-11 | **Cross-border.** When buyer and seller are in different countries, what are the seat, governing law and language of the arbitration? Is the arbiter's decision enforceable in both countries, and does an international convention apply? | `H-09`, `V-06` |

---

## Part 3: Answer form, one per country

Copy this section once per country. Do not put in it: names of people, wallet addresses, client documents, account numbers, or anything from a real purchase.

### Country header

| Field | Value |
|---|---|
| Country (ISO 3166-1 alpha-2 code) | |
| Role in the pilot (buyer country, seller country, arbiter country, hosting country; tick all that apply) | |
| Paired country for cross-border questions, if any | |
| Date of advice | |
| Adviser reference (firm or file number only) | |
| Law current as of | |
| Scope limits stated by the adviser | |
| Roadmap task this answers | V-04 |

### Answers

One row per question ID from Part 2. Add rows as needed.

Short answer: Yes, No, Depends, or Unknown.
Confidence: High, Medium or Low, as stated by the adviser.
Effect: Fits (no change), Needs change (say which decision or requirement), or Blocks (v1 cannot be used in this country as is).

| Question ID | Short answer | Plain-language summary | Legal source (law, article, guidance) | Confidence | Effect on the cited decision or requirement | Follow-up needed |
|---|---|---|---|---|---|---|
| E-1 | | | | | | |
| E-2 | | | | | | |
| E-3 | | | | | | |
| E-4 | | | | | | |
| E-5 | | | | | | |
| E-6 | | | | | | |
| E-7 | | | | | | |
| E-8 | | | | | | |
| E-9 | | | | | | |
| E-10 | | | | | | |
| MT-1 | | | | | | |
| MT-2 | | | | | | |
| MT-3 | | | | | | |
| MT-4 | | | | | | |
| MT-5 | | | | | | |
| MT-6 | | | | | | |
| MT-7 | | | | | | |
| MT-8 | | | | | | |
| MT-9 | | | | | | |
| MT-10 | | | | | | |
| SC-1 | | | | | | |
| SC-2 | | | | | | |
| SC-3 | | | | | | |
| SC-4 | | | | | | |
| SC-5 | | | | | | |
| SC-6 | | | | | | |
| SC-7 | | | | | | |
| SC-8 | | | | | | |
| SC-9 | | | | | | |
| SC-10 | | | | | | |
| WT-1 | | | | | | |
| WT-2 | | | | | | |
| WT-3 | | | | | | |
| WT-4 | | | | | | |
| WT-5 | | | | | | |
| WT-6 | | | | | | |
| WT-7 | | | | | | |
| WT-8 | | | | | | |
| WT-9 | | | | | | |
| WT-10 | | | | | | |
| DP-1 | | | | | | |
| DP-2 | | | | | | |
| DP-3 | | | | | | |
| DP-4 | | | | | | |
| DP-5 | | | | | | |
| DP-6 | | | | | | |
| DP-7 | | | | | | |
| DP-8 | | | | | | |
| DP-9 | | | | | | |
| DP-10 | | | | | | |
| DP-11 | | | | | | |
| AR-1 | | | | | | |
| AR-2 | | | | | | |
| AR-3 | | | | | | |
| AR-4 | | | | | | |
| AR-5 | | | | | | |
| AR-6 | | | | | | |
| AR-7 | | | | | | |
| AR-8 | | | | | | |
| AR-9 | | | | | | |
| AR-10 | | | | | | |
| AR-11 | | | | | | |

### Cross-border pair

Fill in once per buyer-country and seller-country pair.

| Field | Value |
|---|---|
| Buyer country code | |
| Seller country code | |
| Questions answered jointly for the pair (IDs) | |
| Governing law the adviser recommends for the order terms | |
| Governing law the adviser recommends for the arbitration | |
| Conflicts between the two countries' answers (IDs and one line each) | |

### Summary for V-07

| Field | Value |
|---|---|
| Blocking issues (question IDs and one line each) | |
| Decisions or requirements that need change (IDs) | |
| Registrations, licences or notices required before a pilot | |
| Retention periods that apply to off-chain data | |
| Withholding tax applies to supplier payments (Yes, No, Depends) | |
| Can withholding be met outside the contract (Yes, No, Not applicable) | |
| Estimated time and cost to comply (ranges only) | |
| Recommended result for `PRD.md` 13.7 in this country (Fits, Needs change, Does not fit) | |
| Proposed `Decision.md` entries to write (titles only) | |
| Open questions the adviser could not answer | |

---

## Topic checklist

| Topic | Question IDs | Count | Cross-border questions | Decisions and requirements cited |
|---|---|---|---|---|
| Money flow description (Part 1) | n/a | 1 page | Yes (seller and buyer may be anywhere) | `ARCHITECTURE.md` 5.4, 5.5, 5.8, 6.5, 7.5, 8; `D-001`, `D-002`, `D-005`, `D-006`, `D-017`; `ORG-1`, `PO-5`, `PO-6`, `PO-8`, `PO-11`, `BUD-4`, `BUD-5`, `DEL-3`, `DEL-5`, `DEL-6`, `DIS-4`; M3, M8, M9, C1, C2; `PRD.md` 6, 13.5 |
| Escrow | E-1 to E-10 | 10 | E-10 | `D-001`, `D-002`, `D-003`, `D-006`; `ORG-1`, `PO-6`, `PO-8`, `PO-11`, `PO-12`, `BUD-5`; M1, M3, A2, C1, C2, C4, C8; `PRD.md` 6, 12; `H-09`, `V-04`, `V-07` |
| Money transmission | MT-1 to MT-10 | 10 | MT-9, MT-10 | `D-017`, `D-025`; `BUD-1`, `BUD-4`; M1, M2, M9, A1, A3; `PRD.md` 6, 12, 13.6; `H-09`, `V-05` |
| Stablecoin use | SC-1 to SC-10 | 10 | SC-10 | `D-001`, `D-018`; `ORG-1`, `BUD-3`, `PO-12`, `DEL-3`, `VIS-4`, `VIS-5`; A9, C4; `PRD.md` 6, 12, 13.1, 13.5; `V-02`, `V-05`, `H-09` |
| Withholding tax | WT-1 to WT-10 | 10 | WT-4, WT-6 | `D-024`; `BUD-1`, `DEL-2`, `DEL-3`, `DEL-4`, `DIS-1`, `DIS-4`, `VIS-2`, `VIS-4`, `VIS-5`; M8, M9; `PRD.md` 13.7; `V-06`, `V-07`, `H-09` |
| Data protection | DP-1 to DP-11 | 11 | DP-10, DP-11 | `D-017`, `D-018`, `D-022`, `D-023`; `ORG-2`, `DEL-1`, `DEL-8`, `VIS-3`, `VIS-4`, `VIS-6`; A6, A7, C7; `PRD.md` 6, 14; `H-09` |
| Arbitration | AR-1 to AR-11 | 11 | AR-11 | `D-002`, `D-006`, `D-008`, `D-018`; `PO-6`, `DEL-1`, `DEL-8`, `DIS-1`, `DIS-2`, `DIS-3`; M3, M9, C1, C2, C8; `PRD.md` 12; `V-06`, `H-09` |
| Per-country answer form (Part 3) | all | 62 rows | Pair section | `V-04`, `V-07`, `PRD.md` 13.7 |

Every question in Part 2 cites at least one decision, requirement, rule or roadmap task. The form holds no field for private data.
