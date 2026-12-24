# TASK-012 — Smaller rounding step for small amounts

**Status: built, waiting for the owner's review. Approved by the owner on 23.12.2026 (TASK-008 report, decision 3) and on 24.12.2026 (TASK-011 report, decision 3). It is built on TASK-011, pull request #19.**

**Goal:** a rounded figure stays close to the exact one, however small the bid is. Today the smallest step is Rs. 5 lakh. For a bid of Rs. 3.2 lakh the draft asks for one order of at least Rs. 5 lakh, which is more than the bid itself.

## Rules

- The steps stay in the rounding table in `data/formulas.json`. No step is written in code.
- A step is at most one tenth of the smallest amount it is used for. So rounding never moves a figure by more than 5%. Only the lowest row, for amounts too small for a tender, may differ more.
- Amounts of Rs. 50 lakh and above are rounded as before.
- Quantities are rounded as before.
- Figures are exact to the rupee. They are not cut to two places of a crore.

| Amount | Step before | Step now |
| --- | --- | --- |
| Below Rs. 50,000 | Rs. 5 lakh | Rs. 1,000 |
| Rs. 50,000 to 1 lakh | Rs. 5 lakh | Rs. 5,000 |
| Rs. 1 lakh to 5 lakh | Rs. 5 lakh | Rs. 10,000 |
| Rs. 5 lakh to 10 lakh | Rs. 5 lakh | Rs. 50,000 |
| Rs. 10 lakh to 50 lakh | Rs. 5 lakh | Rs. 1 lakh |
| Rs. 50 lakh to 1 crore | Rs. 5 lakh | Rs. 5 lakh |
| Rs. 1 crore to 5 crore | Rs. 10 lakh | Rs. 10 lakh |
| Rs. 5 crore and above | Rs. 50 lakh | Rs. 50 lakh |

## Tests that must pass

| # | Test |
| --- | --- |
| 1 | In every row but the lowest, the step is at most one tenth of the smallest amount in the row |
| 2 | Each limit between two rows is on a step of both, so a larger amount never gives a smaller figure |
| 3 | From a bid of Rs. 1 lakh up, each figure in Rs. is within 5% of the exact one, and never zero |
| 4 | From a bid of Rs. 1 lakh up, with a ratio of up to 0.95, no figure asks for more than the bid value. Closer to 1, only rounding may put it above, by at most 5% |
| 5 | A draft for a small bid shows these figures, and the document checks agree with it |
| 6 | The command line and the messages of the checks show a small amount in full, not cut |
| 7 | The optional round-down also uses the small steps |

## Not in this task

- Steps for quantities.
- A department's own rounding table.
