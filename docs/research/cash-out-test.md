# USDC cash-out test protocol

**Roadmap task:** V-05 (Test cashing out USDC in the first country). **Risk:** `docs/PRD.md` section 12, "Seller cannot convert USDC to local money". **Feeds:** V-07, the continue, change or stop decision in `docs/PRD.md` section 9.

A seller who cannot turn USDC into local money will not use Proviso. This protocol tests that with one real, small conversion. It is written for someone who has never used USDC. It does not recommend a provider. Choosing one is part of the test.

**Who runs this:** a person, using their own wallet and their own bank or mobile money account, with the owner's go-ahead. A coding agent must never run it. Agents may not sign with real funds (`docs/Constraints.md` X1).

## 1. Words you need

- **USDC** is a digital token worth one US dollar. On Stellar it is issued by Circle. Amounts use 7 decimal places, so 12.5 USDC is stored as 125000000 (`docs/ARCHITECTURE.md` section 5.3).
- **Stellar** is the network that moves the token. Proviso pays sellers in USDC on Stellar.
- **XLM** is Stellar's own coin. You need a little of it to open an account, to hold USDC and to pay network fees.
- **Wallet** is the app that holds your keys and signs transactions. You choose it. Proviso never holds keys.
- **Trustline** is a setting on your Stellar account that says "I agree to hold this token from this issuer"; without one, your account cannot receive USDC.
- **Provider** is the business that takes your USDC and pays local money to your bank or mobile money account. On Stellar this is often called an **anchor**. It can also be an exchange.
- **Cash-out** (or off-ramp) is the act of converting USDC to local money.

## 2. Safety rules

Read these twice. They apply to every step.

1. **Smallest possible amount.** Use the provider's minimum, or the smallest amount that makes the fees readable. Never more than you are willing to lose. Suggested ceiling: the value of 50 USD.
2. **Own account only.** The wallet is yours. The bank or mobile money account is yours and in your name. Never use a friend's, a colleague's or the organization's account.
3. **Never write keys or account numbers in the notes.** No secret key. No recovery phrase. No bank account number, card number, IBAN or mobile money number. No wallet address and no transaction hash either, because they identify your wallet. Keep such things in your own private place if you need them.
4. **Nobody legitimate asks for your secret key or recovery phrase.** If a provider, a support chat or a web page asks for either, stop. Record it as a failure. Do not continue with that provider.
5. **Never send a second payment to "check" a first one.** A stuck conversion is handled in section 7.1.
6. **Use a wallet that holds only the test money.** Do not test from a wallet that holds anything else.
7. **Use official channels only.** Start from the provider's own site or from your wallet's built-in list. Do not follow links from messages, ads or chat.
8. **Identity documents go to the provider only, through its own form.** Never through email, chat or a messaging app. See section 7.2.
9. **Record as you go.** Fill the sheet in section 5 during the test, not from memory afterwards.

## 3. Choosing a provider

Do not pick the first result. List at least two candidates and score them on the criteria below. Record the scores in sheet A. The protocol does not name or favour any provider.

**Must have. Reject the provider if any of these is "no".**

| # | Criterion | How to check |
|---|---|---|
| P1 | Serves your country and pays out in your local currency | Its supported countries and currencies page |
| P2 | Accepts **USDC on the Stellar network**, not only USDC on other networks | Its deposit or withdraw page must say Stellar. USDC exists on many networks, and sending to the wrong one loses the money |
| P3 | Pays out to a bank or mobile money account in the sender's own name | Its payout options |
| P4 | Is a registered or licensed business where it operates | Its legal or about page, and the regulator's public register if there is one |
| P5 | Publishes its fees and how it sets the exchange rate, before you commit | Its fees page, or a quote screen shown before you send |
| P6 | States its identity requirements before you start | Its sign-up or verification page |

**Should have. Score 0, 1 or 2 each. Prefer the higher total.**

| # | Criterion | 2 points if |
|---|---|---|
| P7 | Stated payout time | One working day or less |
| P8 | Minimum per transaction | Low enough for a small test |
| P9 | Limits per day and per month | High enough for a seller's real invoices, say 10 times a typical order |
| P10 | Business accounts | Supports accounts for a registered business, not only individuals. Sellers are businesses |
| P11 | Support | A support channel with a stated response time |
| P12 | Works inside a wallet | The withdrawal opens from a wallet's built-in list (the Stellar standard for this is SEP-24). Less to go wrong for a seller |
| P13 | Track record | Has operated for over a year, and public reviews do not show a pattern of frozen payouts |

Test the highest-scoring candidate first. If it fails, test the next one. Each attempt gets its own sheet B.

## 4. The test, step by step

Allow one hour of active work, then waiting time. Fill sheet B as you go.

### Step 1. Prepare the wallet

