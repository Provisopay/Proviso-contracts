# Decision sheet: finish planning

**Answered 2027-01-01: the owner accepted all seven.** Recorded as D-001 to D-026 in [Decision.md](../Decision.md). Prepared by an agent.

Your answers finish P-06 to P-09 and, once the license file is added, P-10. That opens gate G1, so contract feature work can start.

**Quick answer:** reply "accept all", or "accept all except 3 and 5".

| # | Choice | Recommendation | Confidence |
|---|---|---|---|
| 1 | License | Apache-2.0 for all four repos | High |
| 2 | Name | Keep Proviso as the product, use Provisopay for packages and the domain | Medium |
| 3 | Can contracts be upgraded? | No | Medium |
| 4 | Build our own escrow? | Yes | Medium |
| 5 | What if the receiver is silent? | The seller goes to the arbiter. Never automatic payment | Medium |
| 6 | Product defaults | Accept, and test them in interviews | Medium |
| 7 | The other 21 technical decisions | Accept as a group | High |

Choices 3 to 5 matter most. They are very hard to change once real money is in a contract.

## 1. License (P-09)

**Recommendation: Apache-2.0.**

| Option | Good | Bad |
|---|---|---|
| **Apache-2.0** | Anyone can use it, including in a paid product. Contributors also grant rights to their patents. `soroban-sdk` and the Stellar SDK use it | Competitors can copy the code |
| MIT | Shortest and best known | Says nothing about patents |
| AGPL-3.0 | Anyone running a changed version as a service must share their changes | Some companies avoid it, and it makes selling a closed version harder once others contribute |

**Main drawback:** a competitor can copy everything. The PRD already says the advantage must come from customers, not code.

**Contributors:** no separate agreement is needed. Apache-2.0 says contributions come under the same license unless the contributor states otherwise.

**Dependencies checked:** every direct dependency is MIT, Apache-2.0, or a choice of the two. Two indirect ones in the web app need attention. Both come from Stellar Wallets Kit 2.8.0:

- `@lobstrco/signer-extension-api` 2.0.0 is **GPL-3.0**. Shipping it could put the whole built web app under GPL terms. Version 3.0.0 is Apache-2.0, but the kit still asks for 2.0.0.
- `@reown/appkit` has its **own custom license**, not a standard open-source one. Someone needs to read its terms.

This does not block choosing a license. It must be solved before the web app is released, by replacing the version or leaving those wallets out.

## 2. Name (P-08)

**Recommendation: keep Proviso as the product name, and use Provisopay wherever a name must be unique.**

| Checked | Proviso | Provisopay |
|---|---|---|
| .com, .org and .app domains | Taken | No registration found |
| npm | `proviso` and `proviso-sdk` taken | `provisopay` not found |
| crates.io | Taken | Not found |
| GitHub | Taken | Yours |

"Not found" means it looked free that day. It can still be reserved or refused.

**Trademarks found:**

- **US, "PROVISO", [97211789](https://tsdr.uspto.gov/statusview/sn97211789).** Owned by Delta Intelligent Building Technologies. Covers mobile software for setting up building controllers. Published for opposition on 2026-12-15, and already registered in Canada.
- **UK, "Proviso IT", [UK00004378445](https://www.ipo.gov.uk/t-tmj/tm-journals/2026-021/UK00004378445.html).** Filed in April 2026 for IT support. Seen in search results only; the page would not open for me.

Both are for different products, so this looked like a caution, not a clear conflict. **Later the same day, a wider search found closer matches:** see [trademark-search.md](../research/trademark-search.md). This is not legal advice: ask a trademark lawyer before launch.

**If you accept:** the SDK becomes `@provisopay/sdk`, because `proviso-sdk` is taken on npm. Consider registering provisopay.com soon.

## 3. Contracts cannot be upgraded (D-002)

**Recommendation: accept.**

- **For:** if the buyer could replace the code, they could take back money the seller is relying on. This promise is the main reason to use a blockchain here.
- **Against:** a bug cannot be fixed in place. You would freeze new orders, settle open ones and move to a new contract.
- **Makes it safer:** an outside audit, and a pilot with capped balances.
- **Change your mind if:** pilot organizations refuse it, or the auditor advises against it.

## 4. Our own escrow (D-003)

**Recommendation: accept.**

- **For:** reserving the budget, paying for 8 of 10 items and returning the rest must succeed or fail together.
- **New evidence:** Trustless Work's [documentation](https://docs.trustlesswork.com/trustless-work/introduction/technology-overview/escrow-types) describes paying fixed amounts per milestone. I found no payment by accepted quantity. I read search summaries and did not test it.
- **Against:** we must write, test and pay to audit code that holds money, when a working escrow already exists.
- **Change your mind if:** a customer asks for it and it can pay by quantity.

## 5. A silent receiver (D-005)

**Recommendation: accept.**

- **For:** automatic payment would let a seller be paid for goods that never arrived.
- **Against:** honest sellers wait longer when a receiver is careless. If the arbiter is silent too, that money can stay locked, because there is no timeout (D-006).
- **Change your mind if:** sellers say in interviews that they will not accept it. Ask them before the contract is deployed.

## 6. Product defaults (P-07, PRD section 13)

Accepting means "build on this for now". Interviews can still change it.

| PRD | Question | Default | My view |
|---|---|---|---|
| 1 | First customer | NGOs and grant-funded groups | Accept. They must prove spending to a funder |
| 2 | Who confirms delivery | A named receiver, then an arbiter | Accept |
| 3, 4 | Silent receiver, upgrades | See choices 5 and 3 | |
| 5 | First token | USDC | Accept |
| 6 | How the project earns money | Undecided, no fee in v1 | Accept for now. A contract cannot gain a fee later, so charge for the app or support instead |
| 7 | Withholding tax | Assumed not needed | **Unproven.** Check before choosing a pilot country |
| 8 | Enough people per order | 4, or 3 with one approval | **Unproven.** Ask in every interview |

## 7. The other technical decisions (P-06)

Each is explained in [Decision.md](../Decision.md). I suggest accepting all 21. Look at these five first:

| ID | Decision | Why look |
|---|---|---|
| D-006 | No dispute timeout | Money can stay locked if everyone refuses to act |
| D-009 | Four repos | One contract change can need four releases. They now exist, so changing back costs more |
| D-014 | Next.js | Lowest confidence. Accept now and look again before building screens |
| D-016 | Stellar Wallets Kit | Accept only if the license problem in choice 1 is solved |
| D-024 | Balances inside money events | Accept, then confirm the size in C-02 |

The rest: D-001, D-004, D-007, D-008, D-010 to D-013, D-015, D-017 to D-023.

## After you answer

1. **You:** add the Apache-2.0 license to each repo. On GitHub: Add file, Create new file, name it `LICENSE`, then Choose a license template. Save it to a new branch and open a pull request. Agents may not edit this file.
2. **Agent:** record your answers in `Decision.md` and the PRD, and update the license fields and the roadmap.
3. **You:** confirm P-06 to P-10 are done. Agents may not mark Human tasks Done.
4. **Agent:** relabel issues as they become unblocked, and check whether issues 1 to 3 are still needed.
