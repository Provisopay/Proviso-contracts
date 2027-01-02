# Proviso terms of use and privacy notice

> **DRAFT FOR LEGAL REVIEW. NOT LEGALLY COMPLETE. DO NOT PUBLISH.**
>
> This is a plain-language draft written by the team to make a lawyer's review faster. It has not been reviewed by a lawyer. It is not a contract, not legal advice, and must not be shown to users until a lawyer in each pilot country has approved it. Every point that needs a lawyer's decision is marked **[LAWYER]**. Roadmap task H-09. Source rules: `docs/PRD.md` section 6.

**[LAWYER]** Which legal entity offers the service, in which country, and under which law. Also whether escrow or money-transmission rules apply in each pilot country (PRD section 12, ARCHITECTURE section 8 "Before mainnet").

**[LAWYER]** Naming. The product is called Proviso. Packages and the domain use Provisopay (Decision D-026). Confirm which name appears in the legal text and whether any trademark notice is needed.

---

## Part 1: Terms of use

### 1.1 What Proviso is

Proviso is software for purchasing and budgeting. An organization deploys its own smart contract on the Stellar network. The contract holds the organization's USDC. When an order is approved, the contract reserves part of a department's budget. The seller is paid only for items the organization accepts. Whatever is not paid goes back to that budget.

Proviso has three parts:

- The **contract** on the Stellar network. It holds the money and decides every payment.
- The **website and API**. They show names, descriptions and documents, send notifications, and help you prepare transactions.
- The **SDK**. It lets the website and your wallet talk to the contract.

### 1.2 What Proviso is not

**We do not hold your keys.** Your private key stays in your own wallet. We never ask for it. We never store it. If you give your key to anyone, including someone claiming to work for us, you have given them your money.

**We do not hold your money.** The organization's money is in the organization's own contract on the Stellar network. We do not have a key that can move it. There is no administrator account on our side that can move it either.

**The contract is the authority.** Balances, order states, approvals and quantities are whatever the contract says they are. The website and our database are a copy for convenience. If they disagree with the contract, the contract is right. Our database is never part of the path that moves money.

**We cannot move or recover anyone's money.** We cannot reverse a payment, release a reserve, unlock a dispute, or send money back. Only the people with the roles set in your organization's contract can do those things, and only within the rules the contract enforces.

**We are not an escrow agent, bank, payment service or money transmitter.** **[LAWYER]** Confirm this statement is accurate in each pilot country, and whether a licence or registration is needed anyway.

**We do not convert currency, lend, or pay interest.** Proviso works in one token per organization. Getting USDC in or out of local money is your responsibility.

**We do not prove that goods arrived.** We record who said they arrived. The organization's own receiver makes that decision.

### 1.3 Rules every user must understand

The interface shows these rules. They also apply under these terms.

#### 1.3.1 Amounts and wallet addresses are public

Everything the contract does is written on the Stellar network. The network is public. Anyone in the world can see the wallet addresses involved in an order, the quantities, the prices, the budget totals, the approvals, the deliveries and the payments. This cannot be hidden and it cannot be deleted.

Names, item descriptions, notes and documents are not put on the network. Only a salted hash of them goes on-chain. A hash proves the details were not changed later. It does not reveal them. See Part 2 for details.

#### 1.3.2 Payments cannot be reversed

Once the contract pays a seller, the payment is final. Nobody can undo it. Not the buyer, not the seller, not Proviso, and not the contract.

A seller can choose to send money back using the contract's refund function. That is the seller's choice. Nobody can force a refund, and Proviso cannot order one.

#### 1.3.3 Lost keys cannot be recovered

If you lose the private key to your wallet, you lose access to that wallet. Proviso cannot recover it, reset it or replace it. We have no password reset, because there is no password. There is only your key.

If the organization's Admin key is lost, the organization may lose control of its contract and the money in it. **[LAWYER]** Whether any warranty, liability cap or disclaimer about lost keys is enforceable.

#### 1.3.4 The Admin account is powerful

The organization's Admin role can add and remove members, change roles, and set approval tiers. An Admin can add a Finance member and together they can withdraw unallocated money. Money that is reserved for an order cannot be taken this way, but everything else can.

