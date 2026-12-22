# Engine core, 23 December 2026 (TASK-002)

The engine now works out the tier and every PQ figure, and checks figures and text. All 32 tests pass on the Mac and `cargo clippy` gives no warnings. It has not been tested on Windows. No limit was changed. The only ratio changed is OEM turnover, which now has no default (owner's decision). Default rounding is unchanged; rounding down is an option that is off by default (section 6).

## 1. Test results

| Test file | Tests | Result | Covers |
| --- | --- | --- | --- |
| `engine/tests/golden.rs` | 5 | pass | 39 figures from the four December 2026 bids, 13 tier checks, findings raised on the golden bids, optional round-down |
| `engine/tests/general.rs` | 4 | pass | OEM turnover has no default, any item name works, no department or bid named in the engine or data |
| `engine/tests/rules.rs` | 23 | pass | R002, R003, R004, R009 to R015, clean text, bad rule data |

Run with `cd engine && cargo test`. Toolchain: Rust 1.100.1.

## 2. Figures that differ from the owner's table

30 of 39 figures match exactly. These 9 differ, all within the allowed tolerance.

| Bid | Figure | Exact | Engine | Owner | Difference |
|---|---|---|---|---|---|
| ICT Type-A | bidder_exp_val_3 | 12.800 | 13 | 12.5 | +4.0% |
| ICT Type-B | bidder_exp_qty_3 | 62.800 | 65 | 60 | +8.3% |
| ICT Type-B | oem_turnover | 28.260 | 28.5 | 28 | +1.8% |
| Smart Class | bidder_turnover | 13.290 | 13.5 | 13 | +3.8% |
| Smart Class | bidder_exp_qty_2 | 1107.500 | 1110 | 1100 | +0.9% |
| Smart Class | bidder_exp_qty_3 | 886.000 | 890 | 900 | -1.1% |
| Smart Class | bidder_exp_val_1 | 21.264 | 21.5 | 21 | +2.4% |
| Smart Class | bidder_exp_val_2 | 13.290 | 13.5 | 13 | +3.8% |
| Smart Class | oem_supply_qty_cum:ifp | 1772.000 | 1770 | 1700 | +4.1% |

- Tolerance: 5% for crore values and 10% for quantities under 200, as the task says. The task gives no limit for larger quantities, so the tests use 5%.
- **Assumed desktop counts:** 3,500 (Type-A), 625 (Type-B) and 938 (Type-C) were worked back from the OEM supply figure. Those three supply figures match because of that, so they prove nothing yet.
- IFP and TV counts are taken as the bid quantity.

## 3. Fixed in the draft

| Problem | Fix |
| --- | --- |
| Every text check crashed. The R010 pattern used a feature the Rust regex library does not have. | R010 is now a `repeated_word` check.  |
| A figure at an approved limit could be reported as over it. Type-B at 4 times is Rs. 28.26 Cr, rounds to Rs. 28.5 Cr, and raised R002. The owner's own Type-C figure (Rs. 48 Cr) did too. | A figure may equal the limit after normal rounding. The next step up is still flagged. |
| A bad pattern in `rules.json` crashed during a check. | It is now refused when the data loads, with the rule number. |
| "Annexure XX", "Form XX" and the list numbers "xx)" and "XX." were flagged as leftover notes (R009). | They are now ignored. "Rs. XX", "GEM_XX" and "XX.09.2026" are still flagged. |
| A normal list line ending "; or" was flagged (R011). | It is flagged only if no matching list item, or rest of the sentence, follows. A table cell ending "; or" is still flagged. |
| The wrong-type clause check (R014) did nothing. | It now works on draft text, for example `check-text --type goods draft.txt`. Without a type, the tool says the check was skipped. |
| "[insert ...]" blanks inside bidder forms were flagged. | They now have their own rule, R015, which allows them inside a form (owner's decision). Elsewhere they are still high severity. "Rs. XX" and other notes are flagged everywhere. |
| OEM turnover defaulted to 4 times. | There is no default. It shows as "to be set", with the usual choices 2 and 4 times, until it is set during RFP preparation. |
| The engine and data described labs, desktops and the Madhyamik bids. | The wording is now general. Real bids appear only in the golden tests. |
| A mistyped or unknown ratio was ignored. | The command line now stops with a clear message. |

A form starts at a heading such as "Annexure-D Bid Form", "Form No. 5", "Format-3" or "Integrity Pact", and ends at the next annexure, section or chapter heading.

Changes in `data/`: the new R015, R009, R010 and R011 in `rules.json`; the new `tag_patterns` in `procurement_types.json`; and in `formulas.json`, no OEM turnover ratio and a new `round_down_margin`, used only by the optional round-down.

### Trial on real text

The previous and new versions were run on 240 ATC files from GeM Intelligence (120 goods, 120 services). The goods and services labels are GeM's own. The numbers are findings.

| Rule | Goods before | Goods now | Services before | Services now |
| --- | --- | --- | --- | --- |
| R009 leftover note | 27 | 6 | 51 | 29 |
| R015 "[insert ...]" outside a form | in R009 | 1 | in R009 | 5 |
| R011 hanging "or" | 4 | 4 | 7 | 3 |
| R014 wrong-type clause | 0 | 27 (15 files) | 0 | 24 (11 files) |

All six R015 findings were read by hand. Five are blanks the department left. One is a false alarm: a bidder's "Work Experience" annexure whose title does not say it is a form. For the other rules only a sample was read. This is not a measured accuracy.

## 4. Seed data against the spec

| Item | Spec | Seed data or engine |
| --- | --- | --- |
| Wrong-type clauses (R014) | Warn, for example EPF/ESIC in goods | Works for the types with excluded clauses. `software` and `rate_contract` have none listed, so nothing is flagged for them |
| EMD, PBG, payment, RA | From the rule table | No formulas or rules yet |
| Other checks in the first set | Annexure numbers and cross-references, single-OEM or discontinued specs, MII class | No rules yet |
| Rule dates | Each rule has an effective date and a reference clause | One date per file. Most rules have no reference |
| OEM turnover | 2 or 4 times, the department's choice | No default. Set during RFP preparation |
| OEM limits | One place | Also in `formulas.json` (`reason_required_above`, `warn_above_ratio`), which the engine does not read |
| Tier pages | T0 one page. T5 no page count | T0 1 to 2 pages. T5 30 to 120 pages |
| Types and modules | 7 types, 8 modules | Match |
| Default ratios and tier cut-offs | As in the spec | Match |

## 5. Known limits of the checks

Seen in the tests, the trial or a direct run of the engine.

| Input | Result |
| --- | --- |
| "[insert ...]" in a bidder annexure whose title has no word such as form, format, undertaking or certificate | Wrongly flagged by R015 |
| "[insert ...]" after a bidder form, with no new annexure, section or chapter heading in between | Missed by R015, which thinks the form is still going on |
| Codes such as "INVxxxxxxx" or "3XXX series" | Flagged by R009 |
| A list with no numbers or bullets, where the next item starts with a capital letter | Still flagged by R011 |
| "EPF is not required" | Flagged by R014, which looks for the term, not its meaning |
| "and b)" on the line after the quantity test | Missed by R013, which reads one line at a time |
| Chinese or Russian text | Missed by R012, which knows Indian scripts and Urdu only |
| Bid value below zero | The engine stops with an error |

## 6. Questions for the owner

1. **Rounding of crore values: decided.** The owner asked for it to be optional. It is off by default and turned on per project (`round_down`, or `--round-down` on the command line). The owner's figures mostly round down. This rule matches all 20 crore figures in the table, against 15 now: "keep a figure already on a step; otherwise round down, unless the next step is within 0.5%". It is fitted to these four bids only, and it was not tried on quantities.
2. **OEM turnover: decided.** No default. It is set during RFP preparation.
3. **General, not specific: decided.** The engine must work for any department and purchase. The assumed desktop counts and the Smart Class supply figure (1,700 against 1,772) affect only the golden tests, so they no longer block anything.
4. **"[insert ...]" blanks: decided.** Allowed inside bidder forms only.
