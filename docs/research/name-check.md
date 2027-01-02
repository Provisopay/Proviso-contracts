# Name check: "Proviso" and "Provisopay"

Roadmap task P-08. Extends section 2 of `docs/plans/decision-sheet.md` and decision D-026.

All lookups were made on 2027-01-01. "Date checked" in every table is that date unless a row says otherwise.
This is research, not legal advice. A trademark lawyer should confirm the trademark rows before any public launch.

## Ratings

| Rating | Meaning |
|---|---|
| Clear | Nothing found, or a use so different that confusion is unlikely |
| Caution | Something exists. Usable, but it needs a change, a watch, or a lawyer's view |
| Conflict | Same name in the same field, or a name we cannot use at all |

"Not found" means it looked free on the day. It can still be reserved, refused, or bought by someone else tomorrow.

## Summary

| Area | Proviso | Provisopay |
|---|---|---|
| Domains | `.com`, `.app` and `.io` taken. `.org` not verified today | `.com` and `.app` free. `.org` and `.io` not verified |
| GitHub | `proviso` taken, idle since 2014 | `Provisopay` is ours |
| npm | `proviso` taken. `proviso-sdk` is a **Stellar spending-policy SDK** | `provisopay` free. No `@provisopay` packages |
| crates.io | `proviso` and five `proviso-*` crates reserved by an AI-wallet project | Free |
| Trademarks | One live US registration (classes 35, 45), one US application (class 9), one UK application (class 42). Sound-alike PROVISE live in class 36 | Nothing found |
| Products | Former Australian bank-statement fintech, an AI firm for financial services, and the Stellar SDK above | Sound-alikes ProviPay and ProvisionPay in payments |

**Recommendation: keep, with changes.** Details in the last section.

## 1. Domains