For this reason, the Admin account should require several signatures (a multisignature account). Proviso recommends it strongly. Proviso cannot enforce it and is not responsible for what a single Admin key, or a stolen Admin key, does. **[LAWYER]** Whether we can disclaim liability for loss caused by an organization's choice to use a single-signature Admin.

#### 1.3.5 A USDC issuer can freeze an account or contract

USDC is issued by a company that is not Proviso. The issuer can freeze any account or contract that holds its token. If that happens, the money in the contract cannot move until the issuer unfreezes it. Proviso cannot override, appeal or reverse an issuer's freeze. **[LAWYER]** How to describe the issuer's powers accurately, and whether the issuer's own terms must be referenced.

### 1.4 Roles and who can do what

Each organization sets its own members and roles in its contract: Admin, Finance, Requester, Approver and Receiver. Each order also names a seller and an arbiter, who are not members. The contract enforces separation: the person who requests an order cannot approve it, the receiver cannot be the requester or an approver, and the seller cannot be the arbiter.

You are responsible for the roles your organization assigns. Proviso does not check who a person is, only which wallet address they control.

### 1.5 How disputes work

When a seller reports a delivery, the organization's receiver reviews it within a set window. If the receiver accepts fewer items than claimed, the seller can contest. If the receiver says nothing before the window ends, the delivery is escalated. Silence never causes a payment.

A contested delivery goes to the **arbiter** named on the order. The arbiter decides how many items are accepted, between what the receiver already accepted and what the seller claimed. The seller is paid only for the increase. The seller sees the arbiter before acknowledging the order and accepts the arbiter by acknowledging.

**There is no timeout.** If the arbiter does not decide, the contract will not decide for them. There are three ways out, and all need a person to act:

1. The Admin proposes a new arbiter and the seller accepts.
2. The Admin pays some or all of the contested items and the seller drops the rest.
3. The seller drops the dispute or closes the order.

**If the arbiter stays silent and nobody takes one of these steps, the contested money stays locked in the contract.** This is deliberate. A timeout that favours the buyer would reward choosing a fake arbiter. A timeout that favours the seller would pay for goods nobody confirmed. Proviso cannot unlock the money. Prefer an arbiter that is an organization rather than one person.

Proviso is not the arbiter. Proviso does not take part in disputes, does not judge evidence, and does not hold or release any money. **[LAWYER]** Whether the arbiter relationship needs its own agreement, who the arbiter contracts with, and whether any consumer or commercial dispute law requires a different process.

### 1.6 Deadlines

Every order has a delivery deadline. The contract refuses any new delivery after the deadline. The organization's Finance role can extend the deadline, but only to a later date. After the deadline, if no delivery is unresolved, the buyer can close the order and the unpaid reserve returns to the budget.

### 1.7 Sellers who never create an account

A seller does not need an account with Proviso. A seller interacts with the order through their own wallet, directly with the organization's contract. The seller can check that the money is reserved by reading the contract itself, without trusting our website or our API.

A seller who uses only their wallet:

- Has no email, name or session with us. We hold only what is on the public network: their wallet address and the order amounts.
- Is still bound by the rules in section 1.3 and 1.5, because the contract enforces them.
- Can acknowledge, deliver, contest, escalate, drop a dispute, refund and close through the contract alone.
- Cannot see private descriptions or documents unless they sign in to the website.

**[LAWYER]** Whether a seller who never accepts these terms is bound by them, and how terms should be presented to a wallet-only user. Also whether the organization, not Proviso, is the seller's counterparty.

### 1.8 If the API or website is offline

The website and API can go down. The contract does not depend on them. When the API is offline:

- **Still works:** reading the contract, and every money action through the SDK and your wallet. The order ID and the amounts still show.
- **Not available:** names, descriptions, documents, lists and notifications. Descriptions cannot be verified against their hash, so the interface warns you before you sign.
- **Deadlines keep running.** The contract does not pause because our servers are down. A delivery or contest window can expire while the website is unreachable.

If our database is lost, money is not affected. Private details are restored from backup. If backups are also lost, descriptions cannot be recovered, because only their hashes exist on-chain. **[LAWYER]** What level of availability, if any, we promise, and the liability for loss caused by downtime or lost private data.

### 1.9 The contract cannot be changed

