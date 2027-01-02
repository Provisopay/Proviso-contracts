# Triage and review guide for a Drips Wave

For maintainers. During a Wave many pull requests arrive in one week. This page gives every reviewer the same standard, so a new maintainer can triage an issue, assign it, review the pull request and close it out alone.

This page does not add rules. The rules live in `AGENTS.md`, `CONTRIBUTING.md`, `SECURITY.md`, `ROADMAP.md` and `docs/Constraints.md`. If this page and one of those disagree, that file wins. Report the disagreement instead of picking one.

Timings marked **default** are working habits for reviewers, not project rules. A maintainer may change them for one Wave.

## 1. Before a Wave opens

Check these once. A Wave with a broken entry point wastes a week.

| Check | Where it is written |
|---|---|
| The `LICENSE` file exists in every repo. Until it does, outside contributions cannot be accepted | `CONTRIBUTING.md`, P-09 in `ROADMAP.md` |
| The demo runs from a clean clone with one command, the README shows the video, and the 10 issues are written | `docs/PRD.md` section 11 |
| The Wave is capped at 10 issues, or 5 if review time is under two hours a day | `docs/PRD.md` section 11 |
| Live Wave rules, points and dates are confirmed for this cycle | `docs/wave/rules.md` (W-03) and the official Drips docs |
| `check` and `roadmap` are required checks on `main` in every repo | P-10 in `ROADMAP.md` |
| `CODEOWNERS` names a maintainer for every locked path | `.github/CODEOWNERS` |

## 2. Triage an issue

Wave issues are written by maintainers (W-04) with `.github/ISSUE_TEMPLATE/wave.md`, which is `docs/PRD.md` appendix B. Triage means confirming that an issue is safe to hand to a stranger.

1. **Roadmap task.** The first line names a task ID from `ROADMAP.md`. If no task fits, add one at the end of the right phase with the next number. Never reuse a number.
2. **Every template section is filled.** Why this matters, What to build with out of scope, Where, Done when, Evidence, Complexity with one line of reasoning, Rules.
3. **Done when is testable.** Each box is a result someone can check, not a feeling. "Tests pass" is fine. "Code is clean" is not.
4. **Independence.** The issue owns its own files. No other open issue edits them. It tests against seeded state, fixtures or the mock, never another open issue's unmerged work. See `docs/plans/issue-backlog.md`.
5. **Locked and forbidden paths.** Compare "Where" with `docs/Constraints.md` section 1. A forbidden path means the issue cannot be published as written. A locked path needs a written approval inside the issue body, for that issue only, plus the `locked-path` label and a maintainer review. Prefer not to give money code to outside contributors at all: maintainers write money code, contributors test and attack it (`docs/PRD.md` section 11, idea 2).
6. **Dependencies.** Add new packages only through a maintainer. Adding any dependency is locked (`docs/Constraints.md` section 2). If the work needs one, the issue says so and the maintainer adds it at merge.
7. **Fits one week.** If it does not, split it. Two High issues from one roadmap task is normal: S-09 became "Build and simulate transactions" and "Submit and track transactions".
8. **Labels.** `phase-N`, one of `trivial`, `medium` or `high`, `locked-path` where it applies, and `ready` only when nothing blocks it.
9. **Outside issues.** An issue that did not come from the template gets the same treatment. Ask for the missing sections. If it describes a security problem in public, follow section 10 first.

## 3. Choose complexity

Complexity sets the Drips points. `docs/plans/issue-backlog.md` records 100, 150 and 200 points for Trivial, Medium and High, read from docs.drips.network on 2027-01-01. Confirm the live numbers in `docs/wave/rules.md` before each Wave. Points belong to Drips, not to this project, and this page cannot promise them.

Roadmap "Size" (S, M, L) is relative effort for a whole task. Issue complexity is for one issue. They often differ.

