# TASK-004: UP purchases outside GeM (Phase 1)

**Status:** approved by the owner on 23 December 2026, with the changes below. Branch `task/004-up-outside-gem`.

**Goal:** add UP's own binding rules for purchases outside GeM: the small enterprises policy of 2020, and the approval needed to buy outside GeM.

**Not in this task:** works; clause wording; the startup scheme of 2026 (no government order found); any change to what applies on GeM.

## Owner's decisions, 23 December 2026

1. "Agrim dhan" means EMD.
2. The 2020 policy is level 4, binding and in force, if it is a government order that nothing withdraws. It is one (see below).
3. GFR stays a suggestion for UP outside GeM until the owner names an order that adopts it there.
4. Every row starts as `verified: false`.

## Why the 2020 policy is binding

- It is a government order, number 7/2020/151/18-2-2020-63(LU)/2012 of 19 March 2020, issued under section 11 of the MSMED Act 2006 (p. 1).
- It ends the 2014 policy and tells departments to comply strictly (p. 5, paras 2 and 3).
- UP's GeM order of 26 November 2024 still applies it by number (para 15, p. 5).
- Two web searches on 23 December 2026 found no order that withdraws or replaces it. That is not proof that there is none.
- One [CSIS article](https://www.csis.org/analysis/encouraging-small-business-procurement-indian-states) says UP announced a 25% policy but did not notify it. The signed order above says otherwise.

## Rows to add

All are for UP buyers, outside GeM, level 4, binding, in force, for goods and services. Page means the PDF page.

| Point | What the row does | Source |
| --- | --- | --- |
| EMD from small enterprises | Note under EMD: micro and small enterprises are exempt. Warn if the draft asks them for EMD | 2020 policy, para 4.2.2, p. 3 |
| Tender fee from small enterprises | Warn if the draft asks them to pay for tender papers | 2020 policy, para 4.2.1, p. 3 |
| Price matching | Note: if L1 is not a micro or small enterprise, one quoting within 15% of L1 may match L1 and supply up to 25% of the tender value. The tender must say that quality standards are not relaxed | 2020 policy, paras 4.1.1 and 4.1.2, p. 3 |
| Yearly target | Note: at least 25% of yearly purchase from micro and small enterprises; within it 3% from women, 4% from SC/ST and 5% from green enterprises | 2020 policy, paras 2.1 and 2.1.1, pp. 1-2 |
| Buying outside GeM | Warn if no approval is recorded. It is allowed only when unavoidable, after consulting the MSME department or GeM, with approval of the competent level | UP GeM order 57/18-2-2024-97(L.U.)/2016, 26 November 2024, para 13, p. 5 |

**Added after the review:** EMD-13, an advisory row. The 2016 manual also exempts registered co-operatives and government suppliers from EMD. That advice was in the same row as small enterprises, so the new binding note would have hidden it.

## Behaviour to keep

- The draft's requests are entered by the department in `atc_asks`, as in TASK-003. Outside GeM the message says "draft", not "ATC".
- A note says nothing about a percentage. If only notes cover EMD, the engine still says "Advisory – no specific rule" for the percentage.
- The approval is recorded in `approvals`, as for EMD and RA.
- A binding note hides older advice only on its own point.
- No document, state or buyer name in the code.

## Tests that must pass

| # | Case | Expected |
| --- | --- | --- |
| 1 | UP, outside GeM, draft asks small enterprises for EMD | Warning, level 4, source is the 2020 policy |
| 2 | UP, outside GeM, draft asks small enterprises for a tender fee | Warning, level 4 |
| 3 | UP, outside GeM, draft asks for neither | No such warning |
| 4 | UP, outside GeM, no approval recorded | Warning, level 4, source is the 2024 order |
| 5 | Same, approval recorded | No such warning |
| 6 | Central buyer, outside GeM, or UP on GeM | None of the new rows appear |
| 7 | UP, outside GeM | The EMD exemption reaches the user once, not twice |
| 8 | UP, outside GeM | The price matching and yearly target notes reach the user as advisories, not warnings |
| 9 | UP, outside GeM, EMD percentage chosen | "No specific rule" is still shown for the percentage |
| 10 | UP, outside GeM | GFR rows still show only as suggestions |
| 11 | A new state with the same kinds of rows | Works from data alone |
| 12 | Every new row | `verified` is false and no para or page is shown |
| 13 | Bid dated before a row starts | That row is not used |

## Done when

- All tests pass and `cargo clippy --all-targets -- -D warnings` is clean, also on Windows in CI.
- The report lists every new row with document, para and page, and `docs/verify/TASK-004.md` has one line per row for the owner to fill.
- The pull request is open. The owner merges it.