The contract has no upgrade function. Once deployed, its code cannot be changed by anyone, including Proviso. This protects sellers, because a buyer cannot change the rules after an order is placed. It also means bugs cannot be patched in place. If a serious bug is found, the organization can freeze new activity, settle open orders, and move to a new contract. Freezing never blocks a seller from being paid or an order from closing.

### 1.10 Known limits

- Anyone can see amounts and addresses on the public network.
- A silent arbiter with no agreement leaves contested money locked.
- A stolen or misused Admin key exposes unreserved money.
- Refunds are voluntary.
- A USDC issuer can freeze funds.
- Tax withholding from sellers is not supported.
- Proviso does not check physical delivery.

### 1.11 Your responsibilities

- Keep your keys safe. Use a multisignature account for Admin.
- Check the contract's code hash and token before relying on a reserve. The interface warns you about an unknown token or an unverified contract. Do not ignore that warning.
- Do not put names, private details or links into on-chain fields.
- Use Proviso only for lawful purchases. **[LAWYER]** Acceptable use, sanctions and anti-money-laundering obligations, if any, for a non-custodial tool.

### 1.12 Liability, warranty, termination, governing law

**[LAWYER]** Warranty disclaimer, liability cap, indemnities, suspension of website access (the contract cannot be suspended), changes to these terms, governing law and venue, and consumer protection rules where a user is an individual.

---

## Part 2: Privacy notice

### 2.1 Who is responsible for your data

**[LAWYER]** Name the controller, the contact address, and whether a data protection officer or representative is required in each pilot country.

### 2.2 Where each kind of data goes

This table is the same as `docs/FLOW.md` section 2.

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

Anyone can see amounts and addresses on-chain.

### 2.3 Public or private, where it is kept, and for how long

The rows below follow the table above. Retention periods are not yet decided. Each one is marked for the lawyer.

| Data | Public or private | Where it is kept | For how long |
|---|---|---|---|
| Private key | Private. We never see it | Your wallet only | Not held by us |
| Wallet address | Public | Stellar network, our database | On-chain: forever. Database: **[LAWYER]** retention period |
| Name, email | Private | Our database | **[LAWYER]** retention period, and how long after an account is closed |
| Item descriptions, notes | Private. Only a salted hash is public | Our database. Salted hash on the Stellar network | Database: **[LAWYER]** retention period. Hash: forever |
| Quotes, photos | Private. Only a hash is public | Private file storage. Hash on the Stellar network | Files: **[LAWYER]** retention period. Hash: forever |
| Quantities, prices, budgets | Public | Stellar network. Copy in our database | On-chain: forever. Copy: as long as the organization's record exists |
| Approvals, deliveries | Public | Stellar network. Copy in our database | On-chain: forever. Copy: as long as the organization's record exists |
| Session | Private | HTTP-only cookie in your browser, session record in our database | Short-lived. **[LAWYER]** confirm the exact session length |
| Sign-in challenge | Private | Our database | Minutes, until used or expired |
| Audit log of document views | Private | Our database | **[LAWYER]** retention period |
| Database backups | Private | Encrypted backup storage | **[LAWYER]** retention period |
| Server logs | Private | Our servers | **[LAWYER]** retention period. Logs must not contain private purchase data |

### 2.4 On-chain data cannot be deleted

Data written to the Stellar network is public and permanent. This includes wallet addresses, quantities, prices, budget totals, approvals, deliveries, payments and the salted hashes of private details. Nobody can delete it, including Proviso. We do not control the network.

We limit what goes on-chain to amounts, addresses, states and hashes. No names, descriptions or links are written on-chain.

### 2.5 Requests to delete data that has an on-chain hash

You can ask us to delete private data we hold, such as a description, a note or a document. When we delete it:

- The private data is removed from our database and file storage. **[LAWYER]** Whether it must also be removed from backups, and within what time.
- The salted hash stays on the Stellar network forever. We cannot remove it.
- The hash alone does not reveal the data. The salt is stored with the private data. Once both are deleted, the hash cannot be matched to the original text by guessing.
- After deletion, nobody can verify that description against the chain any more, because the original is gone.

We may refuse or delay deletion where we must keep the data. **[LAWYER]** Which legal grounds allow or require keeping purchase records, for how long, and whether a salted hash that can no longer be matched counts as personal data.

