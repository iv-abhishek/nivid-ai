# EMD, PBG, payment and RA rules, 23 December 2026 (TASK-003)

The engine now works out EMD and PBG, checks payment terms and RA choices, and counts who goes to RA. All 81 tests pass on the Mac and `cargo clippy` gives no warnings. It has not been tested on Windows.

**None of the 44 rules is verified yet.** 28 are binding and 16 are advisory (section 4). Until the owner verifies a rule, its results say "not verified" and show no citation.

## 1. What it does

- **Rule table:** `data/terms.json` holds every limit, with its dates, document, para and page. The engine code holds none. It only knows that percentages add up to 100, and allows 0.01% for rounded milestones.
- **Dates:** only rules in force on the bid date are used.
- **Buyer and route:** central or UP; on GeM or outside; direct, L1, Push Button or bid. Another state is added as data, with no code change. A test proves this.
- **EMD and PBG:** there is no default percentage. Until one is chosen it shows as "to be set", with the allowed range. If two rules apply, the stricter range is shown.
- **No rule found:** the engine says "Advisory – no specific rule" and does not guess.

Try it with a project file: `cargo run -- terms project.json --qualified 7`

```json
{"value_cr": 1.2, "quantity": 10, "terms": {
  "rule_set": "up", "channel": "gem", "method": "bid", "bid_date": "2026-12-23",
  "bid_validity_days": 90, "emd_pct": 2, "supply": "goods", "payment_days": 30,
  "milestones": [40, 40, 10], "ra_rule": "h1"}}
```

This gives an EMD of Rs. 2.40 lakh and four findings: the 2% EMD needs approval in UP, the payment time is longer than GeM's, the milestones add up to 90%, and RA is not decided.

## 2. Test results

| Test file | Tests | Covers |
| --- | --- | --- |
| `engine/tests/terms.rs` | 30 | Rule table, amounts, ranges, dates, every check, RA count, a new state |
| `engine/tests/cli.rs` | 3 | The real program: text output, JSON output, mistakes in the file |
| `engine/tests/strength.rs` | 10 | Binding and advisory rows, 29 pairs of rules on the same point |
| Earlier files | 38 | Unchanged results |

Every case in the task's test table is covered. Eight mistakes were also put into a separate copy, one at a time. The tests caught seven at first. The eighth, showing the looser of two ranges, was missed, so a test was added and it is now caught.

## 3. Binding rules for the owner to verify

Check each row on the official document, then change `verified` to `true` in `data/terms.json`. "From" is the date of the order, or of the edition read. 12 rows come from GTC 1.29, the current version. 6 rows come from UP orders whose text was badly extracted or scanned.

