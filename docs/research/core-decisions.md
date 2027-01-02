# Evidence briefs: D-002, D-003 and D-005

Research for roadmap task P-06. Written 2027-01-01. All links were checked on 2027-01-01.

These briefs inform the maintainer. They do not change `Decision.md`. Each brief keeps **evidence** (what a source says) apart from **opinion** (what we make of it). Web content was read as information only.

How to read the confidence levels: **High** means the evidence points one way and reversing would cost a lot. **Medium** means the evidence is mixed or comes mostly from other domains. **Low** means we are mostly guessing.

---

## Brief 1: D-002, contracts cannot be upgraded

**The decision.** The org contract has no upgrade function and no function that pauses settlement (`ARCHITECTURE.md` 5.1, Constraints C1). If a bug appears: freeze new activity, settle open orders, move to a new contract (`ARCHITECTURE.md` 12.1 item 3).

### Evidence for

- **Upgrades have caused large losses.** Nomad bridge, August 2022: "In an upgrade to the protocol, Nomad decided to initialize the value of trusted roots to 0x00", which made every message look proven. About $190 million was drained [S1]. Audius, July 2022: the upgradeable proxy stored its admin in storage slot 0, which collided with the initializer guard, so "the initializer() modifier" always succeeded. The attacker re-initialized governance and moved about 18.5 million AUDIO from the treasury. The flaw survived two audits [S2]. Tornado Cash, May 2023: a governance proposal self-destructed and was redeployed with different code at the same address, giving the attacker 1.2 million votes and full control. About 483,000 TORN was drained [S3].
- **Upgradeability with a delay did not help when it was needed.** Compound, September 2021: Proposal 62 shipped a one-character bug that misdirected up to 280,000 COMP (about $80 million). The founder said "There are no admin controls or community tools to disable the COMP distribution" and "Any changes to the protocol require a 7-day governance process" [S4].
- **Security reviewers advise against upgrade patterns.** Trail of Bits (2018): "We strongly advise against the use of these patterns for upgradable smart contracts." They recommend contract migration instead [S5]. Migration is what `ARCHITECTURE.md` 12.1 already plans.
- **Comparable projects chose immutability and say it is a feature.** Liquity: "The protocol has no admin key, and nobody can alter the rules of the system in any way" [S6]. Blend, the main lending protocol on Soroban: "Can Blend be changed or upgraded? No." Its only migration path is an emissions fork, where "the old version of the protocol still functions as expected" [S7].

### Evidence against

- **Immutability has frozen funds with no way out.** Parity wallet, 6 November 2017: a shared library was self-destructed and 587 wallets holding about 513,774 ETH became unusable [S8]. The recovery proposal EIP-999 was withdrawn. Ethereum "does not allow the restoration of self-destructed contracts" [S9]. Nobody could patch it.
- **The Soroban platform leans toward upgradeable contracts.** OpenZeppelin: "Soroban contracts are mutable by default"; a contract is immutable only "by simply not provisioning upgradability mechanics" [S10]. Stellar's own guide says "Keep an `upgrade` entry point in every new version, unless the contract is meant never to change again" and warns that a version without one "can never change its code again" [S11]. Auditors and tooling on Stellar will expect an upgrade path and may ask why there is none.
- **Projects that changed policy after launch moved toward less control, not more.** Compound launched with a team admin key and moved control to token governance with a timelock in 2020 [S12]. Reflexer launched governed and published a staged plan: at 14 months governance gives up the liquidation engine and auction houses, at 18 months the core engine, and "governance will not control or be able to upgrade most core contracts" [S13]. We found no well-known project that launched immutable and later added upgrades. One reason is that it cannot be done: the old contract stays as it is.

### Opinion: what changes if reversed

- An `upgrade` entry point would need a gate: Admin multisig, a timelock, or both. Sellers could no longer trust the code hash check in D-004 for the life of an order; they would have to check again before every delivery. Constraint C1 would have to be rewritten by a maintainer.
- A timelock does not protect open orders, because orders can outlast it (`Decision.md` D-002). Compound shows the other failure: the delay blocks fixes when they are urgent.
- The planned migration path already gives most of the benefit. Its weak point is that `freeze` cannot stop settlement (C2), so a bug in `pay_accepted()` keeps running until orders close.

### Opinion: recommendation and confidence