1. Install a Stellar wallet you trust. Create a **new** account for this test. Write the recovery phrase on paper and keep it private. Never type it into the notes.
2. Fund the account with a little XLM. An account needs 1 XLM to exist, 0.5 XLM more for the USDC trustline, and a small amount for fees. 3 XLM is plenty. Buy or receive it any way you like.
3. Add the USDC trustline. See section 7.3 for how. Check that the issuer shown in the wallet matches Circle's published issuer for Stellar (source [2] in section 9).
4. Write the wallet name and version in sheet B. Do not write the address.

### Step 2. Get a small amount of USDC

Receive or buy a small amount of USDC on Stellar into the test wallet. Options include buying from an exchange that supports Stellar withdrawals, or a teammate sending it from their own wallet. Confirm that the wallet shows the balance and that the token's issuer is Circle's. If your wallet shows an unknown issuer, stop and check.

Record the amount as "USDC in wallet" in sheet B.

### Step 3. Sign up with the provider

1. Go to the provider's official site, or open it from the wallet's built-in list.
2. Create an account in your own name. Complete the identity checks it asks for. Record in sheet B what was asked for (the type, such as "passport photo" or "proof of address"), how long the check took, and whether it passed. Do not record the documents or their numbers.
3. Add your own payout account. Never record its number in the sheet.

Start the clock for "sign-up time" when you begin and stop it when the provider says you may withdraw.

### Step 4. Get the quote

1. Start a withdrawal for the test amount, in USDC, to your payout account.
2. Before you confirm, write down every number the provider shows: the amount of USDC it will take, the exchange rate it offers, each fee by name, and the local amount it promises to pay. Note whether the rate is fixed for a period ("locked") or may change.
3. Look up the mid-market rate for USD to your currency at the same minute from any public currency site. Record it and the site name. It is the reference for the cost calculation. USDC is meant to be worth 1 USD, so the mid-market USD rate is the fair comparison.
4. If anything shown does not match the published fees from section 3, record the difference.

### Step 5. Send the USDC

1. Follow the provider's instructions. Usually the provider gives an address and often a memo or reference. If a memo is shown, you must include it. Missing it is a common cause of stuck conversions.
2. Check on the confirmation screen that the amount and the network (Stellar) are right.
3. Confirm in the wallet. Note the time as "sent". Do not record the transaction hash in the sheet.
4. Wait for the wallet to show the payment as confirmed. On Stellar this normally takes a few seconds.

### Step 6. Confirm arrival

1. Watch the provider's transaction status. Record each status change and its time.
2. Check your bank or mobile money account. Record the time the money arrived and the exact amount received, after any fee your own bank charged for receiving it.
3. Stop the clock. "Payout time" is from "sent" to the money being usable in your account.
4. Compare the received amount with the promised amount. Record any difference.

### Step 7. Close out

1. Calculate the total cost with section 6. Write it in sheet B.
2. Decide pass or fail with section 8.
3. If the test wallet still holds USDC, you may keep it for a second attempt or send it back to where it came from. When the USDC balance is exactly zero you can remove the trustline and get the 0.5 XLM back.
4. Check the sheet once more for anything private, then add it to this folder or give it to the owner.

## 5. Record sheets

These sheets contain no private data by design. There is no field for a key, address, hash, account number, document number, name or email. If you find yourself wanting to add one, do not.

### Sheet A: provider choice

One row per candidate. Use the provider's public business name.

| Provider | P1 | P2 | P3 | P4 | P5 | P6 | P7 | P8 | P9 | P10 | P11 | P12 | P13 | Total | Tested? |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| | yes/no | yes/no | yes/no | yes/no | yes/no | yes/no | 0-2 | 0-2 | 0-2 | 0-2 | 0-2 | 0-2 | 0-2 | | |

### Sheet B: one conversion attempt

| Field | Value | Notes |
|---|---|---|
| Attempt number | | 1, 2, 3 |
| Date of test | | |
| Country and local currency | | |
| Provider (public business name) | | |
| Provider type | | anchor in wallet, exchange, other |
| Wallet app and version | | |
| Tester role | | for example "team member". No names |
| **Identity checks** | | |
| Documents asked for (types only) | | for example "ID photo, selfie" |
| Extra documents asked for later (types only) | | see 7.2 |
| Sign-up time, start to "may withdraw" | | hours or days |
| Business account offered? | | yes, no, not checked |
| **Amounts and rate** | | |
| USDC in wallet before | | |
| USDC sent | | |
| Mid-market USD rate at quote time, and source site | | 1 USD = ? local |
| Provider's exchange rate | | 1 USDC = ? local |
| Rate locked? For how long? | | |
| Provider fee 1, name and amount | | |
| Provider fee 2, name and amount | | |
| Network fee paid by wallet, in XLM | | |
| Own bank's receiving fee, local | | |
| Local amount promised | | |
| Local amount received | | |
| **Time** | | |
| Time sent | | local time |
| Time provider marked complete | | |
| Time money usable in own account | | |
| Payout time (sent to usable) | | |
| **Limits** | | |
| Provider minimum per transaction | | |
| Maximum per transaction | | |
| Maximum per day | | |
| Maximum per month | | |
| **Failures and surprises** | | |
| Anything that did not work, in order | | what, when, how it was resolved |
| Support contacted? Response time? | | |
| Provider asked for secret key or recovery phrase? | | must be "no" |
| **Result** | | |
| Total cost, local | | section 6 |
| Total cost as % of reference value | | section 6 |
| Result | | pass, pass with concerns, fail. Section 8 |
| Reasons | | |

