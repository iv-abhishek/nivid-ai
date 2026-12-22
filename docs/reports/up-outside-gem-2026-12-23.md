# UP purchases outside GeM, 23 December 2026 (TASK-004)

The engine now applies UP's own rules to purchases outside GeM. All 114 tests pass on the Mac and clippy is clean. CI runs the same tests on Windows, Mac and Linux; its result is on the pull request.

**None of the 7 new rows is verified.** Fill in [docs/verify/TASK-004.md](../verify/TASK-004.md).

## What was done

| For a UP buyer outside GeM | Result |
| --- | --- |
| The draft asks micro and small enterprises for EMD | Warning |
| The draft asks them for a tender fee | Warning |
| No approval is recorded for buying outside GeM | Warning |
| Price matching for small enterprises, and the 25% yearly target | Advisory |
| The EMD exemption | Shown once, beside the EMD figure |
| A percentage for EMD or PBG | Still "no specific rule". GFR only suggests |

Central buyers and purchases on GeM are unchanged. The department enters what the draft asks for in `atc_asks`, and the approval as `"approvals": ["route"]`.

## Why the 2020 policy is binding

It is a signed government order under section 11 of the MSMED Act 2006. It ends the 2014 policy and tells departments to comply strictly. UP's GeM order of November 2024 (para 15, page 5) still applies it by number. Two web searches found nothing that withdraws it, which is not proof that nothing does.

## Rows to verify

| Id | Rule | Document | Para | Page |
| --- | --- | --- | --- | --- |
| EMD-12 | Micro and small enterprises are exempt from EMD | UP Micro and Small Enterprises Purchase Policy 2020 | 4.2.2 | 3 |
| MSE-01 | The draft must not ask micro and small enterprises for EMD | UP Micro and Small Enterprises Purchase Policy 2020 | 4.2.2 | 3 |
| MSE-02 | Tender papers are free for micro and small enterprises | UP Micro and Small Enterprises Purchase Policy 2020 | 4.2.1 | 3 |
| MSE-03 | If L1 is not a micro or small enterprise: those within 15% of L1 may match it and supply up to 25% of the tender value, shared in proportion. The tender must say quality standards are not relaxed | UP Micro and Small Enterprises Purchase Policy 2020 | 4.1.1 and 4.1.2 | 3 |
| MSE-04 | 25% of yearly purchase from micro and small enterprises; within it 3% women, 4% SC/ST, 5% green | UP Micro and Small Enterprises Purchase Policy 2020 | 2.1, and 2.1.1 on page 2 | 1 |
| ROUTE-01 | Buying outside GeM only when it cannot be avoided, after consulting the MSME department or GeM, with approval of the competent level | UP GeM order 57/18-2-2024-97(L.U.)/2016 | 13 | 5 |
| EMD-13 | Suggestion: certified industrial co-operatives in the State (certified items), registered Khadi and Village Industries co-operatives in the State, and government institutions or State PSUs that make and supply goods need not pay EMD | UP Procurement Manual 2016 | 9.5, and 9.7 on page 107 | 106 |

## Test results

`engine/tests/outside_gem.rs` has 13 tests that cover all 13 cases in the task. One older test was narrowed: it expected only suggestions for UP outside GeM, and binding rules now exist there. Six deliberate mistakes were tried in separate copies and all six were caught. 240 mixes of buyer, route, method, supply, value and date gave no conflicts between rows.

## Files changed

- `data/terms.json`: 7 rows, and a new field, `point`, that says what a note is about.
- `engine/src/terms.rs`, `engine/src/strength.rs`, `engine/src/precedence.rs`: two topics (route, preference) and the approval check. A note no longer counts as a rule on a percentage, and hides older advice only on its own point.
- `.githooks/pre-push`: refuses pushes to main. Turn it on once per clone with `git config core.hooksPath .githooks`. GitHub's own branch protection is not available for this private repository on the current plan.
- `docs/`: spec example, task file, verification sheets, reports, status.

## Source check and review

- **Source check:** a separate agent compared the first six rows with the page images. Document, para and figures all match. It added page 2 for the yearly target, the quality condition in para 4.1.2, and who the competent level is.
- **Independent review:** it found that the new exemption note hid other EMD advice, that three tests missed cases, and that one citation was short. A second review found a wrong para and page on EMD-13. All are fixed. EMD-10, from TASK-003, had the same fault and is corrected in its sheet too.

## Known limits

- Requests in a draft are entered by the department. They are not read from the text.
- The engine does not work out who may match L1, or add up yearly purchases.
- The 2016 manual's advice that small enterprises need not pay EMD is now hidden, because the binding rule says the same. Its other EMD advice still shows: the fixed amount, and the exemption for co-operatives and government suppliers.

## Decisions for the owner

1. **UP on GeM: warn if the ATC asks small enterprises for EMD?** GeM lets State buyers ask. But UP's 2024 order (para 43, page 13) exempts registered micro and small enterprises, and recognised startups. The engine does not warn about this today. Recommended: okay.
2. **`adopts_gfr` for UP.** It is false outside GeM, as you decided. It stays true on GeM only, because UP's 2024 order (para 1, page 2) adopts GFR there. Recommended: okay.
3. **CI: check the tests with clippy too?** The task asks for `cargo clippy --all-targets`. CI runs it without `--all-targets`, so it checks the engine but not the test code. It is a one-line change in `.github/workflows/ci.yml`, which needs your okay. On the Mac the full check is clean. Recommended: okay.
4. **The seven rows** in the verification sheet: okay or not okay, one by one.
