# TASK-005 — Department profile

**Status: approved by the owner on 23.12.2026, with the entity type added.**

**Goal:** a department enters its details once, and every later document uses them.

**Why this is next:** the spec lists Phase 1 as department profile, intake, type and route, templates by tier, Word output with comments, and publish copy. The profile comes first, and it is step 1 of the user journey. The Word output needs its name, logo, header, footer and signature blocks.

**Read first:** `docs/SPEC.md`, sections "User journey" (step 1), "Core modules and data model", "Reference comments and output files" and "Languages".

## What the profile holds

| Field | Notes |
| --- | --- |
| Department name, office, address | Name is required |
| Rule set | Required. One of the rule sets in `data/terms.json`, such as central or a state. It decides which rules apply |
| Entity type | Government department, PSU or company, registered society, autonomous body, or local body. If it is missing, the buyer is treated as a department, and the engine says so |
| Order that adopts GFR | Optional, for bodies other than departments. Document and date are required; para, page and route are optional |
| Logo | Optional. PNG or JPEG file |
| Header and footer text | Optional |
| Watermark text | Optional. Off by default |
| Officers | Name, designation, office. Name is optional, designation is required |
| Signature blocks | An ordered list that points to officers |
| RFP title format | Text with placeholders, such as `{department}`, `{title}` and `{quantity}` |
| PQ ratio settings | Optional. The department's own starting ratios, by formula id |

## Behaviour

- **Ratios:** the project's ratio is used first, then the department's, then `formulas.json`. The rule checks still run on the result.
- **OEM turnover:** the profile cannot set it. The owner decided that it is chosen while each RFP is prepared. The same holds for any formula with no default ratio.
- **`adopts_gfr`** stays in `data/terms.json`. A department follows its rule set and cannot change it.
- **Other bodies:** a PSU, society, autonomous body or local body has `adopts_gfr` = false in the data, for each rule set, with a source. GFR and central manual rows then show as suggestions, never warnings. If the profile records the order or manual that adopts GFR, those rows bind, for bids from the order's date and on the order's route.
- **A recorded order for a department** has no effect, and the engine says so.
- **English only:** non-English text in a profile field is flagged by the existing rule R012, and blocks the publish copy.
- **Missing details:** only the name and rule set are required. Anything else that is missing is listed, so the user knows what a document will leave out.
- **Private:** the profile stays on the machine. Officers' names never go to logs, error messages or the gateway.
- **No department is named in code or data.** Tests use made-up departments.
- **Officers' names in print:** the designation is always printed. The name is printed only if the department ticks it.

## Steps

1. Failing tests for the table below.
2. The profile model, loading, checking and saving in `engine/src/profile.rs`.
3. Department ratios used in `compute`, between the project's and the table's.
4. Command line: `nivid-engine profile check <file>` lists errors, warnings and missing details. `compute` and `terms` accept `--profile <file>`.
5. Review, report and pull request. Stop.

## Tests that must pass

| # | Case | Expected |
| --- | --- | --- |
| 1 | A full profile is saved and loaded again | Nothing is lost or changed |
| 2 | No name, or no rule set | Refused, and the message says which field |
| 3 | A rule set that is not in `terms.json` | Refused |
| 4 | Only a name and a rule set | Accepted. The missing details are listed |
| 5 | A signature block that points to an officer who is not listed | Refused |
| 6 | An unknown placeholder in the title format | Refused, and the message names it |
| 7 | The title format is filled for a project | Every placeholder is replaced |
| 8 | Hindi text in the name, header or designation | R012 finding that blocks the publish copy |
| 9 | A department ratio, and none in the project | The department's ratio is used |
| 10 | A ratio in both | The project's ratio is used |
| 11 | A department ratio above its warning limit | The existing warning appears |
| 12 | A department ratio for OEM turnover, or for an unknown formula | Refused |
| 13 | The project and profile name different rule sets | Refused. The engine does not choose |
| 14 | A logo that is not really a PNG or JPEG, or is above the size limit | Refused. The size limit is in `data/` |
| 15 | No profile is given | `compute` and `terms` give the same results as today |
| 16 | An error in a profile with officers | The message does not show an officer's name |

| 17 | A society with `adopts_gfr` = false | A GFR row is a suggestion, not a warning |
| 18 | A society that records an adopting order | GFR rows bind. Not before the order's date, and not on another route |
| 19 | No entity type | Listed as missing. The buyer is treated as a department, and the engine says so |
| 20 | A central PSU, and a department of the same rule set | GFR rows are suggestions for the PSU and bind the department |
| 21 | An unknown entity type | Refused |
| 22 | A department that records an adopting order | No effect, and the engine says so |
| 23 | Signature lines | Designation always. Name only if ticked |
| 24 | The real data | Every body other than a department has a value and a source for every rule set |

## Interface

Kept small, so that nothing changes when no profile is given: the profile fills in the project, and the existing checks run on the result.

- `Profile::load(&Data, &Path) -> Result<Profile, String>` and `save(&self, &Data, &Path) -> Result<(), String>`. Both refuse a profile with errors.
- `errors(&self, &Data, folder: &Path) -> Vec<String>`: everything that is wrong. `folder` is where the logo path starts.
- `review(&self, &Data) -> Review { findings: Vec<Finding>, missing: Vec<String>, notes: Vec<String> }`.
- `apply(&self, &Data, &Project) -> Result<Applied { project: Project, notes: Vec<String> }, String>`.
- `title(&self, title: &str, &Project) -> Option<String>` and `signature_lines(&self) -> Vec<Vec<String>>`.
- `Profile` fields: `name`, `rule_set`, `entity_type`, `gfr_adoption`, `office`, `address`, `logo`, `header`, `footer`, `watermark`, `officers` (`id`, `name`, `designation`, `office`), `show_officer_names`, `signature_blocks` (`officer`), `title_format`, `ratios`.
- `Choices` gets `entity_type` and `gfr_adoption`, both optional.
- Data: `entity_types` and, in each rule set, `entities` in `data/terms.json`; the logo limit in `data/profile.json`.

## Not in this task

- The screen for entering the profile. This task is the engine part only.
- Putting the profile into a Word file. That comes with the Word output task.
- Intake, type and route.
- Licensing and multiple users.

## Done when

- Every test above passes, and all earlier tests still pass.
- `cargo test` and `cargo clippy --all-targets -- -D warnings` are clean on Windows, Mac and Linux in CI.
- The report is in `docs/reports/` and the pull request is open.

## Owner's decisions, 23.12.2026

1. **Storage:** a plain JSON file now. The encrypted database gets its own task, before intake saves real projects. Until then, test details only.
2. **Department ratios:** allowed, except for OEM turnover.
3. **Officers' names:** designation always, name only if ticked.
4. **Entity type:** added, as described above.
