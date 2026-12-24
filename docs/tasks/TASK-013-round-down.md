# TASK-013 — Round-down never goes above the nearest step

**Status: built, waiting for the owner's review. Approved by the owner on 24.12.2026 (TASK-012 report, decision 1). It is built on TASK-012, pull request #20.**

**Goal:** the optional "round down" never gives a larger figure than normal rounding. Today it can, above about Rs. 50 crore: there 0.5% of the figure is more than half a step. A bid of Rs. 13.06 crore with an OEM ratio of 4 gives Rs. 52.5 crore, where normal rounding gives Rs. 52 crore, and the engine then reports its own figure as over the limit.

## Rules

- Round-down goes up to the next step only if both are true: the step is within `round_down_margin` of the figure, and it is the nearest step.
- The margin stays in `data/formulas.json` and does not change.
- Round-down stays optional and off by default. Normal rounding and quantities do not change.

## Tests that must pass

| # | Test |
| --- | --- |
| 1 | From Rs. 1 lakh to Rs. 1,000 crore, a figure rounded down is never above the normally rounded one |
| 2 | With ratios at the limits of the rules, a figure rounded down raises no finding that normal rounding does not raise |
| 3 | A figure just below a step still goes up to it, and one well below it goes down, for small and large amounts |
