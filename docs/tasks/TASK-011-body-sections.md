# TASK-011 — Body sections for T1 and T2

**Status: built, waiting for the owner's review. Approved by the owner on 24.12.2026 ("All okay" to the four decisions in the TASK-010 report). It is built on TASK-010, pull request #18.**

**Goal:** no section of a T1 or T2 draft is a heading only. The page limit applies to the body, not to the bidder forms.

| First used in | Sections |
| --- | --- |
| T1 | Legal entity and registrations, no blacklisting or insolvency, micro and small enterprises and startups, financial evaluation, payment milestones |
| T1, with the module | Installation |
| T2, in addition | General instructions, bidding process, right to cancel, submission and signing, evaluation process, manufacturer authorisation, award criteria, notice of award and signing |
| T2, with the module | Training |

## Rules

- Each section is a draft clause in `data/clauses.json`, `verified: false`, with an entry in the verification sheet. It blocks the publish copy until the owner verifies it.
- The wording is new. Nothing is copied from the reference RFPs.
- What the department decides is a blank. No limit, percentage, period, department or bid is printed in a clause.
- Where the GeM terms settle a point, the draft does not ask for it again on GeM.
- Nothing asks for what GeM protects: no paper documents to qualify, no past suspension, no EMD from exempt bidders.
- The words of the forms are counted apart. Schedules count as part of the body.

## Tests that must pass

| # | Test |
| --- | --- |
| 1 | No section of a T1 or T2 draft is without text: both types, on GeM and outside it, with and without modules |
| 2 | The words of the body and of the forms are counted apart, and only the body is set against the page limit |
| 3 | The new text raises no finding of the document checks |
| 4 | On GeM no paper is asked for, and the way of submission, the price basis and the agreement are not asked again |
| 5 | Outside GeM those values are asked for and shown |
| 6 | On GeM the blacklisting clause covers the present only |
| 7 | Bids are cancelled or rejected only with reasons in writing |
| 8 | The amount held back is left out if none is entered |
| 9 | The number of bidders per OEM is the same wherever it is shown |
| 10 | The clause on micro and small enterprises speaks of the EMD only if one is taken |

## Not in this task

- Sections and forms that only T3 and larger drafts use.
- The smaller rounding step for very small bids (its own task).
- Rule rows for the land border and local content orders (the owner names the orders first).