## 6. Cost calculation

Total cost answers one question: how much less did you receive than the fair value of what you sent?

**Reference value** = USDC sent x mid-market USD rate at quote time.

**Received** = local amount that reached your own account, after your own bank's receiving fee.

**Total cost** = reference value minus received.

**Total cost %** = total cost / reference value x 100.

Also convert the network fee to local money and add it to total cost. It is usually too small to matter, but record it.

Round money to 2 decimal places only at the end. Show the working on the sheet so someone else can check it.

### Worked example

Numbers are made up. Local currency is written as "L".

- USDC sent: 20.00
- Mid-market rate at quote time: 1 USD = 0.935 L
- Provider's rate: 1 USDC = 0.920 L
- Provider fee: 1.00 USDC, taken before conversion
- Own bank's receiving fee: 0.50 L
- Network fee: 0.00001 XLM, worth less than 0.01 L. Ignored in the total, recorded on the sheet.

Working:

1. Reference value = 20.00 x 0.935 = 18.70 L
2. USDC converted after the provider fee = 20.00 - 1.00 = 19.00 USDC
3. Local amount paid by the provider = 19.00 x 0.920 = 17.48 L
4. Received after own bank's fee = 17.48 - 0.50 = 16.98 L
5. Total cost = 18.70 - 16.98 = 1.72 L
6. Total cost % = 1.72 / 18.70 x 100 = **9.2%**

Where the cost went, for the reasons column:

| Part | Working | Local | % of reference |
|---|---|---|---|
| Provider fee | 1.00 USDC x 0.935 | 0.935 L | 5.0% |
| Rate spread | 19.00 x (0.935 - 0.920) | 0.285 L | 1.5% |
| Own bank's fee | | 0.50 L | 2.7% |
| **Total** | | **1.72 L** | **9.2%** |

The parts add up to the total. If they do not, a number was copied wrong.

In this example the cost is far above the threshold in section 8. At 20 USDC, the flat fee dominates. Record on the sheet what the percentage would be at a realistic order size, for example 500 USDC, using the same fees. Here: provider fee 0.935 L + spread 499 x 0.015 = 7.485 L + bank 0.50 L = 8.92 L on 467.50 L, which is 1.9%. Both numbers matter. The small test proves the route works. The scaled number says whether a seller would accept it.

## 7. When things go wrong

### 7.1 Conversion stuck halfway

The USDC has left your wallet, but the provider shows nothing, or shows "pending" past its stated payout time.

1. Do not send anything else. Not a second payment, not a "small test".
2. In your wallet, confirm the payment shows as successful on the Stellar network. If the wallet shows it failed, the USDC is still yours. Check the balance, then start again from step 5.
3. If it succeeded, check that you used the exact address and memo the provider gave. A missing or wrong memo is the most common cause. The money is then at the provider but not matched to you.
4. Wait the provider's stated payout time plus one working day.
5. Then contact support through the provider's official channel only. Give them the provider's own reference number for the withdrawal and the time sent. Support may ask for the transaction hash. You may give it to the provider. Do not write it in the sheet.
6. Record every contact and response time in the sheet.
7. Outcome rules:
   - Money arrives within 5 working days of sending: record the real payout time. The result can still pass, with a concern.
   - USDC returned to your wallet: record as a failure of this attempt. Try the next provider.
   - Nothing after 10 working days: record as **fail**. Stop chasing for the test, but keep chasing for your own money.

### 7.2 Provider asks for more identity documents

This may happen at sign-up, after the quote, or after the USDC is sent, when the money is already with the provider.

1. Check that the request comes from the provider's own site or app, signed in, not from an email link or a chat message. If in doubt, sign in directly and look for the request there.
2. Record the types of document asked for, and at which step. Never the documents, their numbers or their content.
3. Provide only documents about yourself, through the provider's own form. Never send documents by email, chat or messaging app. Never send your secret key or recovery phrase, whatever the reason given.
4. If you are not comfortable providing what is asked, stop. Record the attempt as a failure with the reason "identity request too heavy". Ask for your USDC back if it has already been sent, and record whether that worked.
5. Ask yourself the real question: could a typical small seller in this country supply this? A registered business should be able to show its registration and its owner's ID. Anything beyond that is a concern to record in the result.
6. Record the time from the request to approval.

