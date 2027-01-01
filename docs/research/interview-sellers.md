# Seller interview guide

| | |
|---|---|
| Status | Draft v1 |
| Date | 2027-01-01 |
| Roadmap | V-01 (this guide), V-03 (five seller interviews use it) |
| Tests | PRD section 13 decisions 3 and 4, PRD section 14 "Why would a seller accept this?" |
| Related | `docs/PRD.md` DEL-6 and DIS-1 to DIS-4, `docs/ARCHITECTURE.md` sections 6.2, 6.4 and 6.5 |

## 1. Why we are asking

Proviso asks a seller to accept three things: a wallet, payment in USDC, and an arbiter instead of a court or a phone call. In return the seller gets one thing: they can see, on a public blockchain, that the buyer's money is set aside for their order before they do any work.

If sellers do not value that visible reserve, the main reason to use a blockchain disappears. These interviews find out. They do not sell anything.

The answers feed the continue, change or stop decision in V-07.

## 2. Who to interview

Suppliers who sell goods or services to NGOs, grant-funded organizations or similar buyers. Five interviews are planned (V-03). Aim for a mix:

- at least one seller with no bank account
- at least one seller who asks for a deposit before starting
- at least one seller who has used a crypto wallet, and at least one who has not
- different sizes, from one person to a company with staff
- different things sold, such as goods, transport, printing or services

## 3. Rules for the interviewer

- **Do not pitch.** Read the two explanations in sections 6 and 9 as written. Do not add benefits, promises or features.
- **Ask about the past, not the future.** What a person did tells you more than what they say they would do.
- **Do not suggest answers.** Every question below was checked against section 12. If you add a question, check it the same way.
- **Let silence work.** Count to five before you rephrase.
- **Probe with neutral words only:** "Tell me more." "What happened next?" "Can you give an example?" "Why?"
- **Do not correct the seller's beliefs** about crypto or about the tool during the interview. Note them.
- **Do not promise any feature.** If asked "can it do X?", say "I will note that" and move on.
- **Keep to time.** Section 9 (the silence rule) and section 10 (the trade-off) matter most. Cut section 5 or 8 short if needed, never 9 or 10.

## 4. Privacy and recording

This guide must not collect personal data, and the repository must never hold any.

- Do not record audio or video.
- Do not write down the seller's name, company name, phone number, email, address, wallet address, staff names or the names of their buyers.
- Give each interview a code such as `S-01`. Write only the code on the note sheet.
- Record the country, because the cash-out check (V-05) is per country. Do not record the town.
- If a name slips into your notes, remove it before saving the sheet.
- Keep any follow-up contact details outside this repository and outside the note sheet.
- Take notes on paper or in a plain text file, in the format in section 13.

## 5. Timing

| Minutes | Section | Topic |
|---|---|---|
| 0 to 2 | 6 | Opening |
| 2 to 7 | 7 | How they sell and get paid today, including late payment |
| 7 to 10 | 8 | Knowing whether a buyer can pay, then the reserve idea |
| 10 to 13 | 9a | Wallets and USDC |
| 13 to 16 | 9b | Turning USDC into money they can use |
| 16 to 21 | 10 | Disputes and the silent-receiver rule |
| 21 to 24 | 11 | Is the reserve worth the trouble of a wallet? |
| 24 to 25 | 11 | Close |

Branch questions for sellers with no bank account and sellers who want a deposit first are inside sections 7, 9b and 11. Use them only when they apply.

## 6. Opening (2 minutes)

Read aloud:

> Thank you for your time. We are studying how suppliers get paid by NGOs and similar buyers. Later I will describe a payment idea we are thinking about and ask what you make of it. We are not selling anything today. There are no right answers. I will take notes but I will not write down your name, your company or anyone else's name, and I am not recording. You can skip any question or stop at any time. It takes about 25 minutes. Is that all right?

Wait for a clear yes. Then ask, to fill the note sheet:

- Q1. What do you sell, and to whom?
- Q2. How many people work in your business, counting you?
- Q3. In which country do you sell?

## 7. How you sell and get paid today (5 minutes)

Covers late payment, payment channels, deposits.

- Q4. Tell me about the last order you delivered to an NGO or a similar buyer. What was it, and how was it agreed?
- Q5. Walk me through what happened between delivery and payment on that order.
- Q6. How long did payment take, compared with what was agreed?
- Q7. When a payment arrives later than agreed, what do you do?
- Q8. What has late payment cost you, if anything?
- Q9. How do you usually receive money from buyers?
- Q10. Before you start work on an order, what do you ask the buyer for?

