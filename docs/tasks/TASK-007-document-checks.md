# TASK-007 — Document checks: annexures, figures, time limits, blanks

**Status: draft, 23.12.2026. The planning chat chose the checks. Waiting for the owner's approval. Nothing is built. It is built after TASK-006.**

**Goal:** the checker catches the faults that the study of 12 reference RFPs found and today's rules miss, with fewer false alarms.

**Read first:** `docs/research/reference-rfps.md` (pull request #9), sections 3 and 5, and `data/rules.json`.

## New checks

Each is a row in `data/rules.json` with level "product", because it comes from good drafting and not from a government rule. Words, labels and patterns are data. The code names no RFP, form or figure.

| Id | Check | How | Severity |
| --- | --- | --- | --- |
| R016 (N1) | Every annexure and schedule is mentioned in the body, and every mention exists | A title is a line that starts with the label and number. A line of the contents list is neither a title nor a mention. A mention inside another annexure does not count as the body | A missing annexure: high. One never mentioned: medium |
| R017 (N2) | A figure is the same everywhere: EMD, PBG, validity, warranty, delivery | Each figure has a label pattern and a unit in data. All values found in the text are compared with each other, and with the project file if it has the figure | High |
| R018 (N3) | PBG lasts beyond the longest warranty, and each item's warranty equals the project's | See below | High for PBG, medium for an item |
| R019 (N4) | One event has one time limit | Events and their words are data: training, go-live, installation, service centres. The start counts too: "45 days from installation" and "90 days from contract" differ | Medium |
| R020 (N5) | No blank or drafting note outside a form | Rows of underscores, "to confirm", "to be filled in". Uses the same form detection as R015 | High |
| R021 (N6) | "Rs." is used, not the rupee symbol | One finding for each document, with the count and the first place | Advisory |

**R018 and the rule table:** how long PBG must last beyond the obligations is in rows PBG-07 and PBG-08. The check reads the row that applies to the buyer. It keeps no number of its own. While the row is not verified, the finding says so and gives no citation. With no row for the buyer, it checks only that PBG does not end before the warranty.

**When a value cannot be read:** the check says nothing about it. It never guesses a figure. A difference is shown with both places, and the engine does not say which one is right.

## Fixes to today's checks

| No. | Rule | Change |
| --- | --- | --- |
| F1 | R013 | Reads a whole table cell or paragraph, not one line. Two separate criteria in neighbouring cells must not be joined |
| F2 | R009 | Skips forms for the bidder, as R015 does. A note such as "TBD" is still reported inside a form, because a bidder does not fill it in |
| F4 | R014 | Key personnel are allowed in a turnkey bid that has the manpower or operations module. The modules come from the project. With no modules given, the finding stays, with a note |

F3 (the false "hanging or" alarms) waits for the Word reader, because the list numbers are not in plain text.

## Input

The checker reads plain text today. Table cells arrive as text split by `|`, and a cell can run over several lines. This task adds one shared step that splits a text into titles, paragraphs, cells, forms and the contents list. All the checks above use it, and so will the Word reader later (TASK-W1).

## Steps

1. Failing tests for the table below, with made-up text. No text from a real RFP goes into the repo.
2. The shared step that splits the text.
3. F1, F2 and F4.
4. R020 and R021, then R016.
5. R017, R018 and R019.
6. A run on the 12 reference RFPs, on this Mac only. The report gives counts, and marks each hit right or wrong.
7. Independent review, report and pull request. Stop.

## Tests that must pass

| # | Case | Expected |
| --- | --- | --- |
| 1 | An annexure with a title that the body never mentions | One R016 finding, medium |
| 2 | The body mentions a schedule that is not in the document | R016, high |
| 3 | An annexure named only in the contents list | Not a mention |
| 4 | "Annexure 1", "Annexure-1", "ANNEXURE I" | The same annexure |
| 5 | An annexure of another document, such as a government order | Not reported as missing |
| 6 | EMD is one amount in the data sheet and another in a clause | R017, with both places |
| 7 | The same amount as "Rs. 64 lakh" and "Rs. 64,00,000" | No finding |
| 8 | "As per GeM bid document" in place of a figure | No finding |
| 9 | The text and the project file differ | R017 |
| 10 | PBG ends before the warranty | R018, high |
| 11 | PBG ends exactly at the limit in the row, and one day before it | No finding, then a finding |
| 12 | The PBG row is changed in a copy of the data | The result changes with it |
| 13 | One item's warranty is shorter than the project's | R018, medium, naming the item |
| 14 | Two time limits for the first training | R019, with both places |
| 15 | First training and refresher training | Two events. No finding |
| 16 | Underscores in a clause, and in a signature form | A finding, then none |
| 17 | "To be confirmed by the buyer" in a clause | R020 |
| 18 | "The bidder shall confirm" | No finding |
| 19 | The rupee symbol 25 times | One R021 finding, with the count |
| 20 | Two tests joined by "and" on separate lines of one cell | R013 |
| 21 | Two criteria in neighbouring cells | R013 stays quiet |
| 22 | "Rs. XXX" in a guarantee form, and in a clause | None, then R009 |
| 23 | Key personnel in turnkey, with and without the operations module | None, then R014 |
| 24 | All earlier tests | Still pass |

## Not in this task

- N7 to N10 and N13. They come next.
- N11 and N12, which need rule rows first. The rules agent may propose those rows, and rows for the 17 sections with none, all unverified, each with document, para and page. That is a separate piece of work.
- Clause drafting. The first ten candidates are CC-01, 04, 06, 08, 12, 15, 17, 18, 28 and 29.
- Changing the text. The tool only comments.

## Done when

- Every test passes, and `cargo test` and `cargo clippy --all-targets -- -D warnings` are clean on Windows, Mac and Linux.
- The run on the 12 RFPs is reported, with false alarms counted. A check that is wrong more often than right is fixed or left out, and the report says so.
- The report is in `docs/reports/` and the pull request is open.

## Decisions

**Decided by the planning chat, 23.12.2026:** N1 to N6, F1, F2 and F4 now. N7 to N10 and N13 next. F3 after the Word reader.

**For the owner**

1. **New rows in `data/rules.json`:** R016 to R021, as above. Recommended: okay.
2. **Do any of them block the publish copy?** Recommended: only R020, since a blank or drafting note must not be published. The others warn.
