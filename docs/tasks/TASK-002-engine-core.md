# TASK-002 — Engine core: tiers, PQ formulas, rule checks (Phase 1 start)

**Goal:** a tested Rust engine that turns budget and quantity into the tier and every PQ figure, and flags rule problems in figures and text. No AI, no Word output yet.

**Starting point (draft, not yet built or tested):**

- `data/tiers.json`, `procurement_types.json`, `modules.json`, `formulas.json`, `rules.json`: seed data from the spec.
- `engine/`: Rust crate `nivid-engine` (`src/lib.rs` with `Data::load`, `tier`, `compute`, `check_figures`, `check_text`; `src/main.rs` with the CLI commands `compute` and `check-text`).

## Steps

1. **Read first:** `CLAUDE.md` and the spec sections "Formula engine and rule checker" and "Procurement types, GeM categories and document tiers". Review the seed data against the spec and list anything that doesn't match. Don't change the ratios without the owner's approval.
2. **Build:** `cd engine && cargo build`. Fix compile errors without changing behaviour.
3. **Golden tests.** Add `engine/tests/golden.rs`. Expected figures come from the owner's final Madhyamik table (December 2026):

| Bid | Value (Rs. Cr) | Qty | Bidder turnover | Exp. qty 1/2/3 | Exp. value 1/2/3 (Rs. Cr) | OEM turnover (ratio) | OEM supply |
|---|---|---|---|---|---|---|---|
| ICT Type-A | 32.00 | 500 | 16.0 | 400 / 250 / 200 | 25.50 / 16.0 / 12.50 | 128 (4×) | Desktop 2,800; IFP 400 |
| ICT Type-B | 7.065 | 157 | 3.50 | 125 / 80 / 60 | 5.50 / 3.50 / 2.80 | 28 (4×) | Desktop 500; IFP 125 |
| ICT Type-C | 11.95 | 478 | 6.00 | 380 / 240 / 190 | 9.50 / 6.00 / 4.80 | 48 (4×) | Desktop 750; TV 380 |
| Smart Class | 26.58 | 2,215 | 13.00 | 1,770 / 1,100 / 900 | 21.00 / 13.00 / 10.50 | 53 (2×) | IFP 1,700 |

   - The owner rounded by hand, so the test allows a tolerance: computed values within 5% for values in crore, and within 10% for quantities under 200. List every figure that differs, so the owner can decide whether to change the rounding rules in `formulas.json`.
   - Desktop counts per bid are not in the table. Ask the owner, or work them back from the OEM supply figure (supply ÷ 0.8) and mark them as assumed.
   - Tier checks: 32 Cr → T5, 7.065 → T4, 11.95 → T5, 26.58 → T5, 0.8 → T1, 2.5 → T2, 4 → T3.
4. **Rule tests:**
   - `check_figures`: OEM turnover at 4× gives R003 (record a reason) but not R002. At 5× it gives R002. Cumulative quantity below the single work order gives R004.
   - `check_text`: these lines from the `_XX` RFPs must be flagged:
     - "Wireless Keyboard & Mouse (Should be removed)" → R009
     - "…Limited Liability Partnership Act, 2008; or |" → R011
     - "with any any Central" → R010
     - a line containing Hindi text → R012, with blocks_publish true
     - "…cumulative work order of 250 quantities … And b) …" → R013
   - Clean English text gives no findings.
5. **Run** `cargo test` and `cargo clippy`. Both must pass with no warnings.
6. **Report** in `docs/reports/engine-core-YYYY-MM-DD.md`: the test results, the figure differences table from step 3, and open questions for the owner.

## Done when

- `cargo test` passes on the Mac, and on Windows if a Windows machine is available.
- The owner has reviewed the differences table and approved or changed the rounding rules.
- Nothing outside `engine/` and `data/` is changed except the new report.
