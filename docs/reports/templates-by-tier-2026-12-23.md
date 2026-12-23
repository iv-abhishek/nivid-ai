# Templates by tier, 23 December 2026 (TASK-008)

From a project, its tier, type and modules, the engine now puts together a structured draft: the right sections in order, numbered, with every blank filled or listed as missing. It works for goods and turnkey bids.

**Merge pull requests #9, #14, #15 and #16 first.** This branch is built on all four, so until then this pull request also shows their changes.

## What it does

- `nivid-engine draft <project> --profile <file>` prints the draft as Markdown, or as JSON with `--json`. Word output is TASK-W1.
- **On GeM,** one line points to GeM's terms where they cover a point. The department can choose its own clause for a section, and the checks then compare its figures with GeM's.
- **Outside GeM,** the full clause is always used, and nothing mentions GeM.
- **Points GeM does not cover** (risk purchase, quantity variation, sub-contracting, insurance, confidentiality) always get a full clause.
- **Integrity pact:** the draft shows GeM's position and asks the user to check the department's own limit and CVC guidance.
- **Other types** show "No template yet – needs reference RFPs of this type".
- **EMD and PBG:** if none is taken, no clause or form mentions one.
- **Small bids:** a figure that rounds to zero is shown without rounding, because "at least zero" is no condition. A note says so.
- **Impossible values,** such as a delivery period of zero days, are refused.
- All document checks run on the finished draft.

## What is in a draft today

A turnkey project with its main figures entered. "All" means with every module.

| Tier | Modules | Sections | Forms | Without text | Values missing | Words |
| --- | --- | --- | --- | --- | --- | --- |
| T0 | none | 5 | 0 | 0 | 5 | 220 |
| T1 | none | 23 | 5 | 5 | 31 | 1059 |
| T1 | all | 26 | 5 | 6 | 36 | 1132 |
| T2 | none | 51 | 10 | 13 | 62 | 2233 |
| T2 | all | 56 | 10 | 15 | 70 | 2409 |
| T3 | none | 63 | 17 | 18 | 75 | 2680 |
| T3 | all | 78 | 17 | 29 | 102 | 3131 |
| T4 | none | 73 | 23 | 25 | 78 | 3314 |
| T4 | all | 96 | 25 | 42 | 121 | 4187 |
| T5 | none | 75 | 23 | 27 | 81 | 3391 |
| T5 | all | 99 | 25 | 45 | 126 | 4294 |

- **Pages cannot be counted yet.** Words stand in for them, at 350 to a page. The counts will grow as sections get their text and answers.
- **Most of what is missing** is an answer only the department can give, such as places of delivery.

## What stops the publish copy

A missing value, a section without text, a clause that is not verified, a rule row that the draft rests on and that is not verified, a point that no row confirms, or a finding that blocks. The draft lists each one. Today every draft is blocked, because no clause is verified.

## The clauses

46 drafts, all unverified, in the [verification sheet](../verify/TASK-008.md).

| Based on | Clauses |
| --- | --- |
| Clause candidates from the reference RFPs, the first ten included | 28 |
| No candidate: EMD, PBG, bid validity, turnover, experience, OEM, delivery, payment, reverse auction, quantity variation, sub-contracting, tender fee | 16 |
| The spec: extended warranty, and the short additional terms for T0 | 2 |

No clause shares eight words in a row with any of the 12 RFPs. No clause holds a figure; each is a blank.

## Changes from the task file

- **More clauses than ten,** as the planning chat asked: also what T1 and T2 need.
- **Three experience ratios and two OEM ratios** in the skeleton became figures from the formula engine.
- **The logo** is left to TASK-W1.
- **T0 outside GeM** has a short section on payment and delay in place of the additional terms, which belong to GeM.
- **Service-level cap:** used only together with a table of service levels.

## Checks

- **Tests:** all 385 pass on a Mac, 61 of them new. Clippy is clean. Windows, Mac and Linux run on the pull request.
- **Planted mistakes:** 51 mistakes were put into copies of the code, in four rounds. Tests were added for those that slipped through, and each has since been caught.
- **Independent review:** a separate agent reviewed the work three times, each time over 1,568 combinations of type, tier, modules and route. Its faults are fixed, except two points that were left as they are: the services rejection term stays listed for goods, as the owner decided, and "taxes and changes in GST" stays in the note for purchases outside GeM, because no text covers GST changes.
- **Not reviewed again:** the fixes for the third round were checked with tests only.

## Limits

- **Sections without text:** no clause candidate or rule gave enough to write them. The draft says so.
- **All bidder forms** are headings only.
- **Own clauses on GeM:** the engine compares only figures. For the words, a note sets GeM's term beside the clause, and the user compares them.
- **Outside GeM,** no clause covers GST changes, the acceptance certificate, new goods or the integrity pact yet. A note names them.
- **RFPs that would help next:** manpower, facility management, software with operation and maintenance, consultancy by quality and cost, and rate contract or empanelment.

## For your decision (okay / not okay)

1. **Rule rows not verified:** should a line that points to GeM's terms, or that says no EMD or PBG is asked for, also block the publish copy until you verify the row behind it? Built that way. Recommended: okay, because it follows your rule for clauses.
2. **Ending a contract without a default:** may the draft add this clause on GeM? GeM's terms have no row on it. Recommended: decide when you verify CL-15. Until then it blocks publishing.
3. **Rounding on very small bids:** the rounding steps can ask for more than the bid is worth. At Rs. 3.2 lakh the draft asks for one order of at least Rs. 5 lakh. This comes from `formulas.json`, not from this task. Add a smaller step for small amounts? Recommended: okay, as a small task of its own.
4. **Forms next:** draft the five bidder forms of T1 and the ten of T2 as the next small task? Recommended: okay. Without them no T1 or T2 draft can be published.
