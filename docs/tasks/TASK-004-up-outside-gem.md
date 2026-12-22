# TASK-004: UP purchases outside GeM (Phase 1)

**Status:** draft for the owner's review. Nothing is built yet.

**Goal:** the engine gives EMD, PBG, payment and RA rules for a UP department buying goods outside GeM. Today it says "Advisory – no specific rule" for these.

**Not in this task:** services, consultancy and works outside GeM; clause wording; reading values from a draft RFP; liquidated damages; imported goods; price matching for small enterprises.

## Sources

Page means the PDF page. The printed page number in the manual is 23 less. All rows start as **not verified**.

| Short name | Document | Where read |
|---|---|---|
| **Manual** | UP Procurement Manual (Procurement of Goods), First Edition, order 5/2016/253/18-2-2016-3(SP)/2010, 1 April 2016 | Sandarbh copy |
| **MSE 2020** | UP Micro and Small Enterprises Purchase Policy 2020, order 7/2020/151/18-2-2020-63(LU)/2012, 19 March 2020 | [UP MSME department](https://msme.up.gov.in/doc/Policies/PurchasePolicy2020.pdf), read on 23 December 2026 |
| **UP 2024** | UP GeM order 57/18-2-2024-97(L.U.)/2016, 26 November 2024 | Sandarbh copy, Hindi text badly extracted |

## Rules proposed

They apply to UP buyers, outside GeM, for goods only.

### EMD

| Rule | Value | Source |
|---|---|---|
| Fixed amount, not a percentage | Rs. 1,500 up to Rs. 1 lakh, plus Rs. 1,000 for each further Rs. 1 lakh or part of it | Manual 9.2 and 9.3, p. 106 |
| When it is taken | Ordinarily, for an estimated value of Rs. 1 lakh or more | Manual 9.2, p. 106 |
| Not taken | Limited tender, request for quotations, spot purchase, single source | Manual 9.4, p. 106; also 8.6, p. 88 and 8.8, p. 92 |
| Exempt sellers (note) | Certified UP micro and small enterprises and co-operatives, khadi societies, NSIC-registered units, and government units that make the goods | Manual 9.5 to 9.7, p. 106 and 107 |
| Exempt sellers (note) | Micro and small enterprises pay no advance deposit; tender papers are free | MSE 2020 para 4.2, p. 3 |
| Validity | 45 days beyond the final tender validity | Manual 9.9, p. 108 |

### PBG

| Rule | Value | Source |
|---|---|---|
| Rate | 5% of contract value, rounded to the nearest Rs. 100 | Manual 9.14, p. 109 |
| When it is taken | Contract value above Rs. 1 lakh | Manual 9.12, p. 109 |
| Submission | Generally within 15 days of award | Manual 9.15, p. 109 |
| Validity | 30 days beyond all obligations, including warranty | Manual 9.15, p. 109 |
| Exempt sellers (note) | Government corporations; registered UP micro and small enterprises, co-operatives and khadi societies for goods they make; NSIC units, except on rate contracts | Manual 9.16 to 9.19, p. 109 and 110 |

### Payment

| Rule | Value | Source |
|---|---|---|
| Time limit | Within 30 days of receiving the goods | Manual 11.22, p. 153 |
| Time limit, MSME seller | Within 15 days of receiving the goods | Manual 11.22 note, p. 153 |
| Advance, private firm | Up to 30% of contract value | Manual 11.17, p. 150 |
| Advance, government agency or PSU | Up to 40% | Manual 11.17, p. 150 |
| Advance, maintenance contract | Up to 6 months' payment | Manual 11.17, p. 151 |
| Above these limits | Only in exceptional cases, in consultation with the Finance department | Manual 11.18, p. 151 |
| Any advance | Bank guarantee or similar safeguard; generally bears interest | Manual 11.18, p. 151 |

### Method and RA

| Rule | Value | Source |
|---|---|---|
| Buying outside GeM | Only when unavoidable, after consulting the MSME department or GeM, with approval at the proper level | UP 2024 para 13, p. 5 |
| Limited tender | Up to Rs. 25 lakh; above that only with recorded reasons | Manual 8.6, p. 87 and 88 |
| RA | The government "may at appropriate time decide to adopt" it. Needs a detailed description, a competitive market, and criteria in money terms. With fewer than 3 registered bidders the auction may be cancelled | Manual 8.9, p. 93; annexure, p. 98 and 103 |

## Traps found while drafting

1. **EMD is a slab here.** The engine only handles a percentage today. If a department enters a percentage for a UP bid outside GeM, it must be told that the manual asks for a fixed amount.
2. **PBG base.** The manual uses contract value, which is not known when the RFP is written. The engine estimates on bid value and must say so.
3. **On GeM and outside GeM differ.** On GeM, the UP 2024 order exempts no seller category from PBG. Outside GeM, the manual exempts several. The two must never mix.
4. **Goods only.** The manual covers goods, and services or works that are incidental and worth less than the goods (p. 30). For other services outside GeM the engine must keep saying "Advisory – no specific rule". A web search found no UP manual for services, which does not prove there is none.
5. **The policy's word for the deposit.** MSE 2020 says "agrim dhan" (advance money). This is read here as earnest money. Please confirm.
6. **The 2021 UP order** on relief for small enterprises and startups is written around GeM. It is not used here. Please confirm that is right.
7. **Quotation and spot purchase limits** are not in the manual, which says "as may be prescribed". They are left out until the order that sets them is found.
8. **Startup scheme 2026.** [News reports](https://startupfeed.in/up-startup-procurement-scheme-rs-50-lakh-orders/) say the UP cabinet approved direct purchase from registered startups up to Rs. 50 lakh on 9 October 2026. No government order was found, so it is not loaded.
9. **Amendments.** No amendment to the manual's EMD, PBG or payment paras was found in Sandarbh or by web search. The owner should confirm this with the department.

## Steps

Tests come first in each step. Commit and push after each.

1. **New rule kinds:** an EMD slab, a fixed rate with rounding, and a value limit for a purchase method. The amounts stay in `data/terms.json`.
2. **New choices:** purchase methods limited tender, request for quotations, spot purchase and single source; and whether the seller is an MSME, for payment time.
3. **UP rows** with their sources, limited to goods outside GeM.
4. **Checks:** a percentage EMD where a slab applies; EMD where none is taken; PBG other than 5%; late payment terms; advance above its limit; limited tender above its limit without a reason; buying outside GeM without a recorded approval.
5. **Report** in `docs/reports/`, with the rows to verify, then stop for review.

## Tests that must pass

All are UP, outside GeM, goods, open tender, unless stated.

| Input | Expected |
|---|---|
| Rs. 1 lakh | EMD Rs. 1,500 |
| Rs. 10 lakh | EMD Rs. 10,500 |
| Rs. 10.5 lakh | EMD Rs. 11,500 (part of a lakh counts as one) |
| Rs. 1.2 Cr | EMD Rs. 1,20,500; PBG Rs. 6,00,000 |
| EMD entered as 2% | Warning: a fixed amount applies |
| Limited tender, Rs. 20 lakh | No EMD; PBG still due |
| Limited tender, Rs. 30 lakh, no reason / reason recorded | Warning / fine |
| PBG 3% | Warning: 5% applies |
| Payment in 45 days | Warning |
| Payment in 20 days: MSME / other seller | Warning / fine |
| Advance of 35%: private firm / PSU | Warning / fine |
| Services instead of goods | "Advisory – no specific rule" |
| The same purchase on GeM | TASK-003 results, unchanged |
| The same purchase by a central buyer | TASK-003 results, unchanged |

All 71 present tests must still pass.

## Done when

- `cargo test` and `cargo clippy` pass on the Mac, and on Windows if a machine is available.
- No amount, limit or percentage is written in the code.
- The owner has the list of rows to verify, with document and page.

## Decisions for the owner

1. **EMD.** Suggested: fill in the slab amount automatically. The manual leaves no percentage to choose, so this is not a default in the sense decided earlier.
2. **PBG.** Suggested: show 5% as the required rate, but keep it "to be set" until the department confirms it.
3. **"Agrim dhan"** in the 2020 policy. Suggested: treat it as EMD.
4. **Services outside GeM.** Suggested: leave them as an advisory until an official UP rule is found.