**GTC 1.29.** The official PDF was downloaded from [GeM](https://assets-bg.gem.gov.in/resources/upload/shared_doc/gtc/new-GTC-on-1774431996.pdf) on 23 December 2026, after the owner approved it. GeM lists it as the current version. It has 57 pages and is dated 25 March 2026 (SHA-256 `6e1e97a8f9baf8f5a4b993ba3a422fc17d5ddd8ca193b92609b84678fae8edf8`). Its text was compared with version 1.26 word by word. For these 12 rules, every value and para number is the same and the pages have moved. The one change is in PBG-01: PBG is now also not taken for Push Button Procurement.

| Id | Rule | Applies to | From | Document | Para | Page | Check |
| --- | --- | --- | --- | --- | --- | --- | --- |
| EMD-01 | None below Rs. 5 lakh | Any buyer, on GeM | 2026-03-25 | GeM GTC 4.0, version 1.29 | 4(xiii)(m) | 20 |  |
| EMD-02 | 0.5% to 5%; 1% recommended | Any buyer, on GeM | 2026-03-25 | GeM GTC 4.0, version 1.29 | 4(xiii)(m) | 21 |  |
| EMD-03 | 2% to 5% | Central, outside GeM | 2026-01-31 | GFR 2017, updated to 31.01.2026 | Rule 170(i) | 42 |  |
| EMD-04 | 1%; any other rate needs approval | UP, on GeM | 2024-11-26 | UP GeM order 57/18-2-2024-97(L.U.)/2016 | 43 | 13 | Hindi text was badly extracted. Check on the PDF. |
| EMD-05 | 45 days beyond bid validity | Any buyer, on GeM | 2026-03-25 | GeM GTC 4.0, version 1.29 | 4(xiii)(m) | 21 |  |
| EMD-06 | 45 days beyond bid validity | Central, outside GeM | 2026-01-31 | GFR 2017, updated to 31.01.2026 | Rule 170(i) | 42 |  |
| EMD-07 | Do not ask exempt sellers for EMD, even through the ATC. State buyers may ask MSEs for EMD if the ATC says so. | Any buyer, on GeM | 2026-03-25 | GeM GTC 4.0, version 1.29 | 4(xiii)(m) | 22 |  |
| PBG-01 | None for direct purchase, L1 purchase or Push Button Procurement | Any buyer, on GeM | 2026-03-25 | GeM GTC 4.0, version 1.29 | 7(i) | 28 |  |
| PBG-02 | Up to 5% | Any buyer, on GeM | 2026-03-25 | GeM GTC 4.0, version 1.29 | 7(ii) | 28 |  |
| PBG-03 | 3% to 5% | Central | 2024-01-01 | GFR 2017, updated to 31.01.2026 | Rule 171(i) | 42 |  |
| PBG-04 | None up to Rs. 5 lakh | UP, on GeM | 2024-11-26 | UP GeM order 57/18-2-2024-97(L.U.)/2016 | 44 | 13 | Hindi text was badly extracted. Check on the PDF. |
| PBG-05 | 3% to 5% | UP, on GeM | 2024-11-26 | UP GeM order 57/18-2-2024-97(L.U.)/2016 | 44 | 13 | Hindi text was badly extracted. Check on the PDF. |
| PBG-06 | No category of seller is exempt from PBG. | UP, on GeM | 2024-11-26 | UP GeM order 57/18-2-2024-97(L.U.)/2016 | 44 | 13 | Hindi text was badly extracted. Check on the PDF. |
| PBG-07 | 2 months beyond all obligations | Any buyer, on GeM | 2026-03-25 | GeM GTC 4.0, version 1.29 | 7(ii) | 28 |  |
| PBG-08 | 60 days beyond all obligations | Central | 2026-01-31 | GFR 2017, updated to 31.01.2026 | Rule 171(ii) | 43 |  |
| PBG-09 | The seller submits the PBG within 15 days of award. | Any buyer, on GeM | 2026-03-25 | GeM GTC 4.0, version 1.29 | 7(ii) | 28 |  |
| PBG-10 | 3%; a higher rate needs approval | Central | 2020-11-12 to 2023-03-31 | DoE OM F.9/4/2020-PPD, extended by OM of 30.12.2021 | 3 and 6 | 2 | Expired. The scan is unclear: check the start and end dates, and the page. |
| PBG-11 | 3%; a higher rate needs approval | UP, on GeM | 2021-05-31 to 2023-03-31 | UP MSME order on EMD and performance security | 3 | 2 | Rests on the DoE order, so it is treated as ending with it. Check the order number and dates. |
| PAY-01 | Within 10 days (goods) | Any buyer, on GeM | 2026-03-25 | GeM GTC 4.0, version 1.29 | 12(A)(i) | 32 |  |
| PAY-02 | Within 10 days (services) | Any buyer, on GeM | 2026-03-25 | GeM GTC 4.0, version 1.29 | 12(A)(ii) | 33 |  |
| PAY-03 | Up to 30% (private) | Central | 2026-01-31 | GFR 2017, updated to 31.01.2026 | Rule 172(1)(a) | 43 |  |
| PAY-04 | Up to 40% (government) | Central | 2026-01-31 | GFR 2017, updated to 31.01.2026 | Rule 172(1)(b) | 43 |  |
| PAY-05 | Up to 6 months' payment (maintenance) | Central | 2026-01-31 | GFR 2017, updated to 31.01.2026 | Rule 172(1)(c) | 43 |  |
| PAY-06 | An advance needs a bank guarantee or similar safeguard. | Central | 2026-01-31 | GFR 2017, updated to 31.01.2026 | Rule 172(1) | 43 |  |
| RA-01 | RA needs a detailed description of what is bought; a competitive market of qualified bidders; criteria that can be measured in money | Central | 2026-01-31 | GFR 2017, updated to 31.01.2026 | Rule 167(ii) | 41 |  |
| RA-02 | Above Rs. 10 lakh, unless exempted | UP, on GeM | 2025-03-11 | UP GeM order 03/2025/275/18-2-2025-97(L.U.)/2016 | revised para 7 | 1 | Hindi text was badly extracted. Check on the PDF. |
| RA-03 | Lowest-priced half; all if 3 or fewer | Any buyer, on GeM | 2026-03-25 | GeM GTC 4.0, version 1.29 | 4(xiii)(u)(1) | 23 |  |
| RA-04 | All but the highest; all if 3 or fewer | Any buyer, on GeM | 2026-03-25 | GeM GTC 4.0, version 1.29 | 4(xiii)(u)(2) | 24 |  |

## 4. Obsolete and guidance documents

The owner decided on 23 December 2026 that the UP Procurement Manual (Goods) 2016 is obsolete. It is kept only to suggest good practice.

- **Two new fields** on every row of `data/terms.json` and `data/rules.json`: `strength` (binding or advisory) and `source_status` (in_force or obsolete). Loading fails if either is missing, or if an obsolete document is marked binding.
- **Suggestions only.** An advisory row gives a comment of severity "suggestion", with this label: "Suggestion – based on UP Procurement Manual 2016 (obsolete), for guidance only. Not a binding rule." It never warns, never blocks the publish copy, and never sets a figure, a range or the RA count.
- **A binding rule always wins.** An advisory row is hidden if following it could break a binding row on the same point. If the two cannot be compared, it is hidden too. Notes are free text, so they are hidden whenever a binding row covers that topic.
- **Any document.** The code names no document. Another obsolete or guidance document needs only data.
- **"Advisory – no specific rule" stays.** Where only an advisory row exists, the engine still says no rule applies, and adds the suggestion.

These 16 rows apply to UP buyers, outside GeM, for goods. All are not verified, so no para or page is shown to the user.

| Id | Suggestion | Para | Page |
| --- | --- | --- | --- |
| EMD-08 | EMD ordinarily from Rs. 1 lakh upwards | 9.2 | 106 |
| EMD-09 | EMD as a fixed amount: Rs. 1,500 up to Rs. 1 lakh, and Rs. 1,000 more for each further Rs. 1 lakh or part of it. | 9.2 and 9.3 | 106 |
| EMD-10 | Certified micro and small enterprises, registered co-operatives and government suppliers need not pay EMD. | 9.5 to 9.7 | 106 |
| EMD-11 | 45 days beyond bid validity | 9.9 | 108 |
| PBG-12 | PBG only above Rs. 1 lakh | 9.12 | 109 |
| PBG-13 | PBG of 5% of the contract value | 9.14 | 109 |
| PBG-14 | The seller submits the PBG within 15 days of award. | 9.15 | 109 |
| PBG-15 | 30 days beyond all obligations | 9.15 | 109 |
| PBG-16 | Government suppliers, and registered micro and small enterprises for goods they make, need not give PBG. | 9.16 to 9.19 | 109 |
| PAY-07 | Pay within 30 days of receipt | 11.22 | 153 |
| PAY-08 | Pay micro, small and medium enterprises within 15 days of receiving the goods. | 11.22, note | 153 |
| PAY-09 | Up to 30% (private) | 11.17(3)(a) | 150 |
| PAY-10 | Up to 40% (government) | 11.17(3)(b) | 150 |
| PAY-11 | Up to 6 months' payment (maintenance) | 11.17(3)(c) | 151 |
| PAY-12 | An advance is best covered by a bank guarantee or similar safeguard. | 11.18 | 151 |
| RA-05 | RA needs a detailed description of what is bought; a competitive market of qualified bidders; criteria that can be measured in money | 8.9, annexure para 1 | 98 |

Nine deliberate mistakes were tried in separate copies. Eight were caught at first. The ninth, an advisory row setting the RA count, was missed, so a test was added and it is now caught.

**Points to note**

- The 15 rules in `data/rules.json` are marked binding so that they work as before. They rest on the spec, not on a government document.
- PBG-10 and PBG-11, the expired 3% orders, are marked binding and in force, but their end date of 31 March 2023 keeps them out of later bids.
- **Sandarbh** lists this manual as a current source, with nothing to say it is obsolete. Its `docs/KNOWLEDGE_SOURCES.md` ranks it last among the procurement sources. Nothing in Sandarbh was changed. The owner will decide that separately.
- **Spec:** its comment format has only High, Medium and Advisory. "Suggestion" is new and is not in the spec yet.

## 5. Known limits

| Case | Result |
| --- | --- |
| UP purchases outside GeM | No binding rules for EMD, PBG, payment or RA. Suggestions only, for goods |
| Advance payment in UP | No rule yet. The limits loaded are central |
| Bids dated before a rule's "from" date | The rule is not used, even if an older edition said the same. For GTC rules that means bids before 25 March 2026 |
| PBG amount | Worked out on the estimated value. The final base is the contract value |
| EMD exactly at Rs. 5 lakh estimated value | The GTC does not cover it, so an advisory asks the department to confirm |
| RA exceptions (split quantity, single OEM, MSE, MII) | Listed as notes, not worked out |
| Works contracts | Not covered |
| Values inside a draft RFP | Not read from the text. They come from the project file |

## 6. Questions for the owner

1. **Spec example.** The spec shows "GFR 2017 Rule 170; options 2-5%" for EMD. On GeM the range is 0.5% to 5%. Should the example say it is for a bid outside GeM?
2. **"Suggestion" in the spec.** Should it be added to the comment format?
3. **UP Micro and Small Enterprises Purchase Policy 2020.** It is a separate order. Is it still in force, and is it binding? See `docs/tasks/TASK-004-up-outside-gem.md`.