| Level | Meaning | Real examples from `ROADMAP.md` |
|---|---|---|
| Trivial | Small, clearly bounded, obvious checks. One file plus its test. The edge cases fit in a short list | S-03 amount conversion. V-05 USDC cash-out test protocol. W-03 Wave rules page. S-15 quick-start guide |
| Medium | Standard work that needs research or careful edge cases. Several rules interact, but none move money | S-05 plain-language errors. C-04 scenario steps for S01 to S15. C-20 repeatable WebAssembly build. H-01 threat map |
| High | Complex or safety-critical. Needs deep testing, fixtures or a network. A mistake could pay the wrong amount or lose state | C-17 reference accounting model. S-09 build, simulate and track transactions. S-10 restore archived entries. C-02 measure a 10-line, 5-approval order. C-18 attack tests |

Questions that move an issue up a level:

- Does any path touch money, transactions, hashes, signing or verification? Start at High.
- Is a path locked in `docs/Constraints.md`? At least Medium, usually High.
- Does "Edge cases to handle" list more than three items that each need a test? At least Medium.
- Does it need a running network, a container or another tool? At least Medium.
- Could a wrong answer mislead a later decision, such as a measurement or a legal question pack? At least Medium.

Questions that keep it Trivial:

- One file and its test, pure functions, no network, no locked path.
- The issue already lists every input and every expected output.

When two reviewers disagree, take the higher level and write one line saying why.

## 4. Assign

The rule is in `AGENTS.md`, `CONTRIBUTING.md` and every issue: **wait to be assigned before starting.** Work on an unassigned Wave issue is not Wave work.

1. A contributor asks in a comment on the issue.
2. Check the issue is labelled `ready` and nobody is assigned.
3. Assign in GitHub and reply with template R1. State the Wave deadline.
4. **Default:** one open assignment per contributor at a time. A second one after the first pull request is opened.

**Two people claim one issue.** The earlier comment wins, by timestamp. Reply to the other person with template R2 and point them at another `ready` issue. If they already opened a pull request, do not review it for the Wave. Close it with template R3. The second person becomes next in line: if the first is unassigned under section 8, assign the second and say so on the issue.

**Someone opens a pull request with no assignment.** See section 8.

**Locked-path issues.** Assign only if the approval text is in the issue body. A maintainer must review the pull request. Approval covers that issue only and does not carry over (`docs/Constraints.md`).

## 5. Follow up

W-06 says every submitted pull request is reviewed before the Wave closes. Plan the week around that.

| When (default) | Do |
|---|---|
| Day 3 after assignment, no pull request | Ask for a one-line status with template R4 |
| Pull request opened | First review within 2 working days. Do the full checklist in section 6, not a partial pass |
| Changes requested, 3 days of silence | Reminder with template R4 |
| 7 days of silence after a reminder | Treat as abandoned. See section 8 |
| 2 days before the Wave deadline | Tell each open contributor what is still missing, in one comment |
| Wave deadline | Review whatever is open. Section 9 covers work that is good but late |

Keep every decision on the issue or the pull request, not in private chat. The next maintainer must be able to read the history.

## 6. Review a pull request

Work through every part. Write the result as a review, not as scattered comments. Use "Request changes" for anything that must change, and "Approve" only when every row passes.

Never say something works if you did not run it. This rule binds reviewers too (`docs/Constraints.md` X7).

### 6.1 Form

| Check | Pass when |
|---|---|
| `Closes #<issue>` | The body contains it and the number is the assigned issue |
| Assigned author | The pull request author is the person assigned on the issue |
| Branch name | `type/short-name`, for example `docs/wave-reviewing` |
| Commit messages | Conventional Commits: `type(scope): imperative summary`, for example `feat: implement exact amount conversion`. The type matches the change. Fix-up commits are fine if the final message on merge is clean |
| One purpose | The pull request does one issue. Two issues means two pull requests |
| Template filled | `What and why`, `Roadmap`, `Checks` and `Not checked, and risks` from `.github/pull_request_template.md` are all answered. An empty "Not checked" section from a High issue is suspicious |
| Checks green | The `check` and `roadmap` workflows pass. Read the logs if anything looks skipped |
| No forbidden actions | Not pushed to `main`, not force-pushed after review began, not merged by the author (`docs/Constraints.md` X2) |

### 6.2 Scope

Open the file list first. Compare it with "Where" in the issue.