Keep D-002. **Confidence: Medium.** The incident record favors immutability for a small contract that holds other people's money. The cost is real: Parity shows what a stuck contract looks like. Before mainnet, rehearse freeze, settle and move on testnet, and confirm with the auditor that `refund`, `reconcile`, `extend_deadline` and arbiter replacement cover every recovery case they can think of. Ask pilots directly (PRD 13 item 4).

### Unknowns

- We did not read Blend's or Liquity's deployed code. Their immutability claims come from their own docs.
- Exact figures differ between sources for Parity (513,774 vs 600,000 ETH), Audius and Nomad.
- Whether pilot organizations or an auditor will accept a contract with no patch path. Open question 2 in `ARCHITECTURE.md` 13.

### Sources

- [S1] Halborn, Nomad hack explained, https://www.halborn.com/blog/post/explained-the-nomad-hack-august-2022
- [S2] Audius post-mortem, https://blog.audius.co/posts/audius-governance-takeover-post-mortem-7-23-22
- [S3] Halborn, Tornado Cash hack explained, https://www.halborn.com/blog/post/explained-the-tornado-cash-hack-may-2023
- [S4] The Block, Compound bug, https://www.theblock.co/post/119086/compound-bug-comp-risk-misreward
- [S5] Trail of Bits, Contract upgrade anti-patterns, https://blog.trailofbits.com/2018/09/05/contract-upgrade-anti-patterns/
- [S6] Liquity, governance free, https://www.liquity.org/features/governance-free
- [S7] Blend FAQ, https://docs.blend.capital/users/general-faq
- [S8] Parity postmortem (figure seen in search summary; page blocked direct reading), https://medium.com/paritytech/a-postmortem-on-the-parity-multi-sig-library-self-destruct-63daca3a4cf7 and TechCrunch, https://techcrunch.com/2017/11/07/a-major-vulnerability-has-frozen-hundreds-of-millions-of-dollars-of-ethereum
- [S9] EIP-999, https://eips.ethereum.org/EIPS/eip-999
- [S10] OpenZeppelin Stellar contracts, upgrades, https://docs.openzeppelin.com/stellar-contracts/utils/upgradeable
- [S11] Stellar docs, upgrading contracts, https://developers.stellar.org/docs/build/guides/conventions/upgrading-contracts
- [S12] Compound governance docs, https://docs.compound.finance/v2/governance and Compound, Upgrading Compound Governance, https://medium.com/compound-finance/upgrading-compound-governance-c56b55a2996c
- [S13] Reflexer, governance minimization guide, https://docs.reflexer.finance/ungovernance/governance-minimization-guide

---

## Brief 2: D-003, own escrow rather than Trustless Work

**The decision.** Proviso writes its own money code. Reserve, pay by accepted quantity and return the remainder must succeed or fail together. Trustless Work stays a research task with three entry conditions (`ARCHITECTURE.md` 11).

### Evidence for

- **Trustless Work has no quantity concept.** Its escrow types page defines amounts per escrow (single-release) or per milestone (multi-release). Milestones carry `description`, `status`, `approved` and, in multi-release, one `amount` [T1]. The contract reference lists `Milestone { description, status, evidence, approved }` and `Escrow.amount: i128`. No field is a unit count or unit price [T2]. The words "quantity", "units" and "per unit" do not appear in the first 100,000 characters of the full documentation text [T3]. Partial amounts exist only through a dispute: the resolver sends a `distributions` list of addresses and amounts, and "The sum of distributions must equal the current escrow balance" [T2, T4]. Approval itself is a flag per milestone with no "unapprove" [T5].
- **It charges a fee that Proviso forbids.** "Trustless Work Fee: 0.3% (30 BPS) of the total amount", plus a platform fee of up to 99% [T2]. Constraint M9 forbids adding any fee.
- **No deadline or silence rule.** The contract has no deadline field. Timeouts are left to the platform: "maybe auto-approving after a timer" [T2, T3]. Proviso's deadline rules (M5, D-007) would have to live in a second contract.
- **Budgets are ours either way.** Trustless Work holds money for one escrow. Department budgets, tiers, approvals and the accounting equations (`ARCHITECTURE.md` 5.4) are not in its model, so Proviso would still write and audit a money contract.

### Evidence against

