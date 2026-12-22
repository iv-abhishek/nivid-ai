# TASK-005 — Department profile

**Status: draft, waiting for the owner's approval. Nothing is built.**

**Goal:** a department enters its details once, and every later document uses them.

**Why this is next:** the spec lists Phase 1 as department profile, intake, type and route, templates by tier, Word output with comments, and publish copy. The profile comes first, and it is step 1 of the user journey. The Word output needs its name, logo, header, footer and signature blocks.

**Read first:** `docs/SPEC.md`, sections "User journey" (step 1), "Core modules and data model", "Reference comments and output files" and "Languages".

## What the profile holds

| Field | Notes |
| --- | --- |
| Department name, office, address | Name is required |
| Rule set | Required. One of the rule sets in `data/terms.json`, such as central or a state. It decides which rules apply |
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
- **`adopts_gfr`** stays in `data/terms.json`. A department cannot change it.
- **English only:** non-English text in a profile field is flagged by the existing rule R012, and blocks the publish copy.
- **Missing details:** only the name and rule set are required. Anything else that is missing is listed, so the user knows what a document will leave out.
- **Private:** the profile stays on the machine. Officers' names never go to logs, error messages or the gateway.
- **No department is named in code or data.** Tests use made-up departments.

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

## Not in this task

- The screen for entering the profile. This task is the engine part only.
- Putting the profile into a Word file. That comes with the Word output task.
- Intake, type and route.
- Licensing and multiple users.

## Done when

- Every test above passes, and all earlier tests still pass.
- `cargo test` and `cargo clippy --all-targets -- -D warnings` are clean on Windows, Mac and Linux in CI.
- The report is in `docs/reports/` and the pull request is open.

## Decisions for the owner

1. **Where is the profile stored?** The spec's stack is an encrypted SQLite database.
   - **A (recommended):** a plain JSON file now. The encrypted database gets its own task, before intake saves real projects. This keeps the task small, but until then the profile is not encrypted, so use test details only.
   - **B:** build the encrypted database in this task. It is a larger task, and encryption must be tested on Windows.
2. **Department ratios:** may a department set its own starting ratios, except for OEM turnover? The spec says yes. Recommended: okay.
3. **Officers' names:** print the name and designation in signature blocks, or only the designation? Recommended: designation always, and the name only if the department ticks it. The spec wants no personal metadata in the publish copy, and visible names are a separate choice.
