# TASK-006 — Intake, procurement type and route

**Status: approved and built, 23.12.2026. Waiting for the owner's review of the pull request.**

**Goal:** from a few plain answers, the engine suggests the procurement type, shows which purchase routes are allowed and why, and lists the documents needed.

**Why this is next:** the spec lists Phase 1 as department profile, intake, type and route, then templates. TASK-005 did the profile. The templates need the type, route and tier.

**Read first:** `docs/SPEC.md`, sections "User journey" (steps 2 to 4), "Procurement types, GeM categories and document tiers", "Core modules and data model" and "Which rule decides".

## What the user answers

| Answer | Notes |
| --- | --- |
| What is needed | Short text, and the main kind: goods, service, software, manpower, consultancy, or a mix |
| Quantity and estimated value | Required for a route |
| One time or repeated | Repeated needs point to a rate contract |
| Sanctioned or not | If not, a concept note and proposal come first in the document list |
| On GeM or not | Yes, no, or not checked. The engine never contacts GeM |
| Total yearly demand | Optional. Used only to warn about splitting |
| Only one make will do | Optional. Leads to the proprietary (PAC) questions |

Questions, choices and help text are data in `data/intake.json`. A question is asked only if its answer is still needed, so a small purchase sees few questions.

## Behaviour

- **Type:** suggested from the answers by fixed rules in data, with a reason. No AI in this task. If the answers fit two types, both are shown. The user confirms.
- **Route:** the engine lists every route the rules allow and says why each other route is not allowed. It suggests the default route for the value band in the binding rows: direct purchase, then L1, then bid. Where a bid is also allowed below the bid limit, it is shown as the "more competitive option", with the reason. The user chooses. This follows "advise, never decide".
- **Limits are data:** each limit is a dated row in `data/terms.json` with level, strength, source, para and page, and `verified` = false. The six levels, the entity type and the adopting order work as they do now.
- **Not enough answers:** the engine names the missing answer. It does not guess.
- **"Not checked" on GeM:** the engine asks the user to check GeM first, and shows no route outside GeM.
- **Is GeM mandatory?** Each rule set has `gem_mandatory`, with its source. It is true for UP, from UP's order of 26.11.2024. It is never assumed for another State: with no value, the engine says that it does not know. Where it is true, the GeM route comes first, and a route outside GeM is an exception that needs the recorded approval.
- **No binding rule:** the engine says "Advisory – no specific rule" and shows any suggestions below it.
- **Splitting:** if this purchase falls in a lower route than the total yearly demand would, the engine warns.
- **Tier T0:** set from the chosen route. Today it is a yes/no field that the user fills in.
- **Works contracts:** not covered. The engine says so and stops.

## Limits found in the sources

For the rule rows. The rules-curator adds them, the source-checker confirms each one, and the owner verifies them.

| Point | Value | Source |
| --- | --- | --- |
| Direct purchase on GeM | Up to Rs. 50,000 | GFR Rule 149(i), page 34; UP GeM order of 26.11.2024, para 6(i), page 3 |
| Direct purchase of automobiles on GeM | No ceiling | The same two places |
| L1 purchase on GeM | Above Rs. 50,000, up to Rs. 10,00,000, comparing at least three manufacturers | GFR Rule 149(ii), page 34; UP order para 6(ii), page 3 |
| Bid or RA on GeM | Required above Rs. 10,00,000; allowed below it | GFR Rule 149(ii) and (iii), pages 34 and 35; UP order para 6(ii) and (iii), pages 3 and 4 |
| Bid to RA option in UP | Must be included above Rs. 10,00,000 | UP order para 7, page 4 |
| Push Button Procurement | Up to Rs. 5,00,000 with taxes, by bidding only, at least five bids | GeM GTC 1.29, clause 30, page 52 |
| No splitting of demand | On GeM; outside GeM | GFR Rule 149(viii), page 35; GeM GTC 1.29, para 4(xi), page 17; GFR Rule 157, page 37 |
| Outside GeM, no quotation | Goods up to Rs. 50,000, if not on GeM, with a certificate | GFR Rule 154, page 36 |
| Outside GeM, purchase committee | Goods above Rs. 50,000, up to Rs. 5,00,000, if not on GeM | GFR Rule 155, pages 36 and 37 |
| Outside GeM, limited tender | Goods up to Rs. 50 lakh | GFR Rule 162, page 39 |
| Outside GeM, advertised tender | Goods of Rs. 50 lakh and above | GFR Rule 161, page 38 |
| Single source | Three stated cases, with a certificate | GFR Rule 166, page 41 |

**Points to settle in the rows**