**Branch: no bank account.** Use if Q9 shows the seller does not receive money by bank.

- Q11. Where does the money go when a buyer pays you?
- Q12. What happens when a buyer can only pay by bank transfer?
- Q13. Who else handles money for you, if anyone?

**Branch: deposit first.** Use if Q10 shows the seller asks for money before starting.

- Q14. What does the deposit cover for you?
- Q15. Tell me about a time you started an order without a deposit. What made you agree?
- Q16. If that has never happened, what happened the last time a buyer refused to pay a deposit?

Note for the interviewer: the idea in section 8 has no deposit. Do not say so yet. Section 11 returns to it.

## 8. Knowing whether a buyer can pay (3 minutes)

- Q17. Before you agree to supply, how do you judge whether a buyer will pay?
- Q18. Tell me about a time you were wrong about that.
- Q19. What, if anything, has a buyer ever shown you to prove they have the money?

Then read aloud. Do not add to it.

> Here is the idea we are testing. The buyer keeps money for its budget in an account on a public blockchain, in a digital dollar called USDC. When an order for you is approved, the money for that order is set aside inside that account. It cannot be spent on anything else while the order is open. You can check this yourself on the blockchain before you agree to supply. You do not need to trust the buyer or us to see it. When the buyer's receiver accepts your delivery, you are paid from that set-aside money in the same step. If they accept 8 of 10 items, you are paid for 8 right away. Whatever is not paid goes back to the buyer's budget when the order closes. To be paid this way you need a wallet that can hold USDC. There is no deposit. The set-aside money is the only guarantee.

- Q20. In your own words, what did I just describe?
- Q21. What is your first reaction?
- Q22. How would you decide whether to trust what you saw on the blockchain?

If the seller asks how they would check: say that it would be a page that reads the blockchain record directly, and that the record shows the amount, the order and the payout account, but no names or item descriptions. Do not say more.

## 9. Wallets, USDC and local money (6 minutes)

### 9a. Wallets and USDC (3 minutes)

- Q23. What do you know about digital currencies or stablecoins such as USDC?
- Q24. Have you or anyone in your business used a crypto wallet? Tell me about it.
- Q25. Who in your business would be responsible for a wallet and its keys?

Read aloud:

> Three facts about this kind of wallet. If the keys are lost, nobody can recover them, not us and not the buyer. Once a payment is sent, it cannot be reversed. The amounts and the wallet addresses are public, though names are not.

- Q26. What goes through your mind when you hear that?

### 9b. Turning USDC into money you can use (3 minutes)

- Q27. If a buyer paid you in USDC tomorrow, what would you do with it?
- Q28. Do you know a way to change USDC into local money where you are? Describe it.
- Q29. As far as you know, what would that cost you in fees and in time?
- Q30. Which of your own costs could you pay directly in USDC, if any?

**Branch: no bank account.**

- Q31. How would you move money from a wallet to cash or to mobile money?
- Q32. Who would you ask for help with that, if anyone?

## 10. Disputes and the silent-receiver rule (5 minutes)

- Q33. Tell me about the last time a buyer disagreed with what you delivered. How was it settled?
- Q34. When a buyer does not respond after delivery, what do you do?

Read aloud. This text must match `docs/PRD.md` DEL-6 and `docs/ARCHITECTURE.md` sections 6.4 and 6.5. Do not change it.

> After you deliver, the buyer's receiver has a fixed number of days to check the goods. Call it the inspection window. If the receiver says nothing in that time, nothing happens by itself. Silence never pays you, and silence never takes the money away. Instead, you can escalate. That means you send the delivery to the arbiter, a person or organization named on the order before it started. The arbiter looks at each item line and decides how many are accepted. You are paid for what the arbiter accepts, from the set-aside money, and not more than you claimed. The arbiter cannot send the money anywhere except to you or back to the buyer's budget. The same route applies if the receiver accepts only some items and you disagree. You have a fixed number of days to contest, and the arbiter decides.
>
> There is one hard limit. If the arbiter also goes silent, there are three ways out. The buyer can propose a new arbiter, and you accept or refuse. The buyer can pay part or all of the disputed items, and you can drop the rest. Or you can drop the dispute, or close the order and take what was already accepted. If the arbiter is silent and neither side agrees to any of these, the disputed money stays locked. There is no timer that decides it. That is on purpose. A timer that favored the buyer would reward picking a fake arbiter. A timer that favored you would pay for goods nobody confirmed.

