# License options for Proviso

**Roadmap task:** P-09. **Checked:** 2027-01-01. **Author:** agent.

This page extends section 1 of [docs/plans/decision-sheet.md](../plans/decision-sheet.md) with sources. The owner has already accepted Apache-2.0 ([D-025](../Decision.md)). This page records the evidence behind that choice, checks every direct dependency, and lists what still has to be fixed before the web app ships. It is not legal advice. A lawyer should read section 5 before the first release.

## 1. Summary

| Question | Answer |
|---|---|
| Recommended license | Apache-2.0, the same in all four repos |
| Main drawback | Anyone, including a competitor, can copy the code and run a paid hosted version without sharing anything back |
| Direct dependencies | All 24 are MIT, Apache-2.0, or a choice of the two. None blocks any of the three licenses compared |
| Problems found | Two indirect web packages, both pulled in by Stellar Wallets Kit 2.8.0: `@lobstrco/signer-extension-api` 2.0.0 (GPL-3.0) and `@reown/appkit` 1.8.21 (Reown Community License, not open source). Tracked as U-19 |
| Contributor agreement | No CLA. Ask for a DCO sign-off on every commit |
| Different license per repo | Possible, but not recommended. See section 6 |

## 2. What the license has to fit

These facts come from `docs/PRD.md`, `docs/ARCHITECTURE.md` and `docs/Constraints.md`.

- Four public repos: contracts (Rust), SDK, API and web (TypeScript).
- The contract's WebAssembly is published on a public ledger. Anyone can read the bytes whatever the license says.
- Sellers check the deployed contract by comparing its code hash with a published release. A license that allowed hidden changes would not stop a copy, but it does not need to. The hash check does that.
- The project may sell a hosted service later. The PRD says the advantage must come from customers and trust, not from secret code.
- Outside contributors will arrive through Drips Wave. They need clear terms before their first pull request.
- `package.json` in the SDK, API and web repos still says `"license": "UNLICENSED"`. That is correct until a `LICENSE` file exists. The owner changes both together.

## 3. The licenses compared

Three licenses were compared, as the issue asks: one permissive with a patent grant (Apache-2.0), one short permissive (MIT) and one strong copyleft (AGPL-3.0). MPL-2.0 is mentioned once as a middle option.

| | Apache-2.0 | MIT | AGPL-3.0 |
|---|---|---|---|
| Type | Permissive, with an explicit patent grant | Permissive, very short | Strong copyleft, with a network clause |
| For users (organizations and sellers) | Free to use, change and run privately or as a service. Must keep the notice file | Same as Apache-2.0, without the patent grant | Free to use. Anyone who changes it and lets others use it over a network must publish their changed source |
| For contributors | Section 5 of the license says a contribution is under Apache-2.0 unless the contributor says otherwise. Each contributor also grants a patent license for their contribution | No words about contributions or patents. Projects usually rely on custom and a sign-off | Contributions come in under AGPL-3.0. Some employers forbid staff from contributing to AGPL projects |
| For a future paid product | A hosted paid version is allowed. Released code stays open, so the paid part must be service, support or trust | Same as Apache-2.0 | A paid hosted version is allowed, but all changes running in it must be published. A closed version is only possible if every contributor agreed to it, which needs a CLA |
| For the smart contract | Fits. `soroban-sdk` and the Stellar SDK use it. The patent grant protects deployers from patent claims by contributors | Fits. Slightly weaker because of patents | Awkward. The contract runs on every validator, not on the project's servers, and the bytes are already public. The network clause adds obligations without adding openness. Who must offer source, and how, is unclear |
| Compatible with all direct dependencies | Yes | Yes | Yes. Permissive code may be included in an AGPL work |
| Compatible with the two indirect wallet packages | GPL-3.0 package: no, unless the web app itself is distributed under GPL terms. Reown: the license does not forbid it, but Reown's terms still bind Proviso | Same as Apache-2.0 | GPL-3.0 package: yes, GPL-3.0 and AGPL-3.0 allow combining. Reown: no. AGPL forbids adding restrictions to the combined work, and Reown adds many |
| Used by | Stellar SDKs, TypeScript, drizzle-orm | Most of the npm dependencies | Grafana, Mastodon, MinIO |