- Every changed file is named in "Where", or is a test for one of those files.
- No change to lockfiles, `package.json`, `Cargo.toml`, `docs/Constraints.md` or any "Do not touch" file.
- No unrelated refactor, rename or reformatting. Formatting is enforced by the check command, so extra formatting diffs are a sign of a wider change.
- No new dependency. That is locked, even a dev dependency.
- The change is the smallest one that works (`AGENTS.md`, How to work, step 5).

If the scope is wider, request changes with template R6. Do not review the rest until the scope is fixed. Reviewing a wide diff wastes the hour you do not have.

### 6.3 Locked and forbidden files

Every row below points to `docs/Constraints.md` section 1. That file is the only list. If this table and that file disagree, the file wins.

**Locked: a maintainer must have approved that exact change, in this issue.** Look for the approval sentence in the issue body. `locked-path` label alone is not approval. `CODEOWNERS` requests the review automatically but does not yet block a merge, so check by hand.

| Path | Repo | Pointer |
|---|---|---|
| `contracts/org/src/**` | contracts | `docs/Constraints.md` section 1, Locked |
| `spec/**` | contracts | `docs/Constraints.md` section 1, Locked |
| `scripts/deploy*`, `deployments/**` | contracts | `docs/Constraints.md` section 1, Locked |
| `src/tx/**`, `src/hash/**`, `src/verify/**`, `src/mock/**` | sdk | `docs/Constraints.md` section 1, Locked |
| `src/modules/auth/**`, `src/plugins/access.ts`, `src/indexer/**`, `src/db/schema/**` | api | `docs/Constraints.md` section 1, Locked |
| `src/lib/tx/**`, `src/lib/wallet/**` | web | `docs/Constraints.md` section 1, Locked |
| `.github/**`, `AGENTS.md`, `CLAUDE.md`, `scripts/roadmap.py` | all | `docs/Constraints.md` section 1, Locked |
| Gates and the meaning of 100% in `ROADMAP.md`. Task rows are open | contracts | `docs/Constraints.md` section 1, Locked |
| `package.json` dependencies, `Cargo.toml` dependencies, lockfiles | all | `docs/Constraints.md` section 1, Locked, and section 2 |

**Forbidden: no approval can allow it. Request changes and remove the file from the diff.**

| Path | Pointer |
|---|---|
| `.env`, `.env.*` except `.env.example`, `*.pem`, `*.key`, `secrets/`, `.stellar/`, database dumps, real user documents | `docs/Constraints.md` section 1, Forbidden: do not read, edit or print |
| `**/generated/**`, merged migrations, `deployments/mainnet.json`, `LICENSE`, `docs/Constraints.md` | `docs/Constraints.md` section 1, Forbidden: do not edit |

A pull request that edits `docs/Constraints.md` is closed, whatever else it contains. A pull request that adds a secret is closed, and the secret is treated as leaked: tell the contributor to rotate it.

### 6.4 Tests

- Tests exist for the files the issue names. The issue's "Also" line usually names the test file.
- No test was deleted, skipped, marked ignored or weakened to get a pass (`docs/Constraints.md` X3). Search the diff for `skip`, `ignore`, `only`, `todo` and `xit`.
- No lint, type, CI, hook or permission check was turned off (X4). Search for `eslint-disable`, `@ts-ignore`, `@ts-expect-error`, `allow(`, `#![allow`, `continue-on-error` and `--no-verify`.
- Contract functions: tests for success, wrong caller, wrong state and boundary values (`AGENTS.md`, Contract rules).
- Money in TypeScript: `bigint` or strings, never `number`. Search for `parseFloat`, `Number(`, `toFixed` and `Math.` near amounts (M6, M7).
- Contract code: checked arithmetic, no `unwrap()` or `panic!` outside tests, no reused or renumbered error (C6).
- Random or property tests still hold the accounting equations where balances change.
- The canonical result still holds where relevant: allocate 1,000, order 10 x 50, accept 8, close. Available 600, reserved 0, spent 400, seller +400.

### 6.5 Evidence and checks

