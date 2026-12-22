# Department profile, 23 December 2026 (TASK-005)

A department can now enter its details once, in a file, and the engine uses them. It also says what kind of body it is, which decides whether GFR binds it. All 173 tests pass on the Mac, and clippy is clean. CI runs the same checks on Windows, Mac and Linux; check it on the pull request before merging.

## What was done

- **Profile file:** name, rule set, entity type, office, address, logo, header, footer, watermark, officers, signature blocks, title format and starting ratios. Only the name and rule set are required. Anything else that is missing is listed.
- **Ratios:** the project's ratio first, then the department's, then the standard table. OEM turnover cannot be set in the profile.
- **Officers:** the designation is always printed, and the name only if ticked. Names never appear in errors, notes, findings or debug output.
- **Commands:** `nivid-engine profile check <file>`, and `--profile <file>` for `compute` and `terms`.

## Entity type

| Buyer | GFR and central manual rows |
| --- | --- |
| Government department | As its rule set says: they bind Central departments, and UP departments on GeM only |
| PSU or company, society, autonomous body, local body | Suggestions only |
| The same bodies, if the profile records an adopting order | They bind, for bids from the order's date and on the order's route |
| No entity type given | Listed as missing. Treated as a department, and the engine says so |

The values are in `data/terms.json`, for each entity type and rule set. **Their source is your decision of 23.12.2026, not a government document.**

If the project and the profile name a different rule set, entity type or adopting order, the engine refuses and does not choose.

## Test results

- `engine/tests/profile.rs` has 55 tests and covers all 24 cases in the task.
- Without a profile, old and new versions gave the same output in 2,160 comparisons before the review fixes, and in 48 more after them. In 672 of the 2,160, both versions refused the input.
- The review planted 20 mistakes in a copy. The tests missed 11, so tests were added, and all 11 are now caught.

## Problems found and fixed

The independent review found no serious fault. These small ones are fixed:

- A file saved by some Windows editors, with a hidden mark at the start, was refused.
- A blank logo was treated as an error, not as missing.
- An adopting order with no effect was not mentioned when it was in the project file.
- Officers' names could have reached a future debug log.
- Very long decimal ratios could change in the last digit on saving.

## Files changed

- `engine/src/profile.rs` (new), `precedence.rs`, `terms.rs`, `lib.rs`, `main.rs`, `engine/Cargo.toml` (one option of a package already used).
- `data/terms.json`: entity types. No rule row changed. `data/profile.json` (new): logo limit of 1,024 KB.
- `engine/tests/profile.rs` (new), and the task, report and status files.

There are no new rule rows to verify.

## Known limits

- **The profile file is not encrypted.** Use test details only until the encrypted database is built.
- Hindi text in a profile is reported by `profile check` only. The publish step, which is not built yet, must run the same check.
- A title placeholder the engine does not know is repeated in the error. If someone types a person's name there in small letters, it will show.
- The Word output does not use the profile yet.

## Decisions for the owner

1. **Central policy orders for PSUs and societies.** Orders such as the MSE and Make in India orders share level 2 with GFR. When they are added, they would only suggest to a central PSU, but some may bind PSUs by their own terms. Recommended: decide each one when it is added, from its own text. Okay?
2. **UP bodies on GeM.** The subject of UP's GeM order of 26.11.2024 (page 1, my translation from Hindi) is purchases by the State's government departments and the institutions under them. So it may cover some autonomous bodies and PSUs. As you asked, they are set to false. Keep it so? Recommended: okay, until you confirm which bodies the order covers.
3. **State rules for other bodies.** UP's own orders still bind a UP society, PSU or local body. For example, it is warned when no approval is recorded for buying outside GeM. Is that right? Recommended: okay for now.
4. **Logo limit of 1,024 KB.** The figure is my choice, to keep Word files small. Okay?
