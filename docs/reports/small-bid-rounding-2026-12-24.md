# Smaller rounding step for small amounts, 24 December 2026 (TASK-012)

A rounded figure now stays within 5% of the exact one, for bids from Rs. 1 lakh up.

**Merge pull requests #9 and #14 to #19 first, in order.** This branch is built on them.

| Bid | Figure | Exact | Before | Now |
| --- | --- | --- | --- | --- |
| Rs. 3.2 lakh | One order of at least | Rs. 2.56 lakh | Rs. 5 lakh | Rs. 2.6 lakh |
| Rs. 3.2 lakh | Bidder turnover | Rs. 1.6 lakh | Rs. 0 | Rs. 1.6 lakh |
| Rs. 10 lakh | One order of at least | Rs. 8 lakh | Rs. 10 lakh | Rs. 8 lakh |
| Rs. 30 lakh | Three orders, each at least | Rs. 12 lakh | Rs. 10 lakh | Rs. 12 lakh |
| Rs. 60 lakh | One order of at least | Rs. 48 lakh | Rs. 50 lakh | Rs. 48 lakh |

## What changed

- **Rounding table:** `data/formulas.json` has five new steps for amounts below Rs. 50 lakh. The [task file](../tasks/TASK-012-small-bid-rounding.md) lists them.
- **Exact to the rupee:** the engine cut every figure to two places of a crore, which is Rs. 1 lakh. It no longer does.
- **Printed amounts:** the command line and the messages of the checks now show small amounts in full. They write "Rs. 64 lakh", as the draft does, and not "Rs. 64.00 lakh" or "Rs. 0.64 crore".
- **Not changed:** figures of Rs. 50 lakh and above, and all quantities.

## Checks

- All 420 tests pass on the Mac, and clippy is clean. CI runs the same on Windows, Mac and Linux.
- 3,300 figures were compared before and after. None of Rs. 50 lakh or above changed, and no quantity changed.
- Ten mistakes were planted. The tests catch all of them.
- An independent reviewer checked the work twice. The first review found five faults, none of them high. All are fixed, and the second review passed. Test rule 4 in the task file was reworded after the first review, because it claimed too much for ratios close to 1.

## Limits

- **A ratio close to 1:** above 0.95, rounding alone can put a figure above the bid value, by at most 5%. The usual ratios for bidders are 0.8 or less.
- **Very small amounts:** below Rs. 50,000 the step is Rs. 1,000, so the smallest amounts can move by more than 5%.

## Older fault found, not fixed here

The optional "round down" can round up on very large figures. Its margin is 0.5% of the figure. Above about Rs. 50 crore that is more than half a step, so it goes past the nearest step. Example: a bid of Rs. 13.06 crore with an OEM ratio of 4 gives Rs. 52.5 crore, and the engine then reports its own figure as over the limit. The option is off unless a department asks for it.

## For your decision (okay / not okay)

**Owner, 24.12.2026: okay.** Done in TASK-013.

1. **Round-down fault:** fix it as the next small task, so that round-down never goes above the nearest step? Recommended: okay.