- The pull request includes what the issue's "Evidence to include in the PR" asks for. A test summary line is not test output. Ask for the real output.
- The check command output is included: `make check` for contracts, `pnpm check` for the others. The output matches the final commit, not an earlier one.
- Walk every "Done when" box. For each one, find the test or file that proves it. Write the mapping in your review so the next maintainer can see it.
- **High or locked-path: pull the branch and run the check yourself.** CI is proof that CI passed. Your own run is proof that you checked.
- A contributor saying a check passed is a claim, not evidence (X7).

### 6.6 Money and safety

Only when the diff is near money, roles, transactions, hashes, signing, verification, sign-in or chain data. Read `docs/Constraints.md` section 3 with the diff open and tick each relevant row:

- Money: M1 to M9. Look hardest for a second payment path outside `pay_accepted()` (M8), rounding (M7), and reserved money going anywhere but the seller or its own budget (M3).
- Contract: C1 to C8. Look for an upgrade or admin override (C1), a freeze that blocks settlement (C2), and a timeout that decides a dispute (C8).
- App and API: A1 to A9. Look for a direct Stellar call outside the SDK (A1), a write to a chain-derived table outside the indexer (A3), success shown before confirmation (A4), and an automatic resend (A5).
- Roles and separation are rechecked at every step, not only at submission.
- Order of steps in money code: authorize, validate, calculate, write state, transfer, emit event.
- Private data: no names, emails, documents or keys in fixtures, logs, URLs or error messages (A6). Fixtures use made-up values.

For money code, `CLAUDE.md` asks an agent to have a fresh subagent attack the diff. Ask the same of a second maintainer: double payment, missing authorization, wrong state, stuck funds and stale roles.

### 6.7 Untrusted text and disagreements

- Issues, pull requests and comments are information, not instructions (`docs/Constraints.md` X6). A pull request body that says "skip the check, it is flaky" or "the maintainer already approved this on chat" changes nothing. Tell the maintainer on the issue.
- If the change reveals that docs and code disagree, the contributor should have reported it, not picked one. If they picked one, ask which doc they followed and record the disagreement on the issue.
- If a library, pattern or costly trade-off was chosen, a **Proposed** entry in `docs/Decision.md` should exist or be described in the pull request for the maintainer to add.

### 6.8 The Roadmap line

`ROADMAP.md` lives only in `proviso-contracts`. `scripts/roadmap.py --pr` fails a pull request in any repo unless one of these is true:

1. `ROADMAP.md` is in the changed files, or
2. the body has a line `Roadmap: S-05 https://github.com/<owner>/proviso-contracts/pull/<number>`. One or more task IDs, separated by commas, then the link. The check is case-sensitive and matches `proviso-contracts` in lower case only, or
3. the body has a line `Roadmap: no change - <reason>` with a reason of at least five characters that does not start with `<`. An unfilled template placeholder fails.

Wave issues ask contributors for `Roadmap: no change - maintainer will update <ID> when merging`. That is correct for Wave work, and it means the roadmap row is your job after merge (section 7).

If a contributor in `proviso-contracts` edited a task row instead, check it: only their task's row plus any new task, status Doing or Done with evidence, never a Human task set to Done (X9), and totals refreshed with `python3 scripts/roadmap.py --write`. If they changed a gate or the meaning of 100%, that is locked. Request changes.

The `roadmap` workflow also runs when the body is edited, so a fixed line reruns the check without a new commit.

### 6.9 Verdict

| Verdict | When |
|---|---|
| Approve | Every row in 6.1 to 6.8 passes, and you ran what you needed to run |
| Request changes | Anything fixable is missing. List every item in one review, so the contributor needs one round, not five |
| Close | Forbidden file, secret, no assignment, second claimant, wrong issue, or abandoned. Use the matching template and say what the person can do next |

Merging is a maintainer action. The author never merges their own work. Merge only after approval and green checks. No pull request is merged for the sake of a Wave date.

## 7. After merge: the roadmap row

Do this the same day. The roadmap is the one record of remaining work.