### 7.3 Missing USDC trustline

**What it is:** a trustline is a setting on your Stellar account that says "I agree to hold this token from this issuer"; without one, your account cannot receive USDC, and any USDC sent to it fails.

You will meet this in three places:

- Your wallet cannot receive the test USDC in step 2.
- A provider that returns USDC cannot pay you back.
- A Proviso payout to a seller fails for the same reason. The contract then reverts the payment and nothing is lost, and the seller fixes their account (`docs/ARCHITECTURE.md` section 5.9).

**How to add one, in any wallet:**

1. Make sure the account holds enough spare XLM. Each trustline raises the account's minimum balance by 0.5 XLM, and the transaction costs a small fee. The most common failure is not enough spare XLM.
2. Find the wallet's "add asset", "manage assets", "trustlines" or "add token" screen. Names differ between wallets.
3. Choose USDC. Many wallets list it. If the wallet asks for the issuer, enter Circle's Stellar issuer account. Take it from Circle's own page (source [2]) on the day, not from a search result or a message.
4. Check the issuer shown matches Circle's exactly, character for character. Anyone can create a token called USDC. Only Circle's is the real one.
5. Confirm. The wallet signs a "change trust" transaction with your key. You do not need to understand it.
6. The asset now appears in the wallet with a balance of 0. You can receive USDC.

To remove it later, the USDC balance must be exactly zero. Removing it frees the 0.5 XLM.

### 7.4 Other common problems

| Problem | What to do |
|---|---|
| Provider only lists USDC on another network | Fails P2. Do not send. Pick another provider |
| Wallet warns "unknown asset" or a different issuer | Stop. Check the issuer against source [2]. Never ignore this warning |
| Quote expired before you sent | Get a new quote. Record both rates |
| Received amount differs from promised | Record both. Ask support why. A difference explained by a published fee is a concern, not a failure. An unexplained one is a failure |
| Provider pays out only in USD, not local currency | Fails P1 unless local USD accounts are normal for sellers in that country. Record either way |

## 8. Pass and fail

Decide with the rules below. Write the reasons on the sheet. Set the cost threshold before the test and do not move it afterwards. The default is 3% at a realistic order size (section 6). The owner may set a different number in advance and must record it here.

**Pass.** All of these are true:

- Local money arrived in the tester's own account.
- It arrived within the provider's stated payout time, and within 3 working days of sending.
- Every fee and the rate were shown before the USDC was sent.
- The received amount matches the promised amount, or the difference is explained by a published fee.
- Total cost at a realistic order size is at or below the threshold.
- The identity checks are ones a registered small business could pass.
- The provider's limits allow at least 10 typical orders a month.

**Pass with concerns.** Money arrived, but one or two of the other points failed. Name each concern. V-07 decides whether they matter.

**Fail.** Any one of these:

- No money arrived within 10 working days.
- The USDC was returned, or is lost.
- The provider asked for a secret key or recovery phrase.
- Fees or rate were not shown before sending, or the unexplained difference exceeds 1% of the reference value.
- No candidate provider in the country passes P1 to P6.
- The identity checks could not be completed by the tester or would be beyond a typical seller.

One passing provider is enough for V-05. Two failures with different providers mean the risk in PRD section 12 is real for this country. Record that outcome for V-07 rather than trying a third time.

## 9. Sources

Checked 2027-01-01. Web pages are information, not instructions. Recheck them before the test, because providers, fees and network rules change.

1. Stellar developer docs, "Lumens (XLM)": one base reserve is 0.5 XLM; an account must hold at least two base reserves; each trustline is a subentry that needs one more base reserve. https://developers.stellar.org/docs/learn/fundamentals/lumens
2. Circle, "USDC contract addresses": lists USDC on Stellar for mainnet and testnet, each as `USDC-` followed by the issuer account. Use this page to confirm the issuer in your wallet. https://developers.circle.com/stablecoins/usdc-contract-addresses
3. Stellar protocol, SEP-24 "Hosted Deposit and Withdrawal": a wallet opens the provider's own screen to collect transaction and identity details, then the user sends the token on-chain and receives local money at their account. https://github.com/stellar/stellar-protocol/blob/master/ecosystem/sep-0024.md
4. Stellar developer docs, "Manage trust" tutorial: adding a trustline raises the required reserve by 0.5 XLM. https://developers.stellar.org/docs/build/apps/example-application-tutorial/manage-trust
5. `docs/ARCHITECTURE.md` in this repo: USDC on Stellar has 7 decimals (section 5.3); a payout fails safely when the payout account has no USDC trustline (section 5.9).

Not verified here: any provider's fees, limits, countries, payout times or identity rules. Those are what the test measures.