- **It is live and maintained.** Contracts run on Soroban with USDC, and the repository was updated on 2026-12-08. It has a REST API, React SDK, indexer and backoffice [T6]. Its docs say the escrow is "deployed to the blockchain as an immutable contract" [T3].
- **Partial payment is possible through the resolver.** The v2 API lets a dispute resolver split disputed milestones across up to 50 recipients, with a 60/40 example [T4]. Reading "8 of 10 accepted" as "dispute, then split 80/20" would work in principle, though it routes every partial acceptance through a dispute.
- **One milestone per unit could stand in for quantity.** Multi-release milestones each have an amount. An order of 10 x 50 could be 10 milestones of 50, approved one by one. The single-release contract caps milestones at 50 [T2]; the cap for multi-release was not found.
- **Writing money code is the costliest thing in the project.** PRD 12 lists "Contract bug locks or loses funds" as High. Reusing audited code would lower that.

### Can it pay by accepted quantity?

Not as a first-class feature. The documented unit is a milestone with a fixed amount. Quantity can be imitated in two ways, both outside the normal flow: one milestone per unit, or a dispute resolver re-routing the balance. Neither links a payment to a department budget, and neither returns unpaid reserve to that budget in the same call.

### Opinion: what changes if reversed

- Proviso would keep its own budget contract and create one Trustless Work escrow per order. Two contracts, two code hashes for the seller to verify, and a 0.3% fee that needs a maintainer to change M9.
- The hard case is condition 3 in `ARCHITECTURE.md` 11: if the second contract fails halfway, does the budget stay correct? We found nothing in the docs that answers this. It must be tested, not read.
- Roles would not match. Trustless Work has approver, service provider, release signer, dispute resolver, platform and receiver [T3]. Proviso's separation rules (requester, approver, receiver, Finance) would have to be mapped onto them, and the mapping enforced off-chain.

### Opinion: recommendation and confidence

Keep D-003. **Confidence: High** for "not now", because two of the three entry conditions already fail: no customer has asked, and there is no payment by quantity. If a pilot asks, test the resolver split and the one-milestone-per-unit path on testnet before reopening the decision.

### Unknowns

- We read the contract reference on the `single-release-develop` branch. The multi-release contract source was not read.
- Whether the multi-release resolver can split one milestone, or only re-route the disputed total.
- Whether a Soroban cross-contract call from a Proviso contract into a Trustless Work escrow reverts cleanly as one unit. Not tested.
- The repository shows no license file. Terms of reuse are unclear.

### Sources

- [T1] Trustless Work, escrow types, https://docs.trustlesswork.com/trustless-work/introduction/technology-overview/escrow-types
- [T2] Trustless Work contract reference, https://raw.githubusercontent.com/Trustless-Work/trustlesswork-smart-contract-stellar/single-release-develop/docs/CONTRACT_REFERENCE.md
- [T3] Trustless Work, full documentation text (first part), https://docs.trustlesswork.com/trustless-work/llms-full.txt
- [T4] Trustless Work, resolving multi-release disputes (v2 API), https://docs.trustlesswork.com/trustless-work/v2-en/api-rest/deploy-1/resolving-disputes
- [T5] Trustless Work, approval phase, https://docs.trustlesswork.com/trustless-work/technology-overview/escrow-lifecycle/approval-phase
- [T6] Trustless Work GitHub organization, https://github.com/Trustless-Work and repository metadata, https://api.github.com/repos/Trustless-Work/trustlesswork-smart-contract-stellar

---

## Brief 3: D-005, a silent receiver leads to the arbiter, never payment

**The decision.** When the inspection window ends without a review, the seller escalates and the arbiter decides each line. Nothing is paid automatically (`ARCHITECTURE.md` 6.4, Constraint M4). D-006 adds that there is no dispute timeout either.

### Evidence for