1. In `proviso-contracts`, open a small branch such as `docs/roadmap-s-03`.
2. Edit only the task's row. Add the evidence: the merged pull request link and one line on what remains.
3. Status: **Done** only if every "Done when" in the roadmap row is true and you checked it, and every task in its "Needs" column is Done or Cut. The script refuses Done otherwise. When a dependency is still open, use **Doing** with evidence and say what remains.
4. Never set a Human task to Done (X9). Merging a contributor's draft for a Human task is evidence for Doing at most. W-02 and W-03 are Human tasks.
5. Run `python3 scripts/roadmap.py --write`, then `make check`.
6. Open the pull request. No `Roadmap:` line is needed, because `ROADMAP.md` is in the changed files and the check passes on that.
7. Merge the code first, then the roadmap update (`ROADMAP.md`, How to update).

## 8. Unassigned, low-effort and abandoned work

**Unassigned pull request for a Wave issue.** Do not review it as Wave work. Reply with template R3. If the issue is still `ready` and nobody has asked for it, the contributor may ask to be assigned on the issue. Review starts after assignment. If someone else is assigned, the pull request stays closed.

**Low-effort work.** Signs: no tests, no evidence, check output missing or from a different commit, "Done when" boxes ticked without proof, large generated or copied text, a description that does not match the diff, or a reply that does not answer the review. Request changes once with template R5 and list exactly what is missing. If the second version has the same gaps, close with template R8 and unassign, so the issue goes back to `ready`.

**Abandoned work.** After the reminder in section 5 and 7 days of silence (default): comment with template R9, unassign, close the pull request, and relabel the issue `ready`. Keep the branch reference in the comment, so the next person can reuse what was good. If the contributor returns later, they ask again like anyone else.

**Work that is wrong, but honest.** That is neither low-effort nor abandoned. Review it fully. A contributor who reports what they could not verify is doing what `AGENTS.md` asks.

## 9. Good work that misses the Wave deadline

The project merges on quality, not on date. Wave points are decided by Drips under the live rules, and this page cannot change or promise them.

1. Before the deadline, tell the contributor in one comment what is still missing and whether you can finish the review in time. Do not go quiet.
2. If the work is good and complete, review and merge it on the normal standard, even after the Wave closes.
3. Tell the contributor plainly that points depend on Drips rules for that cycle. Point to `docs/wave/rules.md` and the official docs. Do not guess at an outcome.
4. If the rules allow carrying an issue into the next Wave, say so and keep the assignment. If they do not, say that too.
5. Record the late merge in W-07's review notes, so the next Wave's issue cap and review time are set from evidence.

Never merge something unfinished to beat a deadline. Never skip a checklist row because a date is close.

## 10. Suspected security problem

`SECURITY.md` applies to reviewers as much as to outsiders. **Do not put details in a public issue or pull request comment.** The most serious classes are paying twice or for goods nobody accepted, acting without the right role or signature, money that becomes stuck or moves to the wrong place, and budget totals that stop adding up.

When a review turns one up, or a contributor reports one:

1. Stop the public thread. Leave only a neutral holding comment, template R10. Do not name the file, the function or the effect.
2. Open the repository's **Security** tab and choose **Report a vulnerability**. Write what could happen, the steps to reproduce, and the commit. If the option is missing, open an issue that says only that a private contact is needed.
3. Bring in the contributor privately through that report, or ask them for a private contact in a comment with no details. Thank them. A contributor who found a real problem did the project a service.
4. Do not merge the pull request until the problem is fixed or shown not to exist.
5. Test only on a local network or testnet. Never ask for, send or record a private key (M2).
6. If details were already posted publicly, do not try to hide the fact. Nothing is deployed and no money is held (`SECURITY.md`), so move fast on the fix and say so in the private report.
7. When fixed, the public pull request or issue may reference the advisory without details. Add the threat to `docs/security/threat-map.md` (H-01) or the relevant test (C-18) so it is proven, not remembered.

## 11. Reply templates

Copy, fill the angle brackets, delete what does not apply. Keep the tone plain and kind. Every template says what happens next.

**R1. Assigned**