- Q35. In your own words, what happens if the receiver goes silent?
- Q36. How does that compare with what happens to you today?
- Q37. What is your reaction to the rule that silence never pays?
- Q38. Who would you accept as the arbiter for an order like your last one?
- Q39. What is your reaction to the limit where disputed money can stay locked?

Check Q35 before moving on. If the seller thinks silence pays them, or that the money comes back to the buyer by itself, reread the first paragraph once. Record on the note sheet that a reread was needed.

## 11. Is the reserve worth the trouble? (4 minutes)

- Q40. Think about your last order to an NGO. Knowing what you have heard today, what would you have done differently, if anything?
- Q41. Compare the two. One: being paid the way you are today. Two: being paid from money you can see set aside, through a wallet you must set up and USDC you must convert. Describe how each one looks from your side.
- Q42. Which would you choose for your next order like that, and why?
- Q43. How would you decide whether to set up a wallet for an order like that?
- Q44. What, if anything, would stop you?

**Branch: deposit first.** Use if the seller asked for a deposit in section 7.

- Q45. This idea has no deposit. The buyer cannot pay anything before delivery. How does that change your answer to Q42?
- Q46. What, if anything, would let you start without a deposit?

Close:

- Q47. Of everything we talked about, what matters most to you?
- Q48. What did I not ask that I should have?

Read aloud:

> Thank you. I have not written down anything that identifies you. If you want to hear what we learn, tell me now and I will keep your details separately, outside our notes.

## 12. Leading-question audit

Every question above was checked against these rules on 2027-01-01.

| Rule | What it blocks |
|---|---|
| No suggested answer | "Is late payment a problem for you?" suggests yes |
| No hidden assumption | "How much has late payment cost you?" assumes a cost. Q8 adds "if anything" |
| No loaded words | "trouble", "benefit", "safer", "easier" are not used in any question |
| No hypothetical purchase | "Would you use this?" invites a polite yes. Q42 asks for a choice between two described options, both stated in full |
| Ask about the past first | Sections 7, 8 and 10 ask what happened before the idea is described |
| Check understanding before reaction | Q20 and Q35 ask the seller to restate the idea before Q21 and Q37 ask for a reaction |
| Read-aloud texts are fixed | Sections 8, 9a and 10 are read as written, so every seller hears the same description |

Rejected wordings, kept as examples for anyone adding questions:

| Rejected | Why | Used instead |
|---|---|---|
| "Would a visible reserve make you more willing to supply?" | Names the answer | Q41 and Q42 |
| "What would you want to check before believing it?" | Assumes disbelief | Q22 |
| "What would stop you?" | Assumes something would | Q44 |
| "Do you struggle to cash out crypto?" | Loaded, assumes struggle | Q28 and Q29 |
| "Isn't it fair that silence never pays?" | Argues for the rule | Q37 |

## 13. Note sheet

One page per interview. Fill it during or right after the interview. Circle or type one code per coded field. Use `NOT ASKED` when a section was cut. Never write a name.