**MPL-2.0** is file-level copyleft: changed files must be published, new files need not. It would let a paid product add closed modules while the core stays open. It was rejected because no dependency uses it, it is less familiar to contributors, and the project has no plan for closed modules.

### Apache-2.0 and GPL-3.0

The Apache Software Foundation states the rule in one direction: Apache-2.0 code can be included in a GPLv3 project, but GPLv3 code cannot be included in an Apache project ([source](https://www.apache.org/licenses/GPL-compatibility.html)). That is why the LOBSTR package matters and the other direction does not.

## 4. Dependency licenses

All versions are the exact pins in each repo's manifest. Licenses were read from the registry record for that exact version on 2027-01-01. Registry records repeat the `license` field of the package's own `package.json` or `Cargo.toml`.

### Contracts (`Cargo.toml`, `contracts/org/Cargo.toml`)

| Package | Version | Use | License | Source |
|---|---|---|---|---|
| soroban-sdk | 30.1.0 | contract | Apache-2.0 | [crates.io](https://crates.io/crates/soroban-sdk/30.1.0), [repo](https://github.com/stellar/rs-soroban-sdk) |
| proptest | 1.12.0 | dev | MIT OR Apache-2.0 | [crates.io](https://crates.io/crates/proptest/1.12.0), [repo](https://github.com/proptest-rs/proptest) |

### SDK (`package.json`)

| Package | Version | Use | License | Source |
|---|---|---|---|---|
| @stellar/stellar-sdk | 17.5.0 | runtime | Apache-2.0 | [npm](https://www.npmjs.com/package/@stellar/stellar-sdk/v/17.5.0), [repo](https://github.com/stellar/js-stellar-sdk) |
| @biomejs/biome | 2.6.12 | dev | MIT OR Apache-2.0 | [npm](https://www.npmjs.com/package/@biomejs/biome/v/2.6.12), [repo](https://github.com/biomejs/biome) |
| @types/node | 26.6.12 | dev | MIT | [npm](https://www.npmjs.com/package/@types/node/v/26.6.12), [repo](https://github.com/DefinitelyTyped/DefinitelyTyped) |
| typescript | 7.1.2 | dev | Apache-2.0 | [npm](https://www.npmjs.com/package/typescript/v/7.1.2), [repo](https://github.com/microsoft/TypeScript) |
| vitest | 5.1.2 | dev | MIT | [npm](https://www.npmjs.com/package/vitest/v/5.1.2), [repo](https://github.com/vitest-dev/vitest) |

### API (`package.json`)

| Package | Version | Use | License | Source |
|---|---|---|---|---|
| drizzle-orm | 0.45.4 | runtime | Apache-2.0 | [npm](https://www.npmjs.com/package/drizzle-orm/v/0.45.4), [repo](https://github.com/drizzle-team/drizzle-orm) |
| fastify | 5.12.10 | runtime | MIT | [npm](https://www.npmjs.com/package/fastify/v/5.12.10), [repo](https://github.com/fastify/fastify) |
| pg | 8.23.1 | runtime | MIT | [npm](https://www.npmjs.com/package/pg/v/8.23.1), [repo](https://github.com/brianc/node-postgres) |
| pg-boss | 12.44.1 | runtime | MIT | [npm](https://www.npmjs.com/package/pg-boss/v/12.44.1), [repo](https://github.com/timgit/pg-boss) |
| zod | 4.6.7 | runtime | MIT | [npm](https://www.npmjs.com/package/zod/v/4.6.7), [repo](https://github.com/colinhacks/zod) |
| @biomejs/biome | 2.6.12 | dev | MIT OR Apache-2.0 | as above |
| @types/node | 26.6.12 | dev | MIT | as above |
| @types/pg | 8.23.1 | dev | MIT | [npm](https://www.npmjs.com/package/@types/pg/v/8.23.1), [repo](https://github.com/DefinitelyTyped/DefinitelyTyped) |
| drizzle-kit | 0.31.11 | dev | MIT | [npm](https://www.npmjs.com/package/drizzle-kit/v/0.31.11), [repo](https://github.com/drizzle-team/drizzle-orm) |
| tsx | 4.23.18 | dev | MIT | [npm](https://www.npmjs.com/package/tsx/v/4.23.18), [repo](https://github.com/privatenumber/tsx) |
| typescript | 7.1.2 | dev | Apache-2.0 | as above |
| vitest | 5.1.2 | dev | MIT | as above |

Note: drizzle-orm is Apache-2.0 while drizzle-kit, from the same team, is MIT. Both are fine.

### Web (`package.json`)

| Package | Version | Use | License | Source |
|---|---|---|---|---|
| @creit.tech/stellar-wallets-kit | 2.8.0 | runtime | MIT | [npm](https://www.npmjs.com/package/@creit.tech/stellar-wallets-kit/v/2.8.0), [repo](https://github.com/Creit-Tech/Stellar-Wallets-Kit) |
| @tanstack/react-query | 5.109.0 | runtime | MIT | [npm](https://www.npmjs.com/package/@tanstack/react-query/v/5.109.0), [repo](https://github.com/TanStack/query) |
| next | 16.5.3 | runtime | MIT | [npm](https://www.npmjs.com/package/next/v/16.5.3), [repo](https://github.com/vercel/next.js) |
| react | 19.3.1 | runtime | MIT | [npm](https://www.npmjs.com/package/react/v/19.3.1), [repo](https://github.com/react/react) |
| react-dom | 19.3.1 | runtime | MIT | [npm](https://www.npmjs.com/package/react-dom/v/19.3.1), [repo](https://github.com/react/react) |
| @biomejs/biome | 2.6.12 | dev | MIT OR Apache-2.0 | as above |
| @tailwindcss/postcss | 4.3.5 | dev | MIT | [npm](https://www.npmjs.com/package/@tailwindcss/postcss/v/4.3.5), [repo](https://github.com/tailwindlabs/tailwindcss) |
| @types/node | 26.6.12 | dev | MIT | as above |
| @types/react | 19.3.4 | dev | MIT | [npm](https://www.npmjs.com/package/@types/react/v/19.3.4), [repo](https://github.com/DefinitelyTyped/DefinitelyTyped) |
| @types/react-dom | 19.3.0 | dev | MIT | [npm](https://www.npmjs.com/package/@types/react-dom/v/19.3.0), [repo](https://github.com/DefinitelyTyped/DefinitelyTyped) |
| tailwindcss | 4.3.5 | dev | MIT | [npm](https://www.npmjs.com/package/tailwindcss/v/4.3.5), [repo](https://github.com/tailwindlabs/tailwindcss) |
| typescript | 7.1.2 | dev | Apache-2.0 | as above |
| vitest | 5.1.2 | dev | MIT | as above |

### Indirect web packages flagged in the decision sheet

Both are direct dependencies of `@creit.tech/stellar-wallets-kit` 2.8.0, which is also the newest version on npm on 2027-01-01. The web repo's `pnpm-lock.yaml` resolves them to the versions below.

| Package | Resolved version | License | Status on 2027-01-01 | Source |
|---|---|---|---|---|
| @lobstrco/signer-extension-api | 2.0.0 | GPL-3.0 | Still GPL-3.0. Versions 2.1.0, 3.0.0 (latest) and 3.1.0-rc.1 are Apache-2.0. The kit still pins 2.0.0 exactly | [npm](https://www.npmjs.com/package/@lobstrco/signer-extension-api), [repo](https://github.com/Lobstrco/signer-extension-api) |
| @reown/appkit | 1.8.21 | "SEE LICENSE IN LICENSE.md", the Reown Community License Agreement of 25 August 2025 | Still custom. The repo's main branch carries the same agreement. Version 2.0.0 is now the latest tag; its license field was not read | [npm](https://www.npmjs.com/package/@reown/appkit/v/1.8.21), [LICENSE.md as shipped](https://unpkg.com/@reown/appkit@1.8.21/LICENSE.md), [repo](https://github.com/reown-com/appkit) |

What the Reown Community License says, in plain words, as read from the shipped `LICENSE.md`:

- Free for education, research, and for building your own apps up to 500 monthly active users or 2,500,000 remote calls a month. Above that a paid license is required. Reown can change the thresholds.
- Any change you make to AppKit belongs to Reown. You must mark changed files and hand over source on request.
- Products must connect through Reown's gateway and the WalletConnect network unless Reown agrees otherwise.
- The materials are treated as confidential.
- Distributions must carry a Reown copyright notice and a copy of the agreement.
- Disputes go to arbitration in Delaware. Reown can change the terms going forward.

This is not an open-source license. It cannot be mixed into an Apache-2.0 or AGPL-3.0 promise about the web app as a whole.

## 5. Incompatible combinations

| # | Combination | Problem | Fix |
|---|---|---|---|
| 1 | Web app under Apache-2.0 or MIT, shipping `@lobstrco/signer-extension-api` 2.0.0 | The built bundle sent to browsers is one work that contains GPL-3.0 code. GPL-3.0 code cannot be included in an Apache project. The whole bundle would have to be offered under GPL-3.0 terms | Move to 2.1.0 or later, which is Apache-2.0. The kit pins 2.0.0 exactly, so this needs a pnpm override in the web repo (lockfile, locked) or the LOBSTR module left out of the kit setup. Best: ask the kit to raise the pin. Tracked in U-19 |
| 2 | Web app under AGPL-3.0, shipping `@reown/appkit` | AGPL-3.0 does not allow adding restrictions to the combined work. The Reown agreement adds usage limits, confidentiality and a network requirement. The two cannot be distributed together as one AGPL work | Leave the WalletConnect wallets out, or do not choose AGPL for the web app |
| 3 | Web app under Apache-2.0, shipping `@reown/appkit` | Not a license conflict in the strict sense. Apache-2.0 does not restrict what the combined work may contain. But Proviso must still obey Reown's terms: the 500 monthly active user limit, the notice, the confidentiality clause and the arbitration clause. A public repo that says "Apache-2.0" while one bundled part is under a confidential, user-capped license misleads users | Same as above: leave those wallets out, or read and accept the terms in writing and say so in the README. Tracked in U-19 |
| 4 | Contract under AGPL-3.0, anything else | No dependency conflict. `soroban-sdk` is Apache-2.0 and may be included in an AGPL work. The problem is meaning, not compatibility: the network clause has no clear application to code that runs on a public ledger | Do not choose AGPL for the contract |
| 5 | Any license with `"license": "UNLICENSED"` left in `package.json` | Tools such as `license-checker` and H-10's script will report the project's own packages as unlicensed | Owner changes the field to `Apache-2.0` when adding the `LICENSE` file |

No direct dependency is incompatible with any of the three licenses.

### Dependencies with more than one license

`proptest` and `@biomejs/biome` are offered as "MIT OR Apache-2.0". The user picks one. Proviso should pick Apache-2.0 for both, so that every notice in the project reads the same way. Record that choice in H-10's report. A dual license is a choice, not a combined obligation, so there is nothing else to do.

## 6. One license for everything, or one per repo

| Option | Good | Bad |
|---|---|---|
| Apache-2.0 everywhere (recommended) | One rule to explain. The SDK can be reused by anyone, which helps sellers build their own reserve check. Matches the Stellar tools | A competitor can run a hosted copy |
| Contract and SDK Apache-2.0, web and API AGPL-3.0 | Protects the hosted product: anyone running a changed web app or API as a service must publish their changes. The contract stays free for sellers and auditors | Blocks the WalletConnect wallets (row 2 above). Some NGOs and companies will not deploy AGPL code on their own servers, which the PRD allows. Contributors need to understand two sets of terms. AGPL without a CLA also closes the door on a closed paid version, which D-025 already accepts |
| Contract AGPL-3.0, apps permissive | None found | Wrong way round. The contract is already public on the ledger and AGPL adds unclear duties there |

A split only pays off if the business plan depends on stopping hosted copies. The PRD says the plan depends on customers and trust instead. If that changes, the split can be applied to future releases of the web and API repos. The contract should stay Apache-2.0 whatever happens, so that deployed releases never change terms under a seller.

## 7. Contributor agreement or sign-off

| Mechanism | Needed? | Why |
|---|---|---|
| Contributor License Agreement (CLA) | No | Apache-2.0 section 5 already puts every intentional contribution under Apache-2.0 with a patent grant. A CLA is only needed if the owner wants the right to relicense, for example to a closed version. D-025 says released versions stay Apache-2.0, so that right is not needed. A CLA also slows first-time Drips Wave contributors |
| Developer Certificate of Origin (DCO) sign-off | Yes, recommended | The DCO 1.1 is a one-line `Signed-off-by` trailer added with `git commit -s`. The contributor certifies that they wrote the change or may submit it, and that the record is public ([text](https://developercertificate.org/)). It costs nothing, needs no form, and gives a written trail if a contribution later turns out to be copied. It is the norm for Apache-2.0 projects that do not run a CLA |

How to apply it: add the rule to `CONTRIBUTING.md` in all four repos and enforce it with a DCO check in GitHub Actions. `.github/**` is locked, so a maintainer does that. Until the `LICENSE` file exists, no outside contribution should be merged. `README.md` and `CONTRIBUTING.md` already say so.

If the owner ever wants the option of a closed paid version, a CLA with a copyright assignment would be needed from every contributor from the first outside pull request onwards. It cannot be added later for past contributions. That is a business decision to make before the first Wave, not after.

## 8. Recommendation

**Apache-2.0 for all four repos, with a DCO sign-off and no CLA.** This confirms D-025.

Reasons, in order of weight:

1. Every direct dependency is compatible. No rework.
2. It matches `soroban-sdk`, `@stellar/stellar-sdk` and TypeScript, so contributors from the Stellar community already know the terms.
3. The patent grant protects organizations that deploy the contract and sellers that rely on it.
4. The SDK is meant to be reused by sellers and auditors. A permissive license keeps that easy.
5. The contract is public on the ledger anyway. A copyleft license would not make it more open.

**Main drawback:** a competitor can take the code, run a paid hosted version, and never share a line back. Apache-2.0 offers no protection against that. The PRD accepts this because the advantage is meant to come from customers and trust, not from code. If that belief changes, only future releases of the web and API repos can move to AGPL-3.0 (section 6), and only with every contributor's agreement if a CLA was not collected.

**Before the web app ships (U-19):** remove the GPL-3.0 LOBSTR package from the built bundle, and either leave out the Reown-based wallets or accept Reown's terms in writing. Until then the web repo must not claim to be Apache-2.0 "clean".

## 9. Not verified

- This is an engineering review, not legal advice. No lawyer has read it.
- The licenses of the other indirect packages were not checked. H-10 will script that for the whole tree.
- Licenses were read from the registry `license` field of each pinned version. The `LICENSE` files in each repository were not opened one by one, except Reown's.
- `@reown/appkit` 2.0.0, now the latest tag, was not read. The web repo uses 1.8.21.
- The FSF license list page returned HTTP 429 twice on 2027-01-01, so the Apache-2.0 and GPL-3.0 rule is cited from the Apache Software Foundation's page instead.
- Whether Reown's 500 monthly active user threshold counts all Proviso users or only those who connect through WalletConnect is not stated clearly in the agreement. A lawyer or Reown should answer.
- Whether a licensing obligation can attach to bytes that run on every Stellar validator has no settled answer. This page treats it as a reason to avoid AGPL for the contract, not as a legal conclusion.

## Sources

- Apache-2.0 text: https://www.apache.org/licenses/LICENSE-2.0
- MIT text: https://opensource.org/license/mit
- AGPL-3.0 text: https://www.gnu.org/licenses/agpl-3.0.html
- Apache and GPL compatibility: https://www.apache.org/licenses/GPL-compatibility.html
- Developer Certificate of Origin 1.1: https://developercertificate.org/
- Reown Community License Agreement as shipped in 1.8.21: https://unpkg.com/@reown/appkit@1.8.21/LICENSE.md
- Registry pages for every package are linked in the tables in section 4.