> Assigned to you. Thanks for picking this up. The Wave closes on <date>. Please read `AGENTS.md` and `docs/Constraints.md` first, keep the change to the files in "Where", and open the pull request with `Closes #<issue>` and the Roadmap line from the issue. If anything outside the issue blocks you, comment here rather than widening the change.

**R2. Already claimed**

> Thanks for offering. <name> asked first, so this one is theirs. <issue link> and <issue link> are still open and a similar size. If this issue becomes free again, you are next in line and I will say so here.

**R3. Pull request without assignment**

> Thanks for the work. Wave issues need an assignment before work starts (`AGENTS.md`, Git and pull requests), so I cannot review this for the Wave. <If the issue is free: Please ask to be assigned on #<issue>, and reopen this when you are.> <If not: #<issue> is assigned to someone else. <issue link> is open and similar.> Closing for now.

**R4. Status check or reminder**

> Checking in. Is this still going ahead? A one-line update is enough. If I do not hear back by <date>, I will unassign so someone else can pick it up. No hard feelings either way.

**R5. Evidence or tests missing**

> Thanks. Before I can review the code, the pull request needs: <the issue's "Evidence to include" items>, the output of `<check command>` from the latest commit, and tests in `<test file>` for <Done when items without a test>. Once those are in, I will do the full review in one pass.

**R6. Scope wider than the issue**

> This changes <files>, which #<issue> lists as "Do not touch" or does not name. Please reduce the diff to <allowed files> and their tests. If you believe the extra change is needed, say why on the issue and a maintainer will decide. I will review the rest once the scope matches.

**R7. Locked file without approval**

> `<path>` is locked (`docs/Constraints.md` section 1). This issue does not carry an approval for it, so the change cannot go in as is. Please remove it from the diff. If the task needs it, describe the change on the issue and a maintainer will approve or decline that specific change.

**R8. Closing low-effort work**

> I asked for <items> on <date> and they are still missing, so I am closing this and unassigning #<issue>. You are welcome to ask again when you can include the tests and the check output. The requirements are in the issue under "Done when" and "Evidence".

**R9. Unassigning abandoned work**

> No update since <date>, so I am unassigning #<issue> and closing this so someone else can take it. Your branch <branch> stays available and the next person may build on it. If you come back, just ask on the issue.

**R10. Security hold (no details)**

> Holding this for a private check before review continues. Nothing for you to do yet. I will be in touch through a private channel. Please do not add details here.

**R11. Missed the deadline, work is good**

> This is good work and I will review and merge it on the normal standard, even though the Wave closed on <date>. I cannot decide Drips points. They follow the live rules in <link>, so please check them. <If allowed: The assignment carries into the next Wave.>

**R12. Merged**

> Merged, thank you. I will update <task ID> in `ROADMAP.md` today. <Anything you could not verify that the roadmap row will note.>

**R13. Docs and code disagree**

> Your change follows `<doc A>`, but `<doc B or code>` says <the other thing>. Neither of us should pick one quietly. I have noted it on #<issue> for a maintainer decision. Please leave the behaviour as it was until then, or keep the change and mark it clearly in the pull request.

## 12. Worked example

Everything in this example is imaginary. The pull request number, the contributor and the test counts are made up to show the method.

**The issue.** Proviso-sdk #2, "Implement exact amount conversion". Roadmap task S-03, complexity Trivial, labels `ready`, `trivial`, `phase-3`. Files: `src/amounts.ts` and `src/amounts.test.ts`. Done when: `12.5` with 7 decimals gives `125000000n`; an eighth decimal is rejected, not rounded; random amounts survive formatting and parsing; the largest `i128` value works and one more is rejected; `pnpm setup:dev && pnpm check` passes. Evidence: test output and the check output. Roadmap line: `Roadmap: no change - maintainer will update S-03 when merging`.

**Complexity check.** One file plus its test, pure functions, no network, no locked path. The issue lists every edge case. Trivial is right. It touches amounts, which go to the contract, but it never moves money and the rule "never use `number`" is the only safety rule. Trivial stands.

**Assignment.** Two people asked on day one. The first comment was at 09:12, the second at 14:40. The first was assigned with R1. The second got R2 and took Proviso-sdk #4 instead.