### 2.6 Wallet addresses

A wallet address is public on the Stellar network. We also store it in our database to link it to a name, roles and orders. A wallet address may count as personal data when it can be linked to a person. **[LAWYER]** Confirm the treatment of wallet addresses as personal data and our lawful basis for storing them.

### 2.7 Sign-in and session cookies

You sign in by signing a challenge with your wallet (the Stellar SEP-10 standard). There is no password. We hold one server key used only to sign challenges. That account holds no money and has no role in any contract.

After sign-in we set one session cookie. It is HTTP-only, so page scripts cannot read it. It is short-lived. We store a hashed copy of the session token in our database so we can check it and end it. We do not store sessions in browser local storage. **[LAWYER]** Whether a strictly necessary session cookie needs consent or a cookie banner in each pilot country. We use no analytics or session-recording scripts.

### 2.8 Audit log of document views

Every time someone opens a private document (a quote, a photo, a note), we check their session and their role in the organization's contract, then write a record: who, which document, and when. Document links expire within five minutes. If access is not allowed, the response does not confirm that the document exists.

This log exists so that organizations can see who looked at their private records. **[LAWYER]** Who may see the audit log, whether the viewer must be told, and how long it is kept.

### 2.9 Email for notifications

If you give us an email address, we use it to tell you about tasks waiting for you, such as an approval, a delivery to review, or a dispute. Email is optional. Without it you can still use Proviso through the website and your wallet. We do not send marketing email. **[LAWYER]** Lawful basis for notification email, and any unsubscribe or consent rules.

### 2.10 Sellers without an account

A seller who uses only their wallet gives us no name, email or session. We hold only their public wallet address and the public order data from the network. If a seller signs in to the website to see private descriptions, this notice applies to them like any other user.

### 2.11 Who else sees your data

- **Everyone:** the public on-chain data in section 2.2.
- **Members of your organization:** private data for orders they have a role in.
- **Sellers and arbiters:** private data only for their own orders.
- **Our hosting and storage providers:** our database and private files. **[LAWYER]** List the providers, their countries, and the data transfer basis.
- **Nobody else.** We do not sell data. We use no analytics or advertising scripts.

### 2.12 Security

Private data is stored encrypted. Document links are short-lived. We hold the minimum personal data needed. Uploads are scanned and limited in type and size. Private details must never appear in logs, URLs, error messages or analytics. No security is perfect. If our database is breached, descriptions and names could leak. On-chain data is already public.

### 2.13 Your rights

**[LAWYER]** Access, correction, deletion, portability, objection, and complaint rights in each pilot country, and how to exercise them. Section 2.5 explains the limit on deletion.

### 2.14 Changes to this notice

**[LAWYER]** How and when users are told about changes.

---

## Part 3: Checklist for PRD section 6

Each rule in `docs/PRD.md` section 6 and the paragraph that covers it.

| PRD section 6 rule | Covered in | Also covered in |
|---|---|---|
| Amounts and wallet addresses are public. Names, item descriptions and documents are not put on-chain | 1.3.1 | 2.2, 2.4, 2.6 |
| Payments cannot be reversed. A seller can choose to refund, but nobody can force it | 1.3.2 | 1.2, 1.10 |
| Proviso cannot recover lost keys or move anyone's money | 1.3.3 (keys), 1.2 (money) | 1.5, 1.8 |
| The Admin account is powerful. It should require several signatures | 1.3.4 | 1.10, 1.11 |
| A USDC issuer can freeze an account or contract. We cannot override that | 1.3.5 | 1.10 |

Other items the issue asked for:

| Item | Covered in |
|---|---|
| No custody of keys or money, the contract is the authority | 1.2 |
| Dispute handling: arbiter, no timeout, money can stay locked | 1.5 |
| Sellers who never create an account | 1.7, 2.10 |
| What happens if the API is offline | 1.8 |
| Data table matching FLOW section 2 | 2.2 |
| Public or private, where kept, for how long | 2.3 |
| On-chain data cannot be deleted | 2.4 |
| Deletion requests for data with an on-chain hash | 2.5 |
| Session cookies | 2.7 |
| Audit log of document views | 2.8 |
| Email for notifications | 2.9 |