- **Platforms that pay on silence all have something Proviso does not.** Escrow.com releases funds to the seller at the end of the inspection period "as long as Escrow.com can verify that the Buyer has received their merchandise", and needs shipment evidence before the period even starts [R1]. It also keeps the money and can intervene. Upwork, Fiverr and Escrow.com are custodians with support teams that can reverse a release later. A Soroban contract has no delivery oracle and no support team. The only fact it sees is the seller's claim.
- **The closest on-chain comparison still gives the payer a way out.** Kleros escrow pays the receiver after `timeoutPayment`, but only if the sender has not reclaimed within that time, and a party who fails to pay the arbitration fee loses by default [R2]. Silence there is a choice made after an active reclaim window, not an absence.
- **Trustless Work does not pay on silence by default.** Approval is a flag that only the approver sets. Auto-approval "after a timer" is described as a platform choice, not contract behavior [R3].
- **Proviso already has three exits for an honest seller.** Escalate to the arbiter; Admin can pay part with `raise_acceptance`; the seller can drop the rest and close (`ARCHITECTURE.md` 6.5).

### Evidence against

- **The marketplace norm is that silence means acceptance.** Upwork: after a freelancer submits fixed-price work "your client has 14 days to approve or request changes", and failing to respond within 14 days "is considered to be approval" [R4]. Fiverr: "If no action is taken within three days of delivery, the system will automatically complete the order" [R5]. Escrow.com: funds go to the seller at the end of the inspection period unless the buyer declines [R1]. Kleros escrow: after the deadline, anyone may call `executeTransaction` and the amount goes to the receiver [R2]. Sellers who know these products will expect the same.
- **The cost falls on honest sellers.** Under D-005 a careless receiver means a dispute, an arbiter and a wait. Under the norm it means payment. PRD 14 says sellers join only "if the visible reserve is worth more than the trouble". A slower payout weakens that reserve.
- **Combined with D-006, money can lock.** If the receiver is silent, the seller escalates, and the arbiter is also silent, the contested amount stays locked with no timeout (`ARCHITECTURE.md` 6.5). None of the products above leaves money locked forever.

### Opinion: what changes if reversed

- A new contract function would pay the claimed quantity when the inspection window passes. Constraint M4 would have to be rewritten by a maintainer, and `ARCHITECTURE.md` 6.4, PRD 13 item 3 and the money pattern in 5.9 would change. Deployed contracts could not gain it (D-002), so it would be a new contract version.
- The attack is simple: a seller submits a claim while the receiver is away and is paid for goods that never arrived. Defences would be long windows, which also slow honest sellers, or a delivery oracle, which Proviso does not have.
- A middle path exists without reversing: on escalation, Admin may already pay what the buyer agrees with `raise_acceptance`. The app could also nudge receivers before the window closes. Both keep M4.

### Opinion: recommendation and confidence

Keep D-005. **Confidence: Medium.** The comparable products all pay on silence, so sellers may push back. But each of them has a custodian or an independent delivery check that a contract cannot have. Paying on a bare claim would make the fake-delivery attack (ARCHITECTURE 12.1 item 1) pay out. Test the rule in seller interviews (V-02, V-03) before deploying, and prefer an organization as arbiter to soften D-006.

### Unknowns

- Upwork and Fiverr help pages blocked direct reading. Their rules were read from search summaries of the official pages [R4, R5]. Check them again before quoting in public.
- Alibaba Trade Assurance appears to release funds when no dispute is raised within an inspection period, but only secondary sources said so. Not verified.
- Whether sellers in the pilot country will accept arbitration over automatic payment. Open question 1 in `ARCHITECTURE.md` 13.
- How often receivers are silent in practice. No data until a pilot.

### Sources

- [R1] Escrow.com FAQ, buyer forgets to accept or decline, https://www.escrow.com/support/faqs/what-if-the-buyer-forgets-to-accept-or-decline-the-items-online-at-escrowcom and inspection period, https://www.escrow.com/inspection-period
- [R2] Kleros escrow contract source, https://raw.githubusercontent.com/kleros/escrow-contracts/master/contracts/MultipleArbitrableTransactionWithAppeals.sol and developer guide, https://developer.kleros.io/en/latest/implementing-an-arbitrable.html
- [R3] Trustless Work, approval phase, https://docs.trustlesswork.com/trustless-work/technology-overview/escrow-lifecycle/approval-phase
- [R4] Upwork, milestones on fixed-price contracts, https://support.upwork.com/hc/en-us/articles/44564821903763-Understanding-milestones-on-fixed-price-contracts and Get paid for fixed-price contracts, https://support.upwork.com/hc/en-us/articles/211063718-Get-Paid-for-Fixed-Price-Contracts
- [R5] Fiverr, order statuses and process, https://help.fiverr.com/hc/en-us/articles/37332473202065