- **Dates:** `effective_from` is the date of the amendment that set the limit, and the source cites that amendment as well as GFR. By the GFR footnotes, the present limits in Rules 149, 154, 155, 161 and 162 were set by Department of Expenditure OM F.1/3/2024-PPD dated 10.07.2024. Push Button Procurement cites the OM of 06.09.2022. The source-checker confirms each date. For UP, the limits count from UP's own order of 26.11.2024.
- GFR sets higher limits for scientific ministries and some research bodies (footnotes on pages 34 and 36). The first version leaves them out and says so in the row.
- At exactly Rs. 50 lakh, Rules 161 and 162 both apply. Both routes are shown.
- Services and consultancy outside GeM have their own GFR rules, 183 to 206. If they are not read in this task, those routes show "Advisory – no specific rule", and the report lists them as open.
- No source has been read yet for rate contracts and EoI. Without one, those routes are shown as "Advisory – no specific rule".

## Documents needed

`data/intake.json` lists the documents for each route, in order. For example, a direct purchase needs a requirement note and a specification; a bid needs the concept note and proposal (if not sanctioned), the BoQ, the specification and the bid document for its tier. These lists come from the spec, not from a government rule, so they are marked "product".

## Steps

1. Failing tests for the table below.
2. Rule rows for the limits, by the rules-curator, checked by the source-checker.
3. `data/intake.json`: questions, type rules and document lists.
4. `engine/src/intake.rs`: next question, type, routes, documents, tier T0.
5. Command line: `nivid-engine intake <file>` shows the missing answers, type, routes and documents. It accepts `--profile <file>`.
6. Review, report and pull request. Stop.

## Tests that must pass

| # | Case | Expected |
| --- | --- | --- |
| 1 | No value given | No route. The value is named as missing |
| 2 | Central department on GeM, at the direct purchase limit and just above it | Direct purchase is allowed, then not allowed |
| 3 | The same, at the L1 limit and just above it | L1 is allowed, then only a bid |
| 4 | Below the L1 limit | A bid is also shown as allowed |
| 5 | Automobiles above the direct purchase limit | Direct purchase is still allowed |
| 6 | UP department on GeM, above the L1 limit | Bid, with a warning if the RA option is left out |
| 7 | Push Button Procurement at its limit and just above it | Allowed, then not allowed |
| 8 | GeM "not checked" | Asks the user to check. No route outside GeM |
| 9 | Central department, not on GeM, at each GFR limit and just above it | The matching route each time |
| 10 | UP department, not on GeM | GFR routes are suggestions only. The approval rule ROUTE-01 still applies |
| 11 | A society with no adopting order, not on GeM | GFR routes are suggestions only |
| 12 | Yearly demand that belongs to a higher route | A splitting warning |
| 13 | One make only | The PAC conditions are shown. PAC is not suggested unless the user asked for it |
| 14 | A limit changed in a copy of the data | The route changes with it. No limit is in the code |
| 15 | A bid date just before, and on, the date of the amendment that set a limit | The row is not used before that date |
| 16 | Goods with installation and upkeep | Both goods and turnkey are shown, with reasons |
| 17 | Consultancy | Suggested as consultancy, with its methods |
| 18 | Works contract | Not covered, and says so |
| 19 | Not sanctioned | Concept note and proposal come first in the list |
| 20 | Small purchase | Fewer questions than a large bid, and tier T0 |
| 21 | Hindi text in an answer | Accepted: the interface is multilingual. It is flagged if it would enter a document |
| 22 | Old project files | Same results as today |
| 23 | L1 value band, with a high quantity | Both are shown: L1 suggested, a bid as the more competitive option with its reason |
| 24 | Services or consultancy outside GeM, with no rows | "Advisory – no specific rule" |
| 25 | UP buyer | GeM is suggested first. Outside GeM is an exception, with the ROUTE-01 warning |
| 26 | A rule set with no `gem_mandatory` value | The engine says it is not known, and assumes nothing |

## Not in this task

- Screens, AI reading of free text, and the GeM category list.
- Writing the concept note, proposal or bid document.
- Who approves each purchase. That needs the delegation-of-powers orders.
- Saving real projects.

## Done when

- Every test above passes, and all earlier tests still pass.
- `cargo test` and `cargo clippy --all-targets -- -D warnings` are clean on Windows, Mac and Linux in CI.
- Every new rule row is confirmed against its source, stays `verified` = false, and is listed in `docs/verify/TASK-006.md`.
- The report is in `docs/reports/` and the pull request is open.

## Decisions

**Decided by the owner, 23.12.2026**

1. **Rule rows:** okay. The limits go into `data/terms.json`, unverified.
2. **UP outside GeM:** GeM is suggested first. Outside GeM is shown only as an exception, with the approval warning (ROUTE-01). The GFR routes there are suggestions only.
   **Local bodies** are treated like the other UP bodies. The source of that is the owner's decision, not the order's own text.

**Decided by the planning chat, 23.12.2026**

3. **Suggested route:** the default route for the value band, with a bid shown as the more competitive option where it is allowed.
4. **GeM categories:** their own task. For now the user types the category name.
5. **Storage:** a plain file with test details only. The encrypted database is the next task after this one, before any real project is saved.
