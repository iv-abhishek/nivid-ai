# Round-down never goes above the nearest step, 25 December 2026 (TASK-013)

The optional "round down" no longer gives a larger figure than normal rounding.

**Merge pull request #20 first.** This branch is built on it.

| Bid | Figure | Exact | Before | Now |
| --- | --- | --- | --- | --- |
| Rs. 13.06 crore | OEM turnover, ratio 4 | Rs. 52.24 crore | Rs. 52.5 crore, reported as over the limit | Rs. 52 crore, not reported as over the limit |

## What changed

- Round-down goes up only if the next step is very close (within 0.5% of the figure) and is also the nearest one.
- The margin in `data/formulas.json` is the same. The option stays off by default.

## Checks

- All 423 tests pass on the Mac, and clippy is clean. CI runs the same on Windows, Mac and Linux.
- 9,300 figures were compared before and after. Only round-down figures above Rs. 50 crore changed.
- Three mistakes were planted. The tests catch all of them.
- An independent reviewer checked the work with a sweep of their own and found no faults.

## Limit

If a department sets the ratio for all orders together just below the ratio for one order, round-down can show finding R005 where normal rounding hides it. The finding is right: the two ratios are in the wrong order.