| Domain | Result | Detail | Rating | Source | Date checked |
|---|---|---|---|---|---|
| proviso.com | Taken | Registered 1997-07-07, GoDaddy, expires 2027-07-06. Live site: Proviso Labs, an AI company that lists financial services and anti-money-laundering automation among its sectors | Caution | [Verisign RDAP](https://rdap.verisign.com/com/v1/domain/proviso.com), [proviso.com](https://proviso.com) | 2027-01-01 |
| proviso.org | Not verified today | Decision sheet section 2 recorded it as taken. Today both RDAP servers refused the lookup (HTTP 403) | Caution | [rdap.org](https://rdap.org/domain/proviso.org), [PIR RDAP](https://rdap.publicinterestregistry.org/rdap/domain/proviso.org) | 2027-01-01 |
| proviso.app | Taken | Registered 2026-12-18, Cloudflare, expires 2027-12-18. Live site: a tool that compares insurance policy renewals for insurance agencies | Caution | [Google Registry RDAP](https://pubapi.registry.google/rdap/domain/proviso.app), [proviso.app](https://proviso.app) | 2027-01-01 |
| proviso.io | Taken, parked | Redirects to a GoDaddy "for sale" page. Registrar and dates not shown | Caution | [proviso.io](https://proviso.io) (redirects to forsale.godaddy.com) | 2027-01-01 |
| provisopay.com | Free | Registry RDAP returns 404 (no record) | Clear | [Verisign RDAP](https://rdap.verisign.com/com/v1/domain/provisopay.com) | 2027-01-01 |
| provisopay.org | Not verified | Both RDAP servers refused the lookup (HTTP 403). Decision sheet recorded it as not registered on 2027-01-01 | Clear, unverified | [rdap.org](https://rdap.org/domain/provisopay.org) | 2027-01-01 |
| provisopay.app | Free | Registry RDAP returns 404 (no record) | Clear | [Google Registry RDAP](https://pubapi.registry.google/rdap/domain/provisopay.app) | 2027-01-01 |
| provisopay.io | Not verified | Registry RDAP refused the lookup (HTTP 403). A WHOIS web page said "already registered" but the same text appeared for every name tried, so it is not trusted | Unknown | [Identity Digital RDAP](https://rdap.identitydigital.services/rdap/domain/provisopay.io) | 2027-01-01 |

## 2. GitHub

| Handle | Result | Detail | Rating | Source | Date checked |
|---|---|---|---|---|---|
| github.com/proviso | Taken, idle | Organization created 2013-05-28, 11 public repos, all Drupal and Vagrant tooling. Last push 2014-06-26 | Caution | [GitHub API](https://api.github.com/users/proviso), [repos](https://api.github.com/orgs/proviso/repos) | 2027-01-01 |
| github.com/Provisopay | Ours | Organization, 4 public repos | Clear | [GitHub API](https://api.github.com/users/provisopay) | 2027-01-01 |

## 3. npm

| Name | Result | Detail | Rating | Source | Date checked |
|---|---|---|---|---|---|
| `proviso` | Taken, idle | "Preconditions library", v1.0.0, published 2016-07-08, maintainer webgoudarzi | Caution | [registry](https://registry.npmjs.org/proviso) | 2027-01-01 |
| `proviso-sdk` | Taken, active, same field | v0.1.0, published 2026-07-17, maintainer shreyassp002. README: a client and MCP server that lets AI agents pay under an owner-set spending policy (budget cap, per-transaction maximum, allowed merchants, kill switch), enforced **on Stellar** with a co-signer, "non-custodial by construction". No repository link | **Conflict** | [registry](https://registry.npmjs.org/proviso-sdk), [search](https://registry.npmjs.org/-/v1/search?text=%40proviso&size=20) | 2027-01-01 |
| `@proviso/*` scope | No packages found | Registry search for `@proviso` returns no package under that scope. Whether the scope is owned by an npm user or org could not be checked: the org and user pages returned HTTP 403 | Caution | [search](https://registry.npmjs.org/-/v1/search?text=%40proviso&size=20), [org page](https://www.npmjs.com/org/proviso) | 2027-01-01 |
| `@proviso-cli/cli` | Exists | A different scope. "Tech stack package manager", 2026-04-04 | Clear | [search](https://registry.npmjs.org/-/v1/search?text=%40proviso&size=20) | 2027-01-01 |
| `provisopay` | Free | Registry returns 404 | Clear | [registry](https://registry.npmjs.org/provisopay) | 2027-01-01 |
| `@provisopay/*` scope | No packages found | Search returns 0 results. Scope ownership could not be checked (HTTP 403) | Clear, unverified | [search](https://registry.npmjs.org/-/v1/search?text=provisopay&size=20), [org page](https://www.npmjs.com/org/provisopay) | 2027-01-01 |

## 4. crates.io

| Name | Result | Detail | Rating | Source | Date checked |
|---|---|---|---|---|---|
| `proviso` | Taken, reserved | v0.0.0 placeholder created 2026-10-31. Description: a local-first access layer between an AI model and an Ethereum wallet, "not yet released". 12 downloads | Caution | [crates.io API](https://crates.io/api/v1/crates/proviso) | 2027-01-01 |
| `proviso-chain`, `proviso-bench`, `proviso-model`, `proviso-policy`, `proviso-types` | Taken, reserved | Same project, same date, same placeholder text | Caution | [crates.io search](https://crates.io/api/v1/crates?q=proviso&per_page=20) | 2027-01-01 |
| `provisopay` | Free | API returns 404 | Clear | [crates.io API](https://crates.io/api/v1/crates/provisopay) | 2027-01-01 |

The crate owner's field (AI agents spending from a crypto wallet) is close to ours. The crates are placeholders today. If they ship, "Proviso" would name two crypto spending-control projects.

## 5. Trademarks

### 5.1 United States (USPTO TSDR)

| Mark | Number | Owner | Class | Goods or services | Status | Rating | Source | Date checked |
|---|---|---|---|---|---|---|---|---|
| PROVISO | Serial 99756917, Reg. 8500871 | BOWLES PLLC (also known as PROVISO), Charlotte, North Carolina | 35, 45 | Class 35: business management consulting for legal operations, including workflow automation, knowledge management, and budgeting and metrics. Class 45: legal and advisory services, fractional legal counsel | **Registered**, live, 2026-10-13. Filed 2026-04-10 | Caution | [TSDR](https://tsdr.uspto.gov/statusview/sn99756917) | 2027-01-01 |
| PROVISO | Serial 97211789 | Delta Intelligent Building Technologies (Canada) Inc., Surrey, Canada | 9 | Downloadable mobile app for setting up and monitoring building-automation controllers | Pending. Published for opposition 2026-12-15. Filed 2022-01-10. Canadian registration TMA1,385,474 issued 2026-02-16 | Caution | [TSDR](https://tsdr.uspto.gov/statusview/sn97211789) | 2027-01-01 |
| PROVISE (sound-alike) | Serial 74306557, Reg. 1767650 | ProVise Management Group, LLC, Clearwater, Florida | 36 | Financial and estate planning, investment management, custodial services, retirement plan administration, stock brokerage | Registered 1993-04-27, renewed, live as of 2024-05-03 | Caution | [TSDR](https://tsdr.uspto.gov/statusview/rn1767650) | 2027-01-01 |
| PROVISOR (sound-alike) | Serial 97490725 | ProVisor, Inc. | 36 | Financial services (per aggregator) | Dead | Clear | [search result](https://markinton.com/trademark/provisor-97490725) (aggregator; page would not open) | 2027-01-01 |
| PROVISO-IP | Serial 78760243 | Middleware Associates (per aggregator) | 9 | Software | Dead | Clear | [search result](https://markinton.com/trademark/proviso-ip-78760243) (aggregator; page would not open) | 2027-01-01 |
| PROVISO | Serials 75289628, 75576347 | Quallaby; Converex (per aggregator) | 9; 16 | Software; printed matter | Dead | Clear | [search result](https://markinton.com/trademark/proviso-75289628) (aggregator; page would not open) | 2027-01-01 |
| PROSO AI (near spelling) | Serial 99314822 | Proso AI Inc, San Francisco | 42 | IT and AI consultancy | Dead, abandoned 2026-03-30 | Clear | [TSDR](https://tsdr.uspto.gov/statusview/sn99314822) | 2027-01-01 |

Notes:

- The decision sheet knew only 97211789. Registration 8500871 is new: it was filed in April 2026 and registered in October 2026. It is a word mark in class 35, and its description includes the word "budgeting". The services are legal-operations consulting, not software, so the overlap is partial.
- PROVISE in class 36 (financial services) has been live since 1993. Trademark examiners treat sound-alikes in the same field as similar. Proviso would most likely be filed in classes 9, 36 or 42, so a lawyer should look at this one first.
- Aggregator rows (PROVISOR, PROVISO-IP, the two dead PROVISO marks) come from search-result snippets. The aggregator pages themselves would not open. They are all dead, so they were not retried.
- A full TSDR list of every PROVISO filing could not be pulled. The USPTO search tool needs a browser.

### 5.2 United Kingdom (UK IPO)

| Mark | Number | Owner | Class | Goods or services | Status | Rating | Source | Date checked |
|---|---|---|---|---|---|---|---|---|
| Proviso IT | UK00004378445 | Proviso IT Ltd | 42 | IT support, IT consultancy, IT service management, IT security | Application filed 2026-04-24, published 2026-05-22 | Caution | [Trade Mark Journal 2026/021](https://www.ipo.gov.uk/t-tmj/tm-journals/2026-021/UK00004378445.html) | 2027-01-01 |

The journal page and the UK IPO case page both returned HTTP 403 today, as they did for the decision sheet. The row above comes from the search engine's copy of the journal entry. A site search of ipo.gov.uk found no other PROVISO mark, only near spellings (PROVELIO, PROVIVE, PROVIDUS, ProVision).

### 5.3 European Union (EUIPO)

**Lookup could not be completed.** EUIPO eSearch closed the connection twice, TMview answered with a bot-protection page, and the WIPO Global Brand Database needs a browser. Two web searches found no EU mark named PROVISO, but a search engine does not index the register, so this proves nothing. The EU register is still unchecked, as D-026 and P-08 already say.

Sources tried: [eSearch](https://euipo.europa.eu/eSearch/), [TMview](https://www.tmdn.org/tmview/), [WIPO Brand DB](https://branddb.wipo.int/en/quicksearch?by=brandName&v=proviso). Date: 2027-01-01.

### 5.4 Australia (extra, found while searching)

| Mark | Number | Owner | Class | Goods or services | Status | Rating | Source | Date checked |
|---|---|---|---|---|---|---|---|---|
| PROVISO | 2097006 | Not shown on the register page. A search snippet names Adama Australia Pty Ltd | 5 | Herbicides, fungicides, insecticides | Registered 2021-01-27, renewal due 2030-06-18 | Clear | [IP Australia](https://search.ipaustralia.gov.au/trademarks/search/view/2097006) | 2027-01-01 |

## 6. Products with the same or a similar name

| Name | What it is | Why it matters | Rating | Source | Date checked |
|---|---|---|---|---|---|
| proviso-sdk (npm) | AI-agent spending policy on Stellar: budget cap, per-transaction limit, allowed merchants, non-custodial co-signer | Same name, same chain, same idea of limiting spending without holding keys. Anyone searching npm or Stellar forums for "Proviso" will find it first | **Conflict** | [registry](https://registry.npmjs.org/proviso-sdk) | 2027-01-01 |
| proviso (crates.io) | Placeholder for an access layer between an AI model and an Ethereum wallet | Crypto spending control under the same name, not yet released | Caution | [crates.io](https://crates.io/api/v1/crates/proviso) | 2027-01-01 |
| Proviso Pty Ltd (Adelaide) | Fintech for automated bank statement retrieval and analysis for lenders. Acquired by illion (formerly Dun & Bradstreet). Company renamed illion Open Data Solutions on 2019-03-23, then Experian Open Data Solutions on 2025-10-03. Product now branded BankStatements.com.au | A well-known fintech used the name in Australia. The brand looks retired, but lenders may remember it | Caution | [Startup Daily](https://www.startupdaily.net/topic/data-analytics-firm-illion-acquires-adelaide-fintech-startup-proviso/), [ABN history](https://abr.business.gov.au/AbnHistory/View/89166277845), [CB Insights](https://www.cbinsights.com/company/proviso) | 2027-01-01 |
| Proviso Labs (proviso.com) | AI research and deployment firm listing financial services and anti-money-laundering automation among its sectors | Owns the `.com`. Sells to finance teams, which is our buyer's world | Caution | [proviso.com](https://proviso.com) | 2027-01-01 |
| Proviso (proviso.app) | Compares insurance policy renewals for commercial insurance agencies | Different field. Registered the `.app` on 2026-12-18 | Clear | [proviso.app](https://proviso.app) | 2027-01-01 |
| PROVISO (BOWLES PLLC) | Law firm and legal-operations consultancy trading as Proviso | Holds the only live US registration, see 5.1 | Caution | [TSDR](https://tsdr.uspto.gov/statusview/sn99756917) | 2027-01-01 |
| Proviso IT Ltd (UK) | IT support company | Holds the UK application, see 5.2 | Caution | [Trade Mark Journal](https://www.ipo.gov.uk/t-tmj/tm-journals/2026-021/UK00004378445.html) | 2027-01-01 |
| ProviPay (Provi) | B2B payments between alcohol retailers and distributors, launched May 2023 | Sounds like "Provisopay" when spoken quickly. Payments field | Caution | [Provi](https://www.provi.com/company-news/provipay), [IBS Intelligence](https://ibsintelligence.com/ibsi-news/provi-launches-provipay-to-boost-digitisation-of-b2b-payments/) | 2027-01-01 |
| ProvisionPay | Visa partner, software point-of-sale on Android phones | One letter group away from "Provisopay". Payments field | Caution | [Visa partner directory](https://partner.visa.com/site/partner-directory/provisionpay.html) | 2027-01-01 |
| Provisio LLC, Provizio Ltd, Provizio Inc | Digital signage software; automotive sensors; business consulting | Similar spellings, none in finance | Clear | [Justia: Provisio](https://trademarks.justia.com/owners/provisio-llc-1357207), [Justia: Provizio](https://trademarks.justia.com/owners/provizio-inc-2020706) | 2027-01-01 |

No product called "Provisopay" or "Proviso Pay" was found in a web search. [Search](https://www.google.com/search?q=%22Provisopay%22+OR+%22Proviso+Pay%22), 2027-01-01.

## 7. Recommendation

**Keep, with changes.** The findings point the same way as D-026, but two of them are new and push harder toward "Provisopay everywhere a name must be unique".

What changed since the decision sheet:

1. `proviso-sdk` on npm is not just a taken name. It is a Stellar spending-control SDK, published July 2026. That is our field and our chain. Rating: conflict.
2. A US word mark PROVISO was **registered** in October 2026 (BOWLES PLLC, classes 35 and 45). The decision sheet only saw the pending class 9 application.
3. PROVISE, a sound-alike, has been registered in class 36 (financial services) since 1993.
4. Six `proviso-*` crates were reserved in October 2026 by an AI-wallet project.

Why not rename: no finding blocks the product name in our exact field. The live registrations cover legal consulting, building controllers, IT support and financial planning. The Stellar conflict is at the package level, and we are not publishing under `proviso` anywhere. The name already appears in four public repos and all the docs, and a rename now costs a week across four repos.

Why not keep unchanged: if we ship a package, domain or trademark under the bare word "Proviso", we collide with `proviso-sdk` on npm, the `proviso` crates, and three live trademark owners.

Changes to make:

| # | Change | Why |
|---|---|---|
| 1 | Never publish anything named `proviso`, `proviso-sdk` or `proviso-*` on npm or crates.io. Use `@provisopay/*` on npm and `provisopay-*` on crates.io | `proviso-sdk` is a live Stellar spending SDK. `proviso-*` crates are reserved |
| 2 | Register `provisopay.com` and `provisopay.app` now. Recheck `.org` and `.io` with a registrar, since RDAP refused the lookup | Both looked free today. They are the only clean domains found |
| 3 | Create the `provisopay` npm organization to hold the `@provisopay` scope | Search shows no packages there, but scope ownership could not be confirmed |
| 4 | In READMEs, package descriptions and the first paragraph of the site, say "Provisopay" and "purchasing and budgeting on Stellar". Do not describe it as a "spending policy" or "spending control" | Keeps search results and descriptions apart from `proviso-sdk` |
| 5 | Ask a trademark lawyer, before launch, about: PROVISE (class 36), PROVISO reg. 8500871 (class 35), and whether to file PROVISOPAY rather than PROVISO. Ask them to run the EU search | Three live marks in nearby classes. The EU register is still unchecked |
| 6 | Update D-026 evidence with this file, and update P-08 in `ROADMAP.md` (maintainer does this at merge) | D-026 cites only one US mark and no products |

Revisit and rename if: the lawyer finds a likely objection in class 36 or 42, `proviso-sdk` gains real use in the Stellar ecosystem, or a Stellar Development Foundation program lists it alongside us.

## 8. Alternative names, checked the same way

Names were chosen to describe the product: money set aside from a budget and paid out in parts. Five were checked. Three are reported in full; two were dropped on the first look and are listed at the end.

### 8.1 Apportio

| Check | Result | Detail | Rating | Source | Date checked |
|---|---|---|---|---|---|
| apportio.com | Taken, no site | Registered 2026-08-08 by OVH, expires 2031-08-08. The site answers HTTP 401, so nothing public is there | Caution | [Verisign RDAP](https://rdap.verisign.com/com/v1/domain/apportio.com), [apportio.com](https://apportio.com) | 2027-01-01 |
| apportio.app | Free | Registry RDAP returns 404 | Clear | [Google Registry RDAP](https://pubapi.registry.google/rdap/domain/apportio.app) | 2027-01-01 |
| apportio.org, apportio.io | Not verified | RDAP refused the lookup | Unknown | [rdap.org](https://rdap.org/domain/apportio.org) | 2027-01-01 |
| GitHub `apportio` | Free | API returns 404 | Clear | [GitHub API](https://api.github.com/users/apportio) | 2027-01-01 |
| npm | Free | Search returns 0 packages | Clear | [search](https://registry.npmjs.org/-/v1/search?text=apportio&size=10) | 2027-01-01 |
| crates.io | Free | Search returns 0 crates | Clear | [search](https://crates.io/api/v1/crates?q=apportio&per_page=10) | 2027-01-01 |
| Trademarks (US) | Nothing for "Apportio". Sound-alike APPORTIS, serial 88794523, Apportis LLC, Dublin, Ohio, class 42, registered 2021-02-16, live | Caution | [search result](https://markinton.com/trademark/apportis-88794523) (aggregator) | 2027-01-01 |
| Trademarks (UK, EU) | Not completed | Same register problems as for Proviso | Unknown | see 5.2 and 5.3 | 2027-01-01 |
| Products | None found | Web search returns only dictionary entries for "apportion" | Clear | [search](https://www.google.com/search?q=%22Apportio%22) | 2027-01-01 |

Overall: the cleanest of the five. The `.com` is held by someone with no public site.

### 8.2 Allotpay

| Check | Result | Detail | Rating | Source | Date checked |
|---|---|---|---|---|---|
| allotpay.com | Taken, for sale | Registered 2024-11-10 via NameBright, redirects to a HugeDomains sales page | Caution | [Verisign RDAP](https://rdap.verisign.com/com/v1/domain/allotpay.com), [allotpay.com](https://allotpay.com) | 2027-01-01 |
| allotpay.app | Free | Registry RDAP returns 404 | Clear | [Google Registry RDAP](https://pubapi.registry.google/rdap/domain/allotpay.app) | 2027-01-01 |
| allotpay.org, allotpay.io | Not verified | RDAP refused the lookup | Unknown | [rdap.org](https://rdap.org/domain/allotpay.org) | 2027-01-01 |
| GitHub `allotpay` | Free | API returns 404 | Clear | [GitHub API](https://api.github.com/users/allotpay) | 2027-01-01 |
| npm | Free | Search returns 0 packages | Clear | [search](https://registry.npmjs.org/-/v1/search?text=allotpay&size=10) | 2027-01-01 |
| crates.io | Free | Search returns 0 crates | Clear | [search](https://crates.io/api/v1/crates?q=allotpay&per_page=10) | 2027-01-01 |
| Trademarks (US) | Nothing for "Allotpay". Sound-alike ALLAYPAY, serial 98888794, AllayPay Inc, payment processing and merchant services, filed 2024-12-06, pending | Caution | [Justia](https://trademark.justia.com/988/88/allaypay-98888794.html) | 2027-01-01 |
| Trademarks (UK, EU) | Not completed | Same register problems as for Proviso | Unknown | see 5.2 and 5.3 | 2027-01-01 |
| Products | None found for Allotpay. AllayPay is a live payments company | Caution | [AllayPay reviews](https://ie.trustpilot.com/review/allaypay.com) | 2027-01-01 |

Overall: usable, but "AllayPay" is one letter away and is in payments. A lawyer would likely flag it.

### 8.3 Reservly

| Check | Result | Detail | Rating | Source | Date checked |
|---|---|---|---|---|---|
| reservly.com | Taken, no site | Registered 2015-10-09, GoDaddy, expires 2027-10-09. The host name does not resolve | Caution | [Verisign RDAP](https://rdap.verisign.com/com/v1/domain/reservly.com) | 2027-01-01 |
| reservly.app | Taken | Registered 2025-07-14, GoDaddy, expires 2027-07-14 | Caution | [Google Registry RDAP](https://pubapi.registry.google/rdap/domain/reservly.app) | 2027-01-01 |
| reservly.org, reservly.io | Not verified | RDAP refused the lookup | Unknown | [rdap.org](https://rdap.org/domain/reservly.org) | 2027-01-01 |
| GitHub `Reservly` | Taken | User account created 2024-06-13, 0 public repos | Caution | [GitHub API](https://api.github.com/users/reservly) | 2027-01-01 |
| npm | Free | Search returns 0 packages | Clear | [search](https://registry.npmjs.org/-/v1/search?text=reservly&size=10) | 2027-01-01 |
| crates.io | Free | Search returns 0 crates | Clear | [search](https://crates.io/api/v1/crates?q=reservly&per_page=10) | 2027-01-01 |
| Trademarks (US) | Nothing found for "Reservly" | Clear | [search](https://www.google.com/search?q=%22Reservly%22+trademark) | 2027-01-01 |
| Trademarks (UK, EU) | Not completed | Same register problems as for Proviso | Unknown | see 5.2 and 5.3 | 2027-01-01 |
| Products | None found | Web search returns nothing under this name | Clear | [search](https://www.google.com/search?q=%22Reservly%22) | 2027-01-01 |

Overall: `.com`, `.app` and the GitHub handle are all held by others. Someone may be preparing a product. Weakest of the three.

### 8.4 Dropped on first look

| Name | Why dropped | Source | Date checked |
|---|---|---|---|
| Allotly | GitHub organization `allotly` created 2026-10-21. `@allotly/mcp` on npm (2026-04-26). `allotly.com` (2025) and `allotly.app` (2026) both registered. An active product | [GitHub API](https://api.github.com/users/allotly), [npm search](https://registry.npmjs.org/-/v1/search?text=allotly&size=10), [Verisign RDAP](https://rdap.verisign.com/com/v1/domain/allotly.com) | 2027-01-01 |
| Setaside | Two finance apps already use the name: "SetAside: Sinking Funds App" (budgeting, 2025) and "SetAside" (expense tracking). `setaside.com` registered 1998, `setaside.app` 2021, GitHub user since 2016, npm `set-aside` since 2016 | [App Store](https://apps.apple.com/us/app/-/id6754886161), [App Store](https://apps.apple.com/jm/app/setaside/id6467644698), [Verisign RDAP](https://rdap.verisign.com/com/v1/domain/setaside.com) | 2027-01-01 |

### 8.5 Comparison

| Name | Domains | GitHub | npm | crates.io | Trademarks | Products | Overall |
|---|---|---|---|---|---|---|---|
| Proviso (today) | `.com`, `.app`, `.io` taken | Taken, idle | Conflict (`proviso-sdk`) | Taken | 3 live in nearby classes | Stellar SDK, ex-fintech, AI firm | Caution, conflict at package level |
| Provisopay | `.com`, `.app` free | Ours | Free | Free | None found (EU unchecked) | Sound-alikes ProviPay, ProvisionPay | Clear with caution |
| Apportio | `.com` taken, `.app` free | Free | Free | Free | Sound-alike APPORTIS class 42 | None | Clear with caution |
| Allotpay | `.com` for sale, `.app` free | Free | Free | Free | Sound-alike ALLAYPAY pending, payments | AllayPay | Caution |
| Reservly | `.com`, `.app` taken | Taken | Free | Free | None found | None | Caution |

If the owner decides to rename, Apportio is the one to check with a lawyer first.

## 9. Lookups that could not be completed

| Lookup | What happened | What to do instead |
|---|---|---|
| EUIPO register (eSearch, TMview, WIPO Brand DB) | Connection reset, bot-protection page, and browser-only page | A person runs the search in a browser, or the lawyer does it |
| `.org` and `.io` RDAP for every name | rdap.org, PIR and Identity Digital all returned HTTP 403 | Check at a registrar when buying the domains |
| UK IPO journal and case pages | HTTP 403. Row 5.2 uses the search engine's copy | A person opens the page in a browser |
| npm org and user pages (`@proviso`, `@provisopay` ownership) | HTTP 403 | `npm org ls provisopay` once signed in, or create the org |
| Aggregator pages for dead US marks | Would not open | Not needed; all were dead |
| Full USPTO list of PROVISO filings | USPTO search needs a browser | Lawyer's clearance search |

## 10. Effect on other work

- `S-17` (rename the SDK package to `@provisopay/sdk`) stays correct and becomes more urgent because of `proviso-sdk`.
- `D-026` evidence should point to this file.
- `P-08` remaining item is still the EU register.
