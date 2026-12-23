# TASK-010 — Bidder forms for T1 and T2

**Status: approved by the owner on 23.12.2026 ("start the bidder forms"). It is built on TASK-008, pull request #17.**

**Goal:** the ten forms that a T1 or T2 draft can include get their text, so that they are no longer headings only.

| Tier | Forms |
| --- | --- |
| T1 | Bidder information, technical compliance sheet, no blacklisting declaration, land border declaration, local content declaration |
| T2, in addition | Covering letter, PBG format, manufacturer authorisation, past experience, financial capacity |

The larger tiers use the same ten. Their other 15 forms stay "Text not written yet".

## Rules

- Each form is a draft clause in `data/clauses.json`, `verified: false`, with its own entry in the verification sheet. It blocks the publish copy until the owner verifies it.
- The wording is new. Nothing is copied from the reference RFPs.
- What the department decides is a blank of the engine, `{like_this}`, and is the same value as in the body. What the bidder fills in is a line, `____________`.
- No limit, percentage, year, department or bid is printed in a form.
- A table is data: column names, and row names or a number of empty rows.
- A form speaks of an EMD, a PBG or GeM only if the bid does.
- No signature, stamp or bank detail of the department is in a form.

## Faults in the reference RFPs that a form must not repeat

- A guarantee form with another period than the clause.
- An old year printed inside a form.
- A financial form that asks for other years than the eligibility clause.

## Tests that must pass

| # | Test |
| --- | --- |
| 1 | Every form of a T1 or T2 draft has text, for both types, on GeM and outside it |
| 2 | The checks find no leftover note, blank or missing part because of a form |
| 3 | The PBG form shows the same rate and validity as the PBG clause |
| 4 | The financial form shows the same years as the eligibility clause |
| 5 | No form outside GeM mentions GeM |
| 6 | No form mentions an EMD or a PBG that is not taken |
| 7 | Every line of a table has the same number of cells, and empty rows are numbered |
| 8 | A wrong table in the data fails to load, and the clause is named |
| 9 | A form is marked as not verified, and blocks the publish copy |
| 10 | A form has no figure, year, department or bid name of its own |
| 11 | On GeM no form or section asks about past blacklisting (row ATC-06) |
| 12 | A known bid number is printed in the forms; if it is not known, the bidder writes it |
| 13 | The forms do not contradict each other or the clauses |

## Not in this task

- The 15 forms that only T3 and larger drafts use.
- The sections of the body that still have no text.
- Word output (TASK-W1).
