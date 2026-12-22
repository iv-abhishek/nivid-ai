# EMD, PBG, payment and RA rules, 23 December 2026 (TASK-003)

The engine now works out EMD and PBG, checks payment terms and RA choices, and counts who goes to RA. All 100 tests pass on the Mac and `cargo clippy` gives no warnings. It has not been tested on Windows.

**None of the 60 rules is verified yet.** 44 are binding (sections 3 and 5) and 16 are advisory (section 4). Which rule decides is in section 5. Until the owner verifies a rule, its results say "not verified" and show no citation.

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
| `engine/tests/precedence.rs` | 19 | The six levels, GeM's protected items, conflicts, adoption by a state |
| Earlier files | 38 | Unchanged results |

Every case in the task's test table is covered. Eight mistakes were also put into a separate copy, one at a time. The tests caught seven at first. The eighth, showing the looser of two ranges, was missed, so a test was added and it is now caught.

## 3. Binding rules for the owner to verify

Check each row on the official document, then change `verified` to `true` in `data/terms.json`. "From" is the date of the order, or of the edition read. 12 rows come from GTC 1.29, the current version. 6 rows come from UP orders whose text was badly extracted or scanned.

**GTC 1.29.** The official PDF was downloaded from [GeM](https://assets-bg.gem.gov.in/resources/upload/shared_doc/gtc/new-GTC-on-1774431996.pdf) on 23 December 2026, after the owner approved it. GeM lists it as the current version. It has 57 pages and is dated 25 March 2026 (SHA-256 `6e1e97a8f9baf8f5a4b993ba3a422fc17d5ddd8ca193b92609b84678fae8edf8`). Its text was compared with version 1.26 word by word. For these 12 rules, every value and para number is the same and the pages have moved. The one change is in PBG-01: PBG is now also not taken for Push Button Procurement.

| Id | Level | Rule | Applies to | From | Document | Para | Page | Check |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| EMD-01 | 1 | None below Rs. 5 lakh | Any buyer, on GeM | 2026-03-25 | GeM GTC 4.0, version 1.29 | 4(xiii)(m) | 20 |  |
| EMD-02 | 1 | 0.5% to 5%; 1% recommended | Any buyer, on GeM | 2026-03-25 | GeM GTC 4.0, version 1.29 | 4(xiii)(m) | 21 |  |
| EMD-03 | 2 | 2% to 5% | Outside GeM: central; guidance for UP | 2026-01-31 | GFR 2017, updated to 31.01.2026 | Rule 170(i) | 42 |  |
| EMD-04 | 4 | 1%; any other rate needs approval | UP, on GeM | 2024-11-26 | UP GeM order 57/18-2-2024-97(L.U.)/2016 | 43 | 13 | Hindi text was badly extracted. Check on the PDF. |
| EMD-05 | 1 | 45 days beyond bid validity | Any buyer, on GeM | 2026-03-25 | GeM GTC 4.0, version 1.29 | 4(xiii)(m) | 21 |  |
| EMD-06 | 2 | 45 days beyond bid validity | Outside GeM: central; guidance for UP | 2026-01-31 | GFR 2017, updated to 31.01.2026 | Rule 170(i) | 42 |  |
| EMD-07 | 1 | Do not ask exempt sellers for EMD, even through the ATC. State buyers may ask MSEs for EMD if the ATC says so. | Any buyer, on GeM | 2026-03-25 | GeM GTC 4.0, version 1.29 | 4(xiii)(m) | 22 |  |
| PBG-01 | 1 | None for direct purchase, L1 purchase or Push Button Procurement | Any buyer, on GeM | 2026-03-25 | GeM GTC 4.0, version 1.29 | 7(i) | 28 |  |
| PBG-02 | 1 | Up to 5% | Any buyer, on GeM | 2026-03-25 | GeM GTC 4.0, version 1.29 | 7(ii) | 28 |  |
| PBG-03 | 2 | 3% to 5% | Central; UP on GeM; guidance for UP outside GeM | 2024-01-01 | GFR 2017, updated to 31.01.2026 | Rule 171(i) | 42 |  |
| PBG-04 | 4 | None up to Rs. 5 lakh | UP, on GeM | 2024-11-26 | UP GeM order 57/18-2-2024-97(L.U.)/2016 | 44 | 13 | Hindi text was badly extracted. Check on the PDF. |
| PBG-05 | 4 | 3% to 5% | UP, on GeM | 2024-11-26 | UP GeM order 57/18-2-2024-97(L.U.)/2016 | 44 | 13 | Hindi text was badly extracted. Check on the PDF. |
| PBG-06 | 4 | No category of seller is exempt from PBG. | UP, on GeM | 2024-11-26 | UP GeM order 57/18-2-2024-97(L.U.)/2016 | 44 | 13 | Hindi text was badly extracted. Check on the PDF. |
| PBG-07 | 1 | 2 months beyond all obligations | Any buyer, on GeM | 2026-03-25 | GeM GTC 4.0, version 1.29 | 7(ii) | 28 |  |
| PBG-08 | 2 | 60 days beyond all obligations | Central; UP on GeM; guidance for UP outside GeM | 2026-01-31 | GFR 2017, updated to 31.01.2026 | Rule 171(ii) | 43 |  |
| PBG-09 | 1 | The seller submits the PBG within 15 days of award. | Any buyer, on GeM | 2026-03-25 | GeM GTC 4.0, version 1.29 | 7(ii) | 28 |  |
| PBG-10 | 2 | 3%; a higher rate needs approval | Central; UP on GeM; guidance for UP outside GeM | 2020-11-12 to 2023-03-31 | DoE OM F.9/4/2020-PPD, extended by OM of 30.12.2021 | 3 and 6 | 2 | Expired. The scan is unclear: check the start and end dates, and the page. |
| PBG-11 | 4 | 3%; a higher rate needs approval | UP, on GeM | 2021-05-31 to 2023-03-31 | UP MSME order on EMD and performance security | 3 | 2 | Rests on the DoE order, so it is treated as ending with it. Check the order number and dates. |
| PAY-01 | 1 | Within 10 days (goods) | Any buyer, on GeM | 2026-03-25 | GeM GTC 4.0, version 1.29 | 12(A)(i) | 32 |  |
| PAY-02 | 1 | Within 10 days (services) | Any buyer, on GeM | 2026-03-25 | GeM GTC 4.0, version 1.29 | 12(A)(ii) | 33 |  |
| PAY-03 | 2 | Up to 30% (private) | Central; UP on GeM; guidance for UP outside GeM | 2026-01-31 | GFR 2017, updated to 31.01.2026 | Rule 172(1)(a) | 43 |  |
| PAY-04 | 2 | Up to 40% (government) | Central; UP on GeM; guidance for UP outside GeM | 2026-01-31 | GFR 2017, updated to 31.01.2026 | Rule 172(1)(b) | 43 |  |
| PAY-05 | 2 | Up to 6 months' payment (maintenance) | Central; UP on GeM; guidance for UP outside GeM | 2026-01-31 | GFR 2017, updated to 31.01.2026 | Rule 172(1)(c) | 43 |  |
| PAY-06 | 2 | An advance needs a bank guarantee or similar safeguard. | Central; UP on GeM; guidance for UP outside GeM | 2026-01-31 | GFR 2017, updated to 31.01.2026 | Rule 172(1) | 43 |  |
| RA-01 | 2 | RA needs a detailed description of what is bought; a competitive market of qualified bidders; criteria that can be measured in money | Central; UP on GeM; guidance for UP outside GeM | 2026-01-31 | GFR 2017, updated to 31.01.2026 | Rule 167(ii) | 41 |  |
| RA-02 | 4 | Above Rs. 10 lakh, unless exempted | UP, on GeM | 2025-03-11 | UP GeM order 03/2025/275/18-2-2025-97(L.U.)/2016 | revised para 7 | 1 | Hindi text was badly extracted. Check on the PDF. |
| RA-03 | 1 | Lowest-priced half; all if 3 or fewer | Any buyer, on GeM | 2026-03-25 | GeM GTC 4.0, version 1.29 | 4(xiii)(u)(1) | 23 |  |
| RA-04 | 1 | All but the highest; all if 3 or fewer | Any buyer, on GeM | 2026-03-25 | GeM GTC 4.0, version 1.29 | 4(xiii)(u)(2) | 24 |  |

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
| EMD-10 | Micro and small enterprises need not pay EMD if they are certified in the State, for certified items, or registered with NSIC with a competency certificate. | 9.5, and 9.6 on page 107 | 106 |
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
- **Spec:** "Suggestion" was added to its comment format on 23 December 2026, after the owner approved it.

## 5. Which rule decides

The owner set this order on 23 December 2026. It is all data in `data/terms.json`. The code names no document, state or buyer.

| Level | What it holds | Rows loaded |
| --- | --- | --- |
| 0 | Law: Acts and court orders | None yet |
| 1 | GeM contract terms: ATC over STC over GTC. Only on GeM | 28 |
| 2 | GFR 2017 and central policy orders | 10 |
| 3 | Central manuals and CVC guidelines | None yet |
| 4 | State rules and orders | 6 (UP) |
| 5 | Advisory: obsolete or guidance only | 16 |

- **Central buyer:** 0, 1, 2, 3, then 5. State rows are ignored.
- **State buyer:** 0, 1, 4, then 2 and 3 if the state has adopted them. If not, 2 and 3 only suggest. Then 5.
- **A lower level may tighten, never loosen.** A row that would allow what a higher one forbids is not applied, and is listed as a conflict.
- **Same level:** the latest row wins. If two rows of one date contradict each other, both are shown and the engine does not choose. If one range lies inside the other, the stricter one is used and there is no conflict.
- **Every finding** shows its level and source document. Para and page still wait for verification.
- **`data/rules.json`:** its 15 checks are marked "product", because they come from our spec and not from a government rule.

**Conflicts in the real table: none.** 240 mixes of buyer, route, method, supply, value and bid date were tried.

### What the official sources say

- **GTC 1.29, clause 5 (page 27)** confirms the order inside level 1: "Terms and Conditions stipulated in ATC will supersede those in GTC and STC in case of any conflicting provisions."
- **Manual for Procurement of Goods 2024, Preface, para 1 (PDF page 7):** "In case of inconsistencies between this Manual and prevailing law or GFR, the extant law and GFR shall prevail. However, the provisions of this Manual shall prevail in case of discrepancies with the clarifications/ OMs issued till June 2024 by the Ministry."
- **This differs from the levels on one point.** The manual puts itself above the Ministry's OMs issued up to June 2024. The levels put all central orders above it. The owner decided on 23 December 2026 to keep the levels as they are, so central orders of any date rank above the manual. No row is affected today, because no manual row is loaded.
- **UP has adopted GFR, but the order covers GeM purchases only.** UP GeM order of 26 November 2024, para 1 (page 2), says purchases from GeM must follow GFR 2017, the central manuals and the GTC. This was read on the page image. So `adopts_gfr` is true for UP on GeM. Outside GeM, GFR shows as a suggestion.

### Items an ATC must not break

The department lists what the draft ATC asks for in `atc_asks` in the project file. The engine warns about each protected item. The Disclaimer rows were read from bid GEM/2026/B/8283891 of 25 November 2026, so they apply to bids from that date.

| Id | The ATC must not ask for | Source | Para or item | Page |
| --- | --- | --- | --- | --- |
| ATC-01 | EMD from sellers who are exempt | GeM GTC 4.0, version 1.29 | 4(xiii)(m) | 22 |
| ATC-02 | EMD from micro and small enterprises (central buyers only) | GeM GTC 4.0, version 1.29 | 4(xiii)(m) | 22 |
| ATC-03 | A tender fee or bid participation fee | GeM bid document, Disclaimer | 11 | 23 |
| ATC-04 | A custom or BOQ bid for an item that has a regular GeM category | GeM bid document, Disclaimer | 1 | 23 |
| ATC-05 | A specific brand, make, model, manufacturer or dealer | GeM bid document, Disclaimer | 2 | 23 |
| ATC-06 | Rejection of sellers for a suspension that has already ended | GeM bid document, Disclaimer | 3 | 23 |
| ATC-07 | Documents on paper to qualify, other than EMD and the signed Integrity Pact | GeM bid document, Disclaimer | 4 | 23 |
| ATC-08 | Procurement of works | GeM bid document, Disclaimer | 5 | 23 |
| ATC-09 | Goods through a service bid, or a service through a goods bid | GeM bid document, Disclaimer | 6 | 23 |
| ATC-10 | A sample with the bid, or sample approval during evaluation | GeM bid document, Disclaimer | 7 | 23 |
| ATC-11 | Experience only from a named organisation, or only foreign or export experience | GeM bid document, Disclaimer | 8 | 23 |
| ATC-12 | Items from an incorrect category | GeM bid document, Disclaimer | 9 | 23 |
| ATC-13 | Conditions published on another site, or in outside documents | GeM bid document, Disclaimer | 10 | 23 |
| ATC-14 | Terms that go against the bid details, such as specifications, EMD, ePBG, MII or MSE preference | GeM bid document, Disclaimer | 12 | 23 |
| ATC-15 | The buyer's own way of choosing among equal L1 bidders in a service bid | GeM bid document, Disclaimer | 13 | 23 |
| ATC-16 | Extra items added through the ATC or the scope of work | GeM bid document, Disclaimer | 14 | 23 |

GeM lets State buyers ask micro and small enterprises for EMD through the ATC, so ATC-02 does not apply to them.

Twelve deliberate mistakes were tried in separate copies. The tests caught all twelve.

## 6. Known limits

| Case | Result |
| --- | --- |
| UP purchases outside GeM | No binding rules for EMD, PBG, payment or RA. GFR and, for goods, the 2016 manual only suggest |
| Advance payment in UP | On GeM, the GFR limits apply through the UP order. Outside GeM they only suggest |
| Protected ATC items | Not found in the text of a draft. The department lists what the ATC asks for |
| STC of a category | None loaded. The level is ready for them |
| Bids dated before a rule's "from" date | The rule is not used, even if an older edition said the same. For GTC rules that means bids before 25 March 2026 |
| PBG amount | Worked out on the estimated value. The final base is the contract value |
| EMD exactly at Rs. 5 lakh estimated value | The GTC does not cover it, so an advisory asks the department to confirm |
| RA exceptions (split quantity, single OEM, MSE, MII) | Listed as notes, not worked out |
| Works contracts | Not covered |
| Values inside a draft RFP | Not read from the text. They come from the project file |

## 7. Owner's decisions, 23 December 2026

1. **Spec example.** The EMD "2–5%" example now says "outside GeM", and gives 0.5% to 5% for GeM.
2. **UP outside GeM.** GFR stays a suggestion there until the owner names an order that adopts it.
3. **UP small enterprises policy 2020.** It is a government order and nothing found withdraws it, so it is binding, level 4 and in force. It is added in TASK-004.
4. **Verification.** All 60 rows stay not verified. The owner fills in `docs/verify/TASK-003.md`.
