# TASK-015 — Few-fields RFP generator v1

**Status: draft, 26.12.2026. No code yet. The planning chat asked for it on pull request #5.**

**Goal:** the officer fills about 20 fields. Nivid makes a complete Word RFP, and the officer only reviews it.

**First scope:** IT goods and turnkey work: labs, smart classes, CCTV, phones and security systems. The engine stays general. A new kind of purchase needs new data, not new code.

**Read first:** `docs/SPEC.md`, "User journey" and "Core modules and data model"; TASK-008, TASK-011 and TASK-W1; `docs/research/reference-rfps.md`.

Part 2 of TASK-W1 (pull request #24) is in main, so the build can start.

## Where we are

Counted on 26.12.2026 with the engine of pull request #24. The project has only a title, one item, quantity, value, type, route, one place, delivery, warranty, O&M and modules. "IT modules" means installation, training, many places and O&M. For T5, also longer warranty and recurring payment.

| Draft | Sections and forms | Without text | Values missing |
| --- | --- | --- | --- |
| T2 goods, installation only | 62 | 0 | 52 |
| T3 turnkey, IT modules | 88 | 16 | 81 |
| T5 turnkey, IT modules | 114 | 36 | 100 |
| T5 turnkey, all modules | 124 | 45 | 117 |

- **No Word file yet.** The draft is Markdown or JSON.
- **Specifications are one blank.** The project holds only item names and quantities.
- **The two benchmark RFPs** (S5 and S8 in the study) have 96 of our section types each. Today's T5 draft with all modules has text for 68 of them. The other 28 are headings only.

## The fields

| # | Field | # | Field |
| --- | --- | --- | --- |
| 1 | Title | 11 | Warranty |
| 2 | Why it is needed, in a few sentences | 12 | O&M years, or none |
| 3 | Items, picked from the library | 13 | Does O&M start with the warranty or after it? |
| 4 | Quantity of each item | 14 | Installation, yes or no |
| 5 | Estimated value | 15 | Training: people and days, or none |
| 6 | Procurement type | 16 | Recurring services, or none |
| 7 | Route: on GeM or outside | 17 | EMD and PBG percentages |
| 8 | Delivery places, typed or from a file | 18 | Reverse auction, yes or no |
| 9 | Quantity for each place | 19 | Which office uses the goods |
| 10 | Delivery period | 20 | Bid date and the other key dates |

Added by 015f: field 21, whether a help desk or staff is needed during the warranty, yes or no.

The buyer's name, rules, officers and usual answers come from the profile. They are entered once. The existing intake questions stay; those that these fields answer are not asked twice.

## Order of work

**015a, 015c, 015b, 015d, 015e.** Each is its own task, branch and pull request, with tests first and an independent review.

---

## 015a — From the draft to a Word file

**First, a small fix, approved by the owner on 26.12.2026 and confirmed on pull request #5.** The PBG runs from the award to the end of the last obligation, plus the extra time that the rule row asks for. The intake asks two things: the delivery and installation period, and whether O&M starts after the warranty or runs alongside it.

| O&M | PBG period | Example: 6 months of delivery, 3 years of warranty, 5 years of O&M, 2 months extra |
| --- | --- | --- |
| After the warranty | Delivery + warranty + O&M + extra | 6 + 36 + 60 + 2 = 104 months |
| Alongside the warranty | Delivery + the longer of the two + extra | 6 + 60 + 2 = 68 months |

Today the engine takes only the longest period and adds the extra time, which gives 62 months.

**Then the writer.** `nivid-engine draft <project> --profile <file> --word <out.docx>`

| Part | Behaviour |
| --- | --- |
| Styles | Real Word heading, body, table and list styles, in one built-in template. No text is formatted by hand |
| Numbers | Real Word numbering. It gives the same numbers as the draft. References to a section or annexure are links |
| Contents | A Word contents field with its entries already filled in, so it is right before Word updates it. Page numbers come when Word updates it |
| Tables | Header row repeats on each page. A row does not break across pages |
| Annexures | Each form starts on a new page |
| Header and footer | From the profile: logo, header, footer, watermark, page number. Nothing is invented if one is empty |
| Signature blocks | From the profile. Officer names only if the profile allows it |
| Missing values | `[Missing: …]`, highlighted, with a comment that holds the question |
| Comments | The checks run on the file, and TASK-W1 adds the comments |

- **The publish copy** of such a file goes through the same step as any other file. Missing values, unwritten text and unverified clauses block it.
- **Page counts** can be known only after Word lays out the file. Until then the word count stays the measure.

| # | Test | Expected |
| --- | --- | --- |
| 1 | Every tier, both types, on GeM and outside | The file passes the check against the Word format |
| 2 | The file, read back by our own reader | The same text, headings and numbers as the draft |
| 3 | A dropped section | No gap in the numbers, and every reference points to the right place |
| 4 | A profile with and without logo, header, footer and watermark | Shown, or left out with no empty box |
| 5 | A missing value | Highlighted, one comment with its question |
| 6 | The review run on the file | The same findings as on the draft, each on the right words |
| 7 | The publish copy with an open point | Refused, with the list |
| 8 | Officer names switched off | Not in the file, nor in its properties |
| 9 | O&M after the warranty, alongside it, and not answered | 104 months, 68 months, and a question, for the example above |
| 10 | The same project twice | The same file, byte for byte |

Opened by hand in Word for Mac. Word on Windows is for the owner to try.

---

## 015c — Specifications and BoQ

**The library.** `data/items.json` holds IT items: parameters, unit, GeM category name, standards and type of item. The reference RFPs give this start:

| Group | Items with a specification table | Found in |
| --- | --- | --- |
| Lab and classroom | Desktop, interactive panel, panel computer, smart TV, UPS (650 VA and 1 kVA), printer, web camera, keyboard and mouse, computer table | 1 to 8 files each |
| Network | Wi-Fi router, switches, racks, cables, fibre | 1 or 2 files each |
| Security and control room | Cameras, storage, servers, access control, larger UPS, video wall, detectors, barrier | 1 file |
| Field devices | Phone, device management software | 1 file |
| Software and content | Learning software, digital content, video conferencing | 2 to 8 files each |

- **No projector.** None of the 12 files has a projector specification. It gets parameters without values until the owner gives a source.
- **Thin evidence.** S1 to S8 come from one family, so eight files are not eight opinions. Each item says how many independent sources it has.

**What an item holds**

- **Parameters** with a unit and a comparison, such as "Memory, GB, at least".
- **A starting value** where a source gives a general one. It is a suggestion. The officer confirms each item, and an item that is not confirmed blocks the publish copy.
- **No quantity, price, buyer, place or project warranty.** Those are inputs.
- **No brand or model.** Where a source names a processor family or a product, the parameter asks for a measurable need instead. If there is no measure in the source, the value stays empty.
- **GeM category names** come from bids already stored in GeM Intelligence, read-only, with the date read. Its own category table is empty. Nothing is fetched from GeM. An item with no match says "GeM category not confirmed".

**What the officer gets:** a table for each item in the Word file, a BoQ, the price schedule without prices, and the compliance form. All four come from the same list, so they cannot differ. The officer can change any row or add an own item.

**Checks on specifications.** Each is a check of the product: "Advisory – no specific rule", unless a verified row covers it.

| Check | Example of what it finds |
| --- | --- |
| Brand or model named | A processor or phone maker in a value |
| "Or equivalent" missing | A named operating system or type of glass |
| Exact value in place of a minimum or range | A weight or size that fits one product |
| Certificate asked for by name with no equivalent | A foreign mark |
| Item with no confirmed value | A parameter still empty |

| # | Test | Expected |
| --- | --- | --- |
| 1 | An item picked with a quantity | The same item and quantity in the specification, BoQ, price schedule and form |
| 2 | The library | No brand, model, buyer, place, quantity or price |
| 3 | A starting value not confirmed | Marked, and the publish copy is blocked |
| 4 | An own item, not in the library | Works the same, with no GeM category claimed |
| 5 | A value changed by the officer | Kept. The library does not change |
| 6 | One specification for each check above, and a clean one | Found, with an advisory comment. Nothing in the clean one |
| 7 | An unknown item, unit or parameter | Loading fails and names it |
| 8 | Items of the project and of the OEM criteria | The same names and quantities |
| 9 | Old project files, with items as a name and number | Still work |

---

## 015b — Text for T3 to T5

**45 sections and forms** have no text in the largest draft:

| Group | Sections | Count |
| --- | --- | --- |
| Instructions and evaluation | Abbreviations, definitions, compliant bids, cost and language, structure of the technical bid, staff and office, technical scoring, L1 withdraws, split of the order | 9 |
| Scope | Site survey, software functions, device management, learning software, connectivity and hosting, manpower, project unit, help desk, O&M, working in premises in use, governance | 11 |
| Contract | Data protection, intellectual property, change in law, permits, sample approval, third-party audit, change control | 7 |
| Payment and service levels | Recurring payment, service level table, service levels for recurring services | 3 |
| Forms | Pre-bid query, eligibility checklist, EMD guarantee, power of attorney, no deviation, total responsibility, OEM undertaking, service centres, insolvency, sub-contracting, CV, manufacturing, inspection, asset register, site survey | 15 |

- **Source:** the structure and the clause candidates of the 12 RFPs. The wording is new. No clause shares eight words in a row with any of them.
- **Every clause is `verified: false`** and goes into a verification sheet.
- **No figure, buyer, place, brand or bid value.** What varies is a blank.
- **GeM first:** where GeM's terms cover a point, the draft points to them, as today.
- **Written by the product, not the model.** Text comes from the clause data only.
- **Two that need care.** The split of the order waits for the rows of TASK-014, and so do the local content values. The EMD guarantee form must follow the rows for the bank guarantee.

| # | Test | Expected |
| --- | --- | --- |
| 1 | Every tier, both types, each module alone and all together, on GeM and outside | No section without text, except a listed one that waits for TASK-014 |
| 2 | All drafts through the document checks | No finding that comes from our own text |
| 3 | The clauses against the 12 RFPs | No run of eight equal words |
| 4 | The clauses | No figure, buyer, place, brand or citation |
| 5 | A module that is off | None of its text, and nothing refers to it |
| 6 | Word count of the body in T3 and T4 | Within the tier, or a note says by how much it is over |
| 7 | T1 and T2 | No change |

---

## 015d — Fewer questions

The 117 values missing in the largest draft, sorted by who can answer them:

| Answer comes from | Largest draft | T5, IT modules | T3, IT modules | Examples |
| --- | --- | --- | --- | --- |
| The 20 fields and the item library | 28 | 24 | 22 | Places, sites, components, specifications, price lines, O&M years |
| Rule rows and formulas | 20 | 19 | 16 | EMD and PBG, exemptions, local content, payment time, OEM turnover |
| The department's usual answers | 49 | 44 | 35 | Help desk hours, notice periods, inspection agency, milestones, service levels |
| Only the department, for this bid | 20 | 13 | 8 | Reason, dates, objectives, positions, exclusions |

This is a first sorting. The build checks each value.

- **Usual answers** are kept in the profile. They start empty. The first bid asks them, and the officer may save each one. Later bids fill them in and show where they came from. Nivid does not suggest a figure of its own.
- **Rule values** are filled only from a row in force on the bid date. An unverified row shows "Not verified yet". With no row, it stays a question.
- **The question list** is short, in plain words, and sorted: first what blocks the draft, then what can wait. Each question says which section needs it.
- **Every filled value** shows its origin: field, profile, rule, formula or library.
- **The aim:** with a filled profile, at most 20 open questions in the largest draft and 13 in the T5 draft with IT modules. No value is guessed to reach it.

| # | Test | Expected |
| --- | --- | --- |
| 1 | The 20 fields and an empty profile | A draft, and the list of questions with no repeats |
| 2 | The same with a filled profile | Only questions that belong to this bid |
| 3 | A usual answer changed for one bid | That bid only. The profile stays |
| 4 | A usual answer that breaks a rule or GeM's terms | The checks find it, as if typed |
| 5 | A value from a rule not in force on the bid date | Not used |
| 6 | A value no source gives | Asked. Never filled |
| 7 | Each filled value | Its origin is shown |
| 8 | A field left out | The question comes back. No crash |

---

## 015e — Benchmark

Nivid rebuilds S5 (computer lab, large) and S8 (smart class) from the 20 fields only, and compares the result with the final RFPs. Both are T5.

- **Compared:** sections, forms, items, parameters of each item, tables, and the kinds of condition. **Structure, not wording.**
- **Reported:** what both have, what only the final has, what only Nivid has, open questions, words, and points where the final itself breaks a check.
- **Starting point:** 68 of 96 sections with text, in each.
- **The finals are not the truth.** The study lists wording in them that must not be reused. A missing faulty clause is not a gap.
- **Kept private.** The RFPs and the project files made from them stay on this Mac, outside git. The report uses only the labels S5 and S8, counts and section names. A small script and a made-up example go into git.

| # | Test | Expected |
| --- | --- | --- |
| 1 | A made-up final with one section, item and parameter too many | Each is named as missing |
| 2 | The same content under another heading | Matched, or listed as "to be checked by hand" |
| 3 | The report | No buyer, place, person or figure from the finals |
| 4 | S5 and S8 | Every section of the final is matched, or listed with a reason |

---

## 015f — Help desk question, tables, more specification lines

Approved by the owner on 26.12.2026 (pull request #5), after the benchmark.

1. **One more field:** "Is a help desk or staff needed during the warranty?" Yes brings in the help desk and the service levels, and for turnkey also the staff, the labour laws and the CV format. It adds no period, so the PBG does not run longer.
2. **Tables** for payment milestones, service levels, training and staff, with a row for each answer.
3. **More specification lines** from the benchmark, only where they do not narrow the competition. What is left out is listed with the reason.

| # | Test | Expected |
| --- | --- | --- |
| 1 | Yes, without O&M | The sections come in. The PBG period and the O&M questions stay as they were |
| 2 | No answer yet | Asked once, and only where the answer changes the draft |
| 3 | Goods, and a small bid | Only the sections that exist for them, with a note on the rest |
| 4 | Deductions without a billing cycle | A limit on the contract value, not on a bill that does not exist |
| 5 | Two answers in each column | Two rows, in the same order |
| 6 | An answer that does not fit the rows | Asked again. Nothing is guessed or moved |
| 7 | The new lines | No brand, exact size or foreign mark |
| 8 | S5 and S8 | The help desk, staff and service levels come from the fields alone |

---

## Done when

1. Twenty fields and a filled profile give a Word file that opens with no repair message.
2. No heading is empty, except those that wait for TASK-014, and the file says so.
3. Specifications, BoQ, price schedule and forms agree.
4. What is still open is a short list of questions that only the department can answer.
5. The benchmark report exists for S5 and S8.
6. All tests pass on Windows, Mac and Linux.

**It will still not make a publish copy** until the owner verifies the clauses and rows it uses. The planned verification helper should put the clauses of these two RFPs first.

## Not in this task

- Screens. This is the engine and its command line.
- Consultancy, manpower, software-only and rate contract. They need reference RFPs.
- Refreshing specifications from the internet, and prices.
- Text written by a model.
- Real projects. Encrypted storage comes first; tests use made-up ones.

## For the owner

No new decision blocks the build. Two points can wait:

1. **A source for projectors,** and other RFPs for CCTV and phones. Each of these rests on one or two files today.
2. **Starting figures for the usual answers,** such as help desk hours. The plan is to start empty, because Nivid has no rule for them. If you prefer suggestions, they would come from the reference RFPs and be marked as such.
