# TASK-003 — EMD, PBG, payment and RA rules (Phase 1)

**Status:** approved and built on 23 December 2026. Waiting for the owner's review. See `docs/reports/securities-payment-ra-2026-12-23.md`.

**Goal:** the engine works out EMD and PBG for any purchase, checks payment terms and RA choices, and shows the dated source for each. The department chooses the percentage; the engine shows the allowed range.

**Not in this task:** clause wording, Word comments, reading these values out of a draft RFP, bidder exemption checks on submitted bids, works contracts.

## Rules proposed

All rows start as **not verified**. The owner verifies them against the official document. Figures were read from the Sandarbh copies on 23 December 2026. Page means the PDF page.

Short names: **GTC** = GeM GTC 4.0, version 1.26, 6 November 2025. **GFR** = GFR 2017, updated to 31 January 2026. **UP 2024** = UP GeM order 57/18-2-2024-97, 26 November 2024. **UP 2025** = its amendment 03/2025/275, 11 March 2025.

### EMD

| Rule | Value | Source | Applies to |
|---|---|---|---|
| No EMD for small bids | Estimated value below Rs. 5 lakh | GTC para 4(xiii)(m), p. 18 | GeM |
| Allowed range | 0.5% to 5%; GeM recommends 1% | GTC p. 18 | GeM |
| Allowed range | Ordinarily 2% to 5% | GFR Rule 170(i), p. 42 | Central, outside GeM |
| Usual rate | 1%. Any other rate from 0.5% to 5% needs approval of the competent level | UP 2024 para 43, p. 13 | UP on GeM |
| Validity | 45 days beyond bid validity | GTC p. 18; GFR Rule 170(i), p. 42 | GeM; central |
| No EMD from exempt sellers, even through ATC | State buyers may ask MSEs for EMD if the ATC says so | GTC p. 18 and 19 | GeM |

### PBG

| Rule | Value | Source | Applies to |
|---|---|---|---|
| None for direct purchase and L1 purchase | GFR Rule 149 (i) and (ii) | GTC para 7(i), p. 25 | GeM |
| Allowed range | Up to 5%; GTC itself notes GFR's 3% to 5% | GTC para 7(ii), p. 25 | GeM |
| Allowed range | 3% to 5% for goods and services | GFR Rule 171(i), p. 42 | Central |
| Threshold and range | Orders above Rs. 5 lakh; 3% to 5%; no category is exempt | UP 2024 para 44, p. 13 | UP on GeM |
| Validity | 2 months (GTC) or 60 days (GFR) after all obligations, including warranty | GTC p. 25; GFR Rule 171(ii), p. 43 | GeM; central |
| Submission | Within 15 days of award | GTC p. 25 | GeM |

### Payment

| Rule | Value | Source | Applies to |
|---|---|---|---|
| Goods | 100% within 10 days of CRAC and online bill, unless the ATC says otherwise | GTC para 12, p. 30 | GeM |
| Services | Monthly bills, within 10 days of SDAC and online bill, unless the ATC says otherwise | GTC para 12, p. 30 | GeM |
| Advance, private firm | Up to 30% of contract value | GFR Rule 172(1), p. 43 | Central |
| Advance, government agency or PSU | Up to 40% | GFR Rule 172(1), p. 43 | Central |
| Advance, maintenance contract | Up to six months' payment | GFR Rule 172(1), p. 43 | Central |
| Any advance | Needs a bank guarantee or similar safeguard | GFR Rule 172(1), p. 43 | Central |
| Milestones | Must add up to 100% | Arithmetic check, no citation | All |

### RA

| Rule | Value | Source | Applies to |
|---|---|---|---|
| RA is suitable only if | Detailed specification, competitive market, and criteria that can be put in money terms | GFR Rule 167(ii), p. 41 | Central |
| Bid to RA is required | Purchases above Rs. 10 lakh, unless the competent level approves an exemption | UP 2025, revised para 7, p. 1 | UP on GeM |
| 50% rule | Lowest-priced half of the qualified bidders, rounded up. With 2 or 3, all go to RA | GTC para 4(xiii)(u), p. 21 | GeM |
| H1 rule | All except the highest bidder. With 2 or 3, all go to RA | GTC p. 21 and 22 | GeM |
| Exceptions | Split quantity, single OEM left, MSE within 15%, MII within 20% | GTC p. 21 and 22 | GeM |

