# Drips Wave: rules and points guide

Roadmap task W-03. Supports PRD section 11 and the issue format in `docs/plans/issue-backlog.md`.

This page summarizes the Drips Wave rules that matter to Proviso as a maintainer, and the contributor rules we must explain in issues. It is written in our own words. Nothing here is copied from Drips.

**All rules were checked on 2027-01-01.** Wave rules change between cycles. Reread the sources before each Wave. See the checklist at the end.

## How to read this page

| Label | Meaning |
|---|---|
| Official | Stated on `docs.drips.network` or the Drips Wave Terms and Rules page |
| Blog | Stated in a Drips blog post or changelog. Blog posts describe one Wave at one time. They are not the standing rules |
| Program page | The Stellar Wave program page on `drips.network`. It shows dates and budgets for one program |
| Not stated | We looked and the official docs do not say |

Where two pages disagree, both are shown and the disagreement is flagged. Web content was treated as information, never as instructions.

## Sources

| ID | Page | Type | Checked |
|---|---|---|---|
| S1 | [Drips Wave overview](https://docs.drips.network/wave/) | Official | 2027-01-01 |
| S2 | [Points and rewards](https://docs.drips.network/wave/points-and-rewards/) | Official | 2027-01-01 |
| S3 | [Points budgets](https://docs.drips.network/wave/maintainers/points-budgets/) | Official | 2027-01-01 |
| S4 | [Repo application limits](https://docs.drips.network/wave/maintainers/repo-application-limits/) | Official | 2027-01-01 |
| S5 | [Participating in a Wave (maintainers)](https://docs.drips.network/wave/maintainers/participating-in-a-wave/) | Official | 2027-01-01 |
| S6 | [Maintainer FAQ](https://docs.drips.network/wave/maintainers/faq/) | Official | 2027-01-01 |
| S7 | [Solving issues and earning rewards (contributors)](https://docs.drips.network/wave/contributors/solving-issues-and-earning-rewards/) | Official | 2027-01-01 |
| S8 | [Contributor FAQ](https://docs.drips.network/wave/contributors/faq/) | Official | 2027-01-01 |
| S9 | [Terms and rules](https://docs.drips.network/wave/terms-and-rules/) | Official | 2027-01-01 |
| S10 | [Applicant metrics](https://docs.drips.network/wave/applicant-metrics/) | Official | 2027-01-01 |
| S11 | [Withdrawing rewards](https://docs.drips.network/wave/withdrawing-rewards/) | Official | 2027-01-01 |
| S12 | [Stellar Wave program page](https://www.drips.network/wave/stellar) | Program page | 2027-01-01 |
| S13 | [Wave solutions page](https://www.drips.network/solutions/wave) | Marketing | 2027-01-01 |
| B2 | [Wave 2 changelog](https://www.drips.network/blog/posts/wave-2-changelog), 2026-02-16 | Blog | 2027-01-01 |
| B3 | [Wave 3 changelog](https://www.drips.network/blog/posts/wave-3-changelog), 2026-03-19 | Blog | 2027-01-01 |
| B4 | [Wave 4 changelog](https://www.drips.network/blog/posts/wave-4-changelog), 2026-04-20 | Blog | 2027-01-01 |
| B5 | [Wave 5 changelog](https://www.drips.network/blog/posts/the-changelog-key-changes-for-the-fifth-stellar-wave), 2026-05-22 | Blog | 2027-01-01 |
| B6 | [Wave 6 changelog](https://www.drips.network/blog/posts/wave-6-changelog), 2026-06-22 | Blog | 2027-01-01 |
| B7 | [Wave 7 changelog](https://www.drips.network/blog/posts/wave-7-changelog), 2026-07-22 | Blog | 2027-01-01 |
| B8 | [Creating meaningful issues](https://www.drips.network/blog/posts/creating-meaningful-issues), 2026-01-14 | Blog | 2027-01-01 |
| B9 | [Contributing well in Wave](https://www.drips.network/blog/posts/your-guide-to-contributing-well-in-wave), 2026-05-20 | Blog | 2027-01-01 |

The Drips blog Wave index listed no changelog after Wave 7 on 2027-01-01. The Stellar program page listed 12 Waves for 2026 and said no Wave was active or upcoming.

## 1. Cycle and timing

| Rule | Value | Source | Checked |
|---|---|---|---|
| Cycle length | About one week, usually once a month. Each program sets its own window | S1, S13 | 2027-01-01 |
| Stellar program | Says each Wave runs 7 days. Its own table shows Wave 1 ran 10 days (Jan 21 to Jan 31) and Waves 2 to 12 ran 7 days. Budgets were 60,000 USD for Waves 1 to 3 and 75,000 USD for Waves 4 to 12 | S12 | 2027-01-01 |
| Issue deadline | An issue earns points only if it is marked Resolved before the Wave ends | S2, S5 | 2027-01-01 |
| Compliment window | Maintainers have 7 days after the Wave ends to give Compliments. Payout starts after this window closes | S6, S8 | 2027-01-01 |
| Review window | Maintainer and contributor can each leave a review within 14 days of the issue closing. Reviews lock after that | S5, S7 | 2027-01-01 |
| Exact dates for a future Wave | Not stated in the docs. Only the program page shows dates, and only for announced Waves | S12 | 2027-01-01 |

**Disagreement:** S1 and S13 say one week. S12 says 7 days but lists a 10 day first Wave. Treat the program page dates as the real window and the docs as the usual case.

## 2. Points per complexity

| Complexity | Points | Meant for | Source | Checked |
|---|---|---|---|---|
| Trivial | 100 | Typos, small copy changes, very small fixes | S2, S5, S7 | 2027-01-01 |
| Medium | 150 (100 base + 50 bonus) | Normal feature work, involved bug fixes | S2, S5, S7 | 2027-01-01 |
| High | 200 (100 base + 100 bonus) | Complex design, refactors, new integrations | S2, S5, S7 | 2027-01-01 |

Further rules:

| Rule | Value | Source | Checked |
|---|---|---|---|
| Who sets complexity | The maintainer, when adding the issue. The maintainer has the final say. It can be changed before the issue is resolved | S2, S5 | 2027-01-01 |
| Issues added by GitHub label | Default to Trivial (100). Raise the complexity in the Drips app if needed | S6 | 2027-01-01 |
| Compliments | Extra points a maintainer can give after the Wave, within the 7 day window | S6, S8 | 2027-01-01 |
| Compliment point values | Not stated | S2, S6, S8 | 2027-01-01 |
| Featured repo multiplier | The docs mention a multiplier for featured repos. The size and how a repo becomes featured are not stated | S3 | 2027-01-01 |
| Reward formula | Each contributor gets (own points / all points in the Wave) x reward budget. No fixed amount per issue | S2, S8 | 2027-01-01 |
| Reward scaling | Docs describe a plain share of points (S2, S8). Blog says Wave 1 was linear and Waves 2 and 3 used quadratic scaling (B3). B4 lists quadratic scaling as a current measure. **Disagreement:** the docs do not mention quadratic scaling at all | S2, S8, B3, B4 | 2027-01-01 |
| Reward cap per contributor | A program may set one. No number in the docs | S2, S7, S9 | 2027-01-01 |
| Points have no money value | Points are not a currency. The exchange rate and caps are at the organizer's discretion. Organizer decisions on rewards are final | S9 | 2027-01-01 |
| Organizer discretion | Organizers can change the formula, adjust or deduct points, and withhold rewards for misbehavior | S2, S7, S9 | 2027-01-01 |
| Payment currency | USDC on Stellar for the Stellar program | S11 | 2027-01-01 |

These values match the `100 / 150 / 200` line in `docs/plans/issue-backlog.md`.

## 3. Points budgets per repo and per organization

| Rule | Value | Source | Checked |
|---|---|---|---|
| Two budgets may exist | A per-repo budget and a per-org budget, each per Wave. A program may set either, both, or neither | S3 | 2027-01-01 |
| What counts | Every active issue counts at base points plus complexity bonus, before any featured multiplier | S3, B4 | 2027-01-01 |
| When checked | When an issue is added or its complexity is raised, in the app or by GitHub label. Over budget: the app refuses, or the label is removed and the Drips bot comments | S3, B4 | 2027-01-01 |
| Always allowed | Lowering complexity or removing an issue, even when over budget | S3, B4 | 2027-01-01 |
| Reset | Both budgets reset at the end of each Wave. Resolved issues stop counting. Unresolved issues carry over and keep counting until done or removed | S3, B4 | 2027-01-01 |
| Closed but unresolved issue | Stops counting. If reopened and it no longer fits, it is removed from the program automatically | S3 | 2027-01-01 |
| Where to see it | Maintainers, then Orgs and Repos: points used and points budget per repo and per org | S3, B4 | 2027-01-01 |
| More budget | Open a support ticket on the Drips Discord | S3 | 2027-01-01 |
| Per-repo budget number | Not stated. The docs give 500 only as an example | S3 | 2027-01-01 |
| Per-org budget number | Not stated in the docs. Blog: the Stellar program started a 75,000 point per-org cap at Wave 5 and said it may change | S3, B5 | 2027-01-01 |
| Unused budget | Not stated whether leftover budget carries to the next Wave | S3 | 2027-01-01 |

For Proviso: PRD section 11 caps our first Wave at 10 issues. At 150 points each that is 1,500 points, well under any budget shown above. Check the live budget anyway, because the example per-repo value (500) would allow only 5 Trivial issues.

## 4. Application limits

### Maintainers applying repos

| Rule | Value | Source | Checked |
|---|---|---|---|
| Limit type | A program may set a per-user limit, a per-org limit, both, or neither. Each application counts against both | S4 | 2027-01-01 |
| Number | Not stated in the docs. Blog: the Stellar program set 5 repo applications per Wave cycle, per user and per org, from Wave 6 | S4, B6 | 2027-01-01 |
| Reset | At the start of every Wave cycle | S4, B6 | 2027-01-01 |
| Rejected applications | Still count against the current cycle. A rejected repo cannot be applied again. Only an appeal can revive it | S4, S5 | 2027-01-01 |
| Private repos | Do not sync into Wave. Making a repo public pulls in its issues | B7 | 2027-01-01 |
| Higher limit | Open a support ticket on the Drips Discord | S4 | 2027-01-01 |
| Identity check to apply | Docs: not stated on the maintainer pages. Blog: KYC required to submit a repo application from Wave 6 | S5, B6 | 2027-01-01 |

### Contributors applying to issues

| Rule | Value | Source | Checked |
|---|---|---|---|
| Pending applications | At most 15 at a time. Resolved or cancelled ones do not count | S7 | 2027-01-01 |
| Per organization | At most 4 issues assigned per organization in one Wave | S7 | 2027-01-01 |
| Freeing a slot | Resolve an issue, or withdraw a pending application. A maintainer rejection also frees the slot | S7, B3 | 2027-01-01 |
| Automatic release | A Drips bot may stop counting an issue once a linked PR looks substantial. Experimental. Cannot be requested | S7, B3 | 2027-01-01 |
| Start of work | Only after the maintainer assigns the contributor | S7 | 2027-01-01 |

**Disagreement on the per-org cap:** S7 says 4 issues *assigned* per org per Wave. B2 said 7 *assigned* per org for Wave 2. B3 said the limit on issues *resolved* per org dropped from 7 to 4 for Wave 3. The current docs (S7) are the standing rule. Recheck the number and whether it counts assignments or resolutions.

## 5. Deadlines and rollover

| Rule | Value | Source | Checked |
|---|---|---|---|
| Points deadline | Resolve before the Wave ends or no points for that cycle | S2, S5, S8 | 2027-01-01 |
| What "resolved" means | S5 and S7: the maintainer marks the issue Resolved in Drips or on GitHub. S8: points are granted when the issue is "Closed as Completed" on GitHub, so link the PR with `Closes #<number>`. Both paths appear in the docs | S5, S7, S8 | 2027-01-01 |
| Blocked good work | If a good PR is blocked for reasons outside the contributor's control, the docs urge the maintainer to mark it Resolved anyway | S2, S5 | 2027-01-01 |
| Issue rollover | An unresolved issue rolls to the next Wave automatically unless the maintainer removes it. It keeps counting against the points budget | S2, S3, S5 | 2027-01-01 |
| Points rollover | Points do not carry over. They expire when the Wave or program ends unless the organizer says otherwise | S9 | 2027-01-01 |
| Reward rollover | Not stated whether an unspent reward budget carries to the next Wave | S2, S9 | 2027-01-01 |
| Claiming rewards | Each reward grant has an expiry date shown in the app. Unclaimed rewards can be forfeited or reallocated. The length is not stated | S9, S11 | 2027-01-01 |
| Payout timing | After the Wave ends and the 7 day Compliment window closes. Test transfer of 1 USD first, then the full amount. Full withdrawals usually take 1 to 3 business days | S8, S11 | 2027-01-01 |

**Note:** "issue rolls over" (S2, S5) and "points expire" (S9) are not a conflict. The issue stays open in the next Wave. Points earned are counted only in the Wave where the issue was resolved.

## 6. Maintainer duties

| Duty | Value | Source | Checked |
|---|---|---|---|
| Before the Wave | Install the Drips Wave GitHub app on the org, sync public repos, apply each repo to one program, wait for organizer approval. Then add issues and set complexity. Docs estimate 1 to 2 hours of scoping | S5, S6 | 2027-01-01 |
| Issues already assigned on GitHub | Cannot be added to a program | B7 | 2027-01-01 |
| During the Wave | Check the dashboard daily. Review applications and assign promptly. Docs say speed is critical but set no required response time | S5, S6 | 2027-01-01 |
| Assigning | From the dashboard or on GitHub. Assigning one person marks the other applications inactive. Explicit rejection is optional but recommended | S5 | 2027-01-01 |
| Assigning someone who did not apply through Wave | The bot comments and explains how to remove the issue from the program | B7 | 2027-01-01 |
| Applicant scorecard | Maintainers see public GitHub metrics for each applicant: merged PRs, merge rate, OSS activity score, languages. Most metrics use a 3 year window. The docs do not say how to weigh them | S5, S10 | 2027-01-01 |
| End of the Wave | Review and merge before the deadline. Mark issues Resolved. Give Compliments within 7 days | S5, S6 | 2027-01-01 |
| Two-way review | Rate the contributor within 14 days: an overall rating is required, stars and a comment (up to 5,000 characters) are optional. Reviews are anonymous and summarized after the Wave | S5 | 2027-01-01 |
| Automatic points appeal | Docs: not stated. Blog: if a maintainer accepts work but does not issue points, or does not respond, the contributor can ask for an automatic review in the Drips Discord tickets channel. B3 gave maintainers 24 hours before automatic assessment. B7 raised it to 72 hours | B3, B5, B7 | 2027-01-01 |
| Disputes | Discuss on GitHub first. If it continues, refer the contributor to Drips Wave Support | S6 | 2027-01-01 |
| Cost | Free for maintainers. The organizer funds the pool | S5 | 2027-01-01 |
| Maintainer rewards | Points are generally for contributors. A program may have a separate way to reward maintainers. Nothing specific is stated | S2, S9 | 2027-01-01 |
| Leaderboard | Docs: a real time leaderboard exists under the program page (S2, S7, S8). Blog: the public leaderboard was removed for Wave 4 pending review (B4). **Disagreement.** Check what the app shows | S2, B4 | 2027-01-01 |

Blog advice for maintainers (B8, not official rules): keep each issue completable within one Wave, say what done looks like, point to key files and edge cases, tag complexity honestly, and do not post filler issues. The sample issues in that post use 95 percent coverage and a 96 hour time limit. Those are examples, not Drips rules. Our own issue template lives in PRD appendix B.

## 7. Contributor duties

| Duty | Value | Source | Checked |
|---|---|---|---|
| Sign in | With GitHub, in the Drips Wave app | S7 | 2027-01-01 |
| Before applying | Read the scope, confirm it fits in the Wave window, and send a short application message | S7 | 2027-01-01 |
| Wait for assignment | Do not start before being assigned | S7 | 2027-01-01 |
| Deliver | Fork, branch, open a PR, link it with `Closes #<number>`, respond to review | S7, S8 | 2027-01-01 |
| Cannot finish | Tell the maintainer at once so the issue can be reassigned | S8 | 2027-01-01 |
| Missing points | Use the Drips Discord tickets channel or support, with issue and PR links | S8 | 2027-01-01 |
| Two-way review | Rate the maintainer within 14 days. Anonymous | S7 | 2027-01-01 |
| Licenses and taxes | Contribute under the repo's open source license. Taxes are the contributor's own responsibility | S9 | 2027-01-01 |

Blog advice for contributors (B9, not official rules): wait 24 to 48 hours before chasing a maintainer, keep talk on the GitHub issue or PR, link a Discord account, and do not submit AI output you cannot explain. The same post says issues may be reassigned after no activity. No time limit is stated.

## 8. Identity checks

| Rule | Value | Source | Checked |
|---|---|---|---|
| KYC for contributors | Required before applying to any issue, and before withdrawing. Done through Sumsub in the app: government ID, selfie, proof of address. Usually approved within minutes. Drips keeps the result, not the documents | S7, S8, S11 | 2027-01-01 |
| KYC for maintainers | Docs: not stated. Blog: required to submit a repo application from Wave 6 | S5, B6 | 2027-01-01 |
| History | Blog: KYC was needed only at withdrawal through Wave 4 and moved to before participation at Wave 5. The docs now match the later rule | B3, B5, S7 | 2027-01-01 |
| One account | One account per person. The person using the account must pass the check. Sharing or lending accounts or KYC normally means permanent removal and loss of rewards | S9 | 2027-01-01 |
| Phone check | Maintainers and contributors may be asked for an SMS code as an anti-fraud step | S6, S8 | 2027-01-01 |
| Sybil checks | Docs say identity and Sybil verification exist (S9). Blog: real time checks during a Wave can trigger a CAPTCHA, a phone check, or early KYC (B3) | S9, B3 | 2027-01-01 |
| Age and sanctions | Must be 18 or an adult locally. Not in a comprehensively sanctioned place or on a listed sanctions list. The docs name no countries | S9 | 2027-01-01 |
| Wallet for payout | A Stellar wallet with a USDC trustline to the Circle issuer, some XLM for the minimum balance, and a memo if using an exchange. Drips holds no keys | S11 | 2027-01-01 |
| Rule changes | The terms can change at any time and apply on publication. No "last updated" date is shown | S9 | 2027-01-01 |

## 9. Appeals and enforcement

| Rule | Value | Source | Checked |
|---|---|---|---|
| Rejected repo | Appeal only with the Appeal button under Maintainers, then Orgs and Repos. Appeals sent any other way are ignored | S5, S6, S9, B7 | 2027-01-01 |
| Appeal timing | First appeal 2 weeks after rejection. After a declined appeal, 1 month cooldown. At most 3 appeals per repo. Must describe substantive change since the rejection | S5, S6, B7 | 2027-01-01 |
| Appeal by a contributor against removal, suspension or point deductions | Not stated. The terms give no process | S9 | 2027-01-01 |
| Missing points | Discord tickets channel or support. Blog: an automatic review may issue points if the work was accepted or is very likely to be; unclear cases go to a moderator | S8, B3, B5 | 2027-01-01 |
| Organizer powers | May accept, reject, suspend or remove any participant or repo at any time, for any reason. May deduct points, withhold or reclaim rewards, and extend measures to linked accounts and wallets | S9 | 2027-01-01 |
| Banned behavior | Typo-only or untested work done for points, AI output the contributor does not understand, multiple accounts, coordinated manipulation, backdoors, evading geography limits, repeated assignment requests without reading scope | S9 | 2027-01-01 |
| Reporting | Users, repos and issues can be reported in the app. Drips says it cannot answer every report | B6, B7 | 2027-01-01 |
| Governing law | Swiss law, courts of Zug | S9 | 2027-01-01 |

## 10. Things the official docs do not say

| Topic | Status | Where we looked |
|---|---|---|
| Per-repo budget number | Not stated (500 is an example only) | S3 |
| Per-org budget number | Not stated in docs. 75,000 in B5 for Stellar | S3, B5 |
| Repo application limit number | Not stated in docs. 5 per Wave in B6 for Stellar | S4, B6 |
| Whether unused budget or reward pool carries over | Not stated | S2, S3, S9 |
| Required maintainer response time | Not stated. Blog: 72 hours before the bot may issue points | S5, S6, B7 |
| Compliment point values | Not stated | S2, S6 |
| Featured multiplier size and how to get it | Not stated | S3 |
| Reward cap per contributor | Allowed, no number | S2, S7, S9 |
| Grant expiry length | Not stated | S11 |
| Contributor appeal against removal | Not stated | S9 |
| Criteria organizers use to approve a repo | Not stated | S5, S9 |
| KYC for maintainers | Not stated in docs. Blog says required | S5, B6 |
| Terms "last updated" date | Not stated | S9 |
| Quadratic reward scaling | Not in docs. Blog only | S2, B3, B4 |

## 11. What Proviso must do before applying (from our own docs)

These are our rules, not Drips rules. They come from PRD section 11 and `docs/Constraints.md`.

- Demo runs from a clean clone with one command (W-02).
- README shows 8 of 10 items accepted and the remainder returned (W-01).
- First Wave capped at 10 issues, or 5 if review time is under two hours a day.
- Each issue uses the template in PRD appendix B and fits in one Wave week.
- Money code stays with maintainers. Contributors test and attack it. Locked paths need approval per issue.
- A rejected repo can only come back through the appeal process in section 9, so the first application must be ready.

## 12. Pre-Wave checklist

Do this before every Wave. Record the date next to each line.

| # | Check | Where |
|---|---|---|
| 1 | Reread the Terms and Rules. Note any change since the last check | S9 |
| 2 | Read the newest changelog on the Drips blog. List any new cap, deadline or check | Drips blog, Wave category |
| 3 | Confirm the Wave dates and reward budget on the Stellar program page | S12 |
| 4 | Confirm points per complexity are still 100, 150, 200 | S2 |
| 5 | Read the live per-repo and per-org points budget in the app, Maintainers then Orgs and Repos | S3 |
| 6 | Read the live repo application limit in the application flow | S4 |
| 7 | Confirm the contributor caps: pending applications and issues per org, and whether "per org" counts assignments or resolutions | S7 |
| 8 | Confirm KYC and phone check rules for maintainers and contributors | S7, S9, blog |
| 9 | Confirm the maintainer response window before the bot can issue points | Newest changelog |
| 10 | Confirm Compliment window (7 days) and review window (14 days) | S6, S5 |
| 11 | Confirm the leaderboard state, so issues do not promise something the app does not show | S2, app |
| 12 | Check that our planned issue count and points fit the live budgets, and that every issue fits in the Wave window | This page, section 3 |
| 13 | Check that the Drips Wave GitHub app is installed and all repos to apply are public | S5, B7 |
| 14 | Confirm our maintainer can check the dashboard daily during the Wave | S6 |
| 15 | Update the check dates on this page and note any disagreement found | This page |
