# UP on GeM: EMD from small enterprises and startups, 23 December 2026 (TASK-004b)

The four follow-ups the owner approved are done. All 118 tests pass on the Mac, and clippy is clean with `--all-targets`. CI runs on the pull request; check there before merging.

**None of the 4 new rows is verified.** Fill in [docs/verify/TASK-004b.md](../verify/TASK-004b.md).

## What was done

1. **UP buyer on GeM.** The engine warns if the draft ATC asks micro and small enterprises, or recognised startups, for EMD. The source is UP's GeM order of 26 November 2024, para 43, page 13. It applies to bids from that date. The exemption is also shown beside the EMD figure.
2. **`adopts_gfr` for UP.** True on GeM only, false outside GeM. The data already said this, and an existing test covers it, so nothing changed.
3. **CI** now runs `cargo clippy --locked --all-targets -- -D warnings`.
4. **To check.** EMD-12 and MSE-01 carry the owner's question: "Does the exemption apply only to enterprises registered in UP, or with a specific registration?" It is also in the [TASK-004 sheet](../verify/TASK-004.md).

## One row added beyond the request

ATC-17: GTC 1.29 exempts recognised startups from EMD for every buyer on GeM. "EMD from recognised startups" is a new item that a department can list. Without this row, a central buyer who lists it would see no warning. A UP buyer sees both warnings, one from the GTC and one from the State order.

## Rows to verify

| Id | Rule | Document | Para | Page |
| --- | --- | --- | --- | --- |
| EMD-14 | Duly registered micro and small enterprises, and recognised startups, are exempt from EMD | UP GeM order 57/18-2-2024-97(L.U.)/2016 | 43 | 13 |
| MSE-05 | The ATC must not ask duly registered micro and small enterprises for EMD | UP GeM order 57/18-2-2024-97(L.U.)/2016 | 43 | 13 |
| MSE-06 | The ATC must not ask recognised startups for EMD | UP GeM order 57/18-2-2024-97(L.U.)/2016 | 43 | 13 |
| ATC-17 | The ATC must not ask DPIIT-recognised startups for EMD | GeM GTC 4.0, version 1.29 | 4(xiii)(m)(ii), and Note 1 on page 22 | 21 |

## Test results

`engine/tests/outside_gem.rs` has 4 new tests: both warnings for a UP buyer, the citation once a row is verified, no effect on central buyers or on bids before the order, and the note beside the EMD figure. They failed before the rows were added.

## Files changed

- `data/terms.json`: 4 rows and 3 `to_check` notes. The engine code did not change.
- `engine/tests/outside_gem.rs`, `.github/workflows/ci.yml`, `docs/`.

## Known limits

- A UP buyer still sees GeM's general note that State buyers may ask small enterprises for EMD. The State's exemption is shown right below it.
- What the ATC asks for is entered by the department. It is not read from the text.

## For the owner's check on registration

GTC 1.29, para 4(xiii)(m)(i), page 21, lets a State buyer exempt only small enterprises from its own State, if the ATC says so. Otherwise eligible ones from all States are exempt. UP's para 43 says "registered as per the rules" and names no State.

## Review

An independent review found no fault in the rows, code or tests. It asked for the list below.

## Decisions for the owner

1. **Keep ATC-17?** It was not requested. Recommended: okay.
2. **The startup turnover condition.** The GTC says a startup's turnover must be within the limit of its certificate or the DPIIT scheme. Should the message of ATC-17 say so? Recommended: okay.
3. **The four rows** in the verification sheet: okay or not okay, one by one.
