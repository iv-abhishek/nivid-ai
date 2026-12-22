# EMD, PBG, payment and RA rules, 23 December 2026 (TASK-003)

The engine now works out EMD and PBG, checks payment terms and RA choices, and counts who goes to RA. All 71 tests pass on the Mac and `cargo clippy` gives no warnings. It has not been tested on Windows.

**None of the 28 rules is verified yet.** Until the owner verifies a rule, its results say "not verified" and show no citation.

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
| Earlier files | 38 | Unchanged results |

Every case in the task's test table is covered. Eight mistakes were also put into a separate copy, one at a time. The tests caught seven at first. The eighth, showing the looser of two ranges, was missed, so a test was added and it is now caught.

## 3. Rules for the owner to verify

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

## 4. Known limits

| Case | Result |
| --- | --- |
| UP purchases outside GeM | No rules yet for EMD, PBG, payment or RA. The UP Procurement Manual 2016 would be the source |
| Advance payment in UP | No rule yet. The limits loaded are central |
| Bids dated before a rule's "from" date | The rule is not used, even if an older edition said the same. For GTC rules that means bids before 25 March 2026 |
| PBG amount | Worked out on the estimated value. The final base is the contract value |
| EMD exactly at Rs. 5 lakh estimated value | The GTC does not cover it, so an advisory asks the department to confirm |
| RA exceptions (split quantity, single OEM, MSE, MII) | Listed as notes, not worked out |
| Works contracts | Not covered |
| Values inside a draft RFP | Not read from the text. They come from the project file |

## 5. Questions for the owner

1. **Spec example.** The spec shows "GFR 2017 Rule 170; options 2-5%" for EMD. On GeM the range is 0.5% to 5%. Should the example say it is for a bid outside GeM?
2. **UP outside GeM.** Should the UP Procurement Manual 2016 rules be added next?