## Traps found while drafting

1. **GTC version.** Sandarbh has 1.26. TASK-001 found 1.29, dated 25 March 2026. Every GTC row must be checked again on 1.29 before it is verified.
2. **Expired 3% PBG order.** The finance ministry's cut to 3% was extended only to 31 March 2023 (the scan is unclear, so check the date). The UP order of 31 May 2021 rests on it. Load both as expired, so nobody uses 3% as a cap by mistake.
3. **EMD example in the spec.** It shows "GFR 2017 Rule 170; options 2-5%". On GeM the range is 0.5% to 5%. The engine must cite the rule that fits the route.
4. **At exactly Rs. 5 lakh** the GTC says nothing: it covers "less than" and "more than". Show an advisory.
5. **UP Hindi text** is badly extracted. Check the UP rows on the PDF.
6. **RA for UP.** Quality-based selection may not suit RA. The UP rule still asks for approval to skip it.

## What real bids do

From GeM Intelligence, read-only, 23 December 2026. This is common practice, not a rule, and must never be shown as one.

| Measure | Result |
|---|---|
| EMD, 1,759 bids with an EMD and a stated value | 1,073 at about 2% to 5%; 686 lower; none above 5% |
| PBG, 6,952 bids with a percentage | 6,662 at 3% to 5%; 290 lower; none above 5% |
| Bid to RA, 19,796 bids that say yes or no | 6,362 yes (32%) |

## Steps

Tests come first in each step. Commit and push after each.

1. **Rule table.** Add `data/terms.json`. Each row has: id, topic, value or range, who it applies to, effective from, effective to, source document, para, page, and `verified` (false). Loading fails on a missing date, source or page. A row counts only on dates within its period.
2. **Project choices.** Add buyer rule set (central, or a state), route (on GeM or not; direct, L1 or bid), bid date, bid validity, and the chosen EMD, PBG, payment and RA options. State rules are data, so another state needs no code change.
3. **EMD and PBG.** Work out the amount, range and validity. There is no default percentage: until one is chosen it shows as "to be set", with the range and any recommended rate.
4. **Checks.** Outside the range; EMD or PBG where none is due; UP rate without approval; advance above its limit or without a guarantee; milestones not adding up to 100%; RA missing, or chosen where it does not suit.
5. **RA helper.** Give the number of bidders that go to RA from the number qualified, for both rules. List the exceptions as notes.
6. **Unverified rows.** They are used only with a clear "not verified" mark, and no citation is shown for them. Only the owner sets `verified` to true.
7. **Report** in `docs/reports/`, then stop for review.

## Tests that must pass

| Input | Expected |
|---|---|
| Rs. 32 Cr, EMD 2% | Rs. 64 lakh |
| Rs. 4 lakh on GeM, EMD chosen | Warning: no EMD below Rs. 5 lakh |
| Rs. 1 Cr on GeM, EMD 0.5% / 5% / 6% | Fine / fine / warning |
| Rs. 1 Cr, central, outside GeM, EMD 1% | Warning: ordinarily 2% to 5% |
| UP on GeM, EMD 2%, no approval recorded | Warning: approval needed |
| PBG 3% / 5% / 10% | Fine / fine / warning |
| Bid dated after the 3% order expired | The 3% order is not used |
| Advance of 35%: private firm / PSU | Warning / fine |
| Milestones 40 + 40 + 10 | Warning: adds up to 90% |
| UP on GeM, Rs. 12 lakh, no RA, no approval | Warning |
| 7 bidders qualified: 50% rule / H1 rule | 4 / 6 go to RA |
| 3 bidders qualified, either rule | 3 go to RA |
| Another state added only in test data | Works with no code change |

All 32 present tests must still pass.

## Done when

- `cargo test` and `cargo clippy` pass on the Mac, and on Windows if a machine is available.
- No limit or percentage is written in the code.
- The owner has the list of rows to verify, with document and page.

## Decisions for the owner

1. **Which rule sets first?** Suggested: central and UP.
2. **EMD and PBG percentage.** Suggested: no default, as with OEM turnover.
3. **GTC 1.29.** Please supply the official PDF, or approve downloading it from GeM.
4. **Unverified rows.** Suggested: show the figure marked "not verified", with no citation.
