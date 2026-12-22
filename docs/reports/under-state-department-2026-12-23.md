# Bodies under a State department, 23 December 2026 (TASK-005b)

A UP society, autonomous body or PSU can now say in its profile that it is under a State department. UP's GeM order of 26.11.2024 then covers it on GeM, so GFR and the central manuals bind it there. The owner approved this on 23.12.2026.

## What was done

- **Two profile fields:** `under_state_department` (true or false) and `state_department` (the name). True without a name is refused, in a profile and in a project file. So is a name with "false".
- **Which bodies are covered is data,** in `data/terms.json`, with the order, para 1 and page 2. The code names no body, State or order.

| Buyer in UP | GFR and central manual rows |
| --- | --- |
| Society, autonomous body or PSU, under a named State department, on GeM | Bind, as for a UP department, for bids from 26.11.2024 |
| The same, outside GeM | Suggestions only |
| The same, with false or no answer | Suggestions only, and listed as missing |
| Local body | Suggestions only. The field has no effect, and the engine says so |

An adopting order recorded in the profile still works as before.

## Test results

- 189 tests pass on the Mac and clippy is clean. 16 tests are new and cover all 11 cases in the task.
- CI runs the same checks on Windows, Mac and Linux; check it on the pull request.

## What the review found

- GFR could bind when a project file ticked the box but named no department. It is now refused.
- The tests missed 3 of 12 planted mistakes. Tests were added for them.
- In 192 comparisons of the first version with the one before, results for projects did not change when the new fields were not used. The only difference, in 12 profile checks, was the new line that lists the State department as missing. After the fixes, 24 more project comparisons showed no difference.

## Files changed

- `data/terms.json`: the setting for three kinds of body. No rule row changed.
- `engine/src/profile.rs`, `precedence.rs`, `terms.rs`; `engine/tests/profile.rs`.
- The task file, this report and `docs/STATUS.md`.

## Known limits

- The order does not define "institutions under them" on the pages read (1 and 2). The engine relies on what the profile says and cannot check it.
- Para 4(i) on page 2 mentions institutions and autonomous bodies under departments, for registering on GeM. That supports the reading, but it is not a definition.
- Hindi in the department's name is flagged in a profile, but not in a project file. Nothing prints the name from a project file today.

## Decision for the owner

1. **Local bodies:** should the order cover a local body that is under a State department? They are left out for now. If yes, it is a one-line change in the data.