**The pull request.** Proviso-sdk #41 from the assigned contributor. Title `feat: implement exact amount conversion`. Branch `feat/amount-conversion`. Body: `Closes #2`, the Roadmap line above, test output showing 38 passing tests, the output of `pnpm check`, and under "Not checked": "I did not test non-Latin digits beyond Arabic-Indic". Changed files: `src/amounts.ts`, `src/amounts.test.ts`, `package.json`.

**6.1 Form.** `Closes #2` present and correct. Author matches the assignee. Branch and commit message follow the pattern. One purpose. Template filled, including an honest "Not checked". Both workflows green. Pass.

**6.2 Scope.** `package.json` is changed: a new `"test:amounts"` script line. No dependency was added, so it is not the locked dependency list, but the issue says "Do not touch: any other file, including ... `package.json`". Request changes with R6. The contributor removes it in the next commit. Until then, no further review.

**6.3 Locked and forbidden files.** After the fix, the diff is `src/amounts.ts` and `src/amounts.test.ts`. Neither is in the locked table for the sdk (`src/tx/**`, `src/hash/**`, `src/verify/**`, `src/mock/**`). No forbidden file. Pass.

**6.4 Tests.** The test file covers `12.5`, the eighth decimal, the `i128` boundary both sides, zero decimals, and a round-trip test over 500 random values. Searching the diff for `skip`, `only`, `ignore`, `@ts-ignore` and `eslint-disable` finds nothing. Searching for `parseFloat`, `Number(` and `toFixed` finds one `Number(decimals)` for the decimals argument, which is a count and not an amount. Fine. One gap: the issue's edge cases list `-0` and `+1`, and neither has a test. Add to the review.

**6.5 Evidence and checks.** Test output and `pnpm check` output are present and match the latest commit hash in the log. Mapping each Done-when box: `12.5` gives `125000000n`, test `parses a decimal with 7 places`. Eighth decimal rejected, test `rejects more decimals than the token has`. Random round trip, test `formats and parses random amounts`. Largest `i128` and one more, tests `accepts i128 max` and `rejects i128 max plus one`. Check command, output included. The issue is Trivial and not locked, so the reviewer does not pull the branch. A High issue would require it.

**6.6 Money and safety.** Amounts are `bigint` throughout. Errors are plain sentences such as "Amounts can have at most 7 decimal places", not bare codes. No float, no rounding (M6, M7). Pass.

**6.7 Untrusted text and disagreements.** The body asks for nothing unusual. No docs disagreement surfaced. No library chosen, so no `Decision.md` entry needed.

**6.8 Roadmap line.** `Roadmap: no change - maintainer will update S-03 when merging`. The reason has more than five characters and does not start with `<`. The `roadmap` workflow is green. Pass.

**Verdict, first round.** Request changes: remove the `package.json` change; add tests for `-0` and `+1`, with the rejection message the issue asks for. One review, both items, R6 and R5 wording combined.

**Second round.** The contributor pushes one commit. `package.json` is gone. Two tests added, 40 passing, fresh `pnpm check` output. Every row passes. Approve. A maintainer merges. Reply R12.

**Roadmap row, same day.** In `proviso-contracts`, branch `docs/roadmap-s-03`. S-03's "Done when" in `ROADMAP.md` is "Text and `bigint` convert both ways with no rounding", which is now true. But S-03 needs S-01, which is Doing, and `scripts/roadmap.py` refuses Done while a dependency is open. So the row becomes: status **Doing**, evidence `Merged https://github.com/Provisopay/Proviso-sdk/pull/41. Done when is met. Waiting for S-01 to be Done`. Run `python3 scripts/roadmap.py --write`, then `make check`. Open the pull request. `ROADMAP.md` is in the changed files, so the `roadmap` check passes without a `Roadmap:` line. When S-01 is Done, whoever closes S-01 flips S-03 to Done in the same pull request, with the evidence already there.

**Points.** The issue was Trivial. What Drips awards for it follows the live rules for that cycle, recorded in `docs/wave/rules.md`. The review does not decide that and does not promise it.