```
SELLER INTERVIEW NOTE SHEET                      Interview code: S-__   Date: ____-__-__

Format:            IN PERSON / PHONE / VIDEO
Country:           ______________
Sells:             GOODS / SERVICES / BOTH
Size (people):     1 / 2-5 / 6-20 / 21+
Sells to NGOs:     NOW / IN THE PAST / NEVER

--- Today (section 7) ---
Payment channel:   BANK / CASH / MOBILE MONEY / OTHER: ________
Bank account:      YES / NO / UNKNOWN
Late payment:      NEVER / SOMETIMES / OFTEN / UNKNOWN
Typical delay past agreed date (days): ____
Asks for deposit:  ALWAYS / SOMETIMES / NEVER / UNKNOWN
What the deposit covers (Q14): ________________________________________________

--- Proof the buyer can pay (section 8) ---
How they judge a buyer today (Q17): ____________________________________________
Restated the reserve idea correctly (Q20):  YES / PARTLY / NO
First reaction (Q21):  POSITIVE / MIXED / NEGATIVE / UNCLEAR
What they would check (Q22): __________________________________________________

--- Wallets and cash-out (section 9) ---
Wallet experience: NONE / HEARD OF / USED ONCE / USES NOW
Reaction to lost keys, no reversal, public amounts (Q26): ACCEPT / CONDITIONS / REJECT / UNCLEAR
Knows a cash-out path (Q28):  YES / NO / UNSURE
Cash-out cost they expect (Q29): fees ________ time ________
Can spend USDC directly on (Q30): _____________________________________________

--- Disputes (section 10) ---
Restated the silence rule correctly (Q35):  YES / PARTLY / NO   Reread needed: YES / NO
Reaction to "silence never pays" (Q37):  ACCEPT / CONDITIONS / REJECT / UNCLEAR
Arbiter they would accept (Q38):  AN ORGANIZATION / A PERSON / NONE NAMED
Reaction to locked money limit (Q39):  ACCEPT / CONDITIONS / REJECT / UNCLEAR
Conditions, if any: ___________________________________________________________

--- The trade-off (section 11) ---
RESERVE WORTH THE WALLET (Q41 to Q44):  YES / NO / DEPENDS / NOT ASKED
  Record only what the seller chose in Q42. Do not infer.
  Condition if DEPENDS: ________________________________________________________
  Evidence, paraphrased, no names: ______________________________________________
  ______________________________________________________________________________
Deposit-first seller, answer with no deposit (Q45):  START / NOT START / DEPENDS / NOT APPLICABLE
What would let them start without a deposit (Q46): ____________________________

--- Summary ---
What matters most to them (Q47): _______________________________________________
Biggest surprise for the interviewer: ___________________________________________
Question they said we missed (Q48): ____________________________________________
Sections cut for time: ________   Interviewer confidence in the coding: HIGH / MEDIUM / LOW
```

How the codes are used:

- `RESERVE WORTH THE WALLET` is the field V-03 and V-07 count. `YES` means the seller chose option two in Q42. `NO` means option one. `DEPENDS` means they named a condition. Write the condition.
- The two `ACCEPT / CONDITIONS / REJECT` fields in section 10 answer PRD decision 3.
- `Knows a cash-out path` feeds V-05, the cash-out test.
- `Arbiter they would accept` feeds V-06, finding an arbiter.

## 14. Practice run notes

Do one practice run before the first real interview. Its purpose is to test the guide, not the seller.

How to do it:

1. Ask one person to play a seller. Someone who has sold anything to an organization is best. Anyone will do.
2. Tell them to answer as themselves, not to make the guide look good.
3. Run all of sections 6 to 11 out loud with a timer. Do not skip the read-aloud texts.
4. Fill the note sheet in section 13 with the code `P-01`. Write no names, no company and no town. The country may be left blank for a practice run.
5. Right after, fill the fields below. Keep the filled sheet and these fields together as `P-01`.
6. Fix the guide before the first real interview. Record each change here.
7. A practice sheet is never counted in V-03.

Record without names:

```
PRACTICE RUN                                     Code: P-01   Date: ____-__-__

Role-player background (no name): ______________________________________________
Format:                           IN PERSON / PHONE / VIDEO

Time taken per section (minutes):
  6 Opening ____   7 Today ____   8 Buyer can pay ____   9a Wallets ____
  9b Cash-out ____   10 Disputes ____   11 Trade-off and close ____   Total ____

Read-aloud texts:
  Reserve idea (section 8) restated correctly on first hearing:  YES / PARTLY / NO
  Silence rule (section 10) restated correctly on first hearing: YES / PARTLY / NO
  Words the role-player did not understand: ____________________________________

Questions that confused the role-player (numbers): ______________________________
Questions where the interviewer heard themselves suggest an answer (numbers): ____
Questions that got only yes or no (numbers): ___________________________________
Branches used:  NO BANK ACCOUNT: YES / NO     DEPOSIT FIRST: YES / NO

Note sheet:
  Fields that were hard to code: ________________________________________________
  RESERVE WORTH THE WALLET coded as: YES / NO / DEPENDS / NOT ASKED
  Was that code clear from Q42 alone:  YES / NO

Changes made to the guide after this run:
  1. ____________________________________________________________________________
  2. ____________________________________________________________________________
  3. ____________________________________________________________________________

Ready for real interviews:  YES / NO, because: _________________________________
```

## 15. After the interviews

- Five filled note sheets, coded `S-01` to `S-05`, with no personal data, are the evidence for V-03.
- Count the `RESERVE WORTH THE WALLET` field. Count the two reaction fields in section 10. Report both counts in V-07 next to the buyer results from V-02.
- If most sellers code `NO`, or reject the locked-money limit, say so plainly in V-07. PRD section 14 says the product is weak in that case.
- If a seller names a cash-out path or an arbiter, pass it to V-05 or V-06 without the seller's identity.
