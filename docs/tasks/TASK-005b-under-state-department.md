# TASK-005b — Bodies under a State department

**Status: approved by the owner on 23.12.2026.** Asked for by the planning chat on the relay pull request (#5), item 2.

**Goal:** a UP society, autonomous body or PSU that is under a State department follows UP's GeM order of 26.11.2024 on GeM, including its adoption of GFR.

**Source:** the order's subject (page 1) is purchases by the State's departments and the institutions under them. Para 1 (page 2) adopts GFR 2017 and the central manuals for purchases on GeM. The order does not define "institutions under them" on those pages, so the profile must say it.

## Behaviour

- **Two profile fields:** `under_state_department` (true or false) and `state_department` (the department's name). True without a name is refused, and so is a name with false. The same holds in a project file.
- **When true:** GFR and central manual rows bind as they do for a department of that State: on GeM only, and for bids from the date of the order.
- **When false or missing:** `adopts_gfr` stays false, those rows only suggest, and the missing details list it.
- **Which bodies:** data, in each rule set of `data/terms.json`. Today: UP societies, autonomous bodies and PSUs. Local bodies are not included, because the owner has not decided on them.
- **Any other buyer:** the field has no effect, and the engine says so.

## Tests that must pass

| # | Case | Expected |
| --- | --- | --- |
| 1 | UP society, autonomous body, PSU; true; on GeM | GFR rows bind, the same findings as a UP department |
| 2 | The same, outside GeM | GFR rows only suggest |
| 3 | False, or missing | GFR rows only suggest, and it is listed as missing |
| 4 | True, but no department named | Refused |
| 5 | UP local body; a department; no entity type; any central buyer; true | No effect, and the engine says so |
| 6 | A bid before the order's date | GFR rows only suggest |
| 7 | The setting removed in a copy of the data | GFR rows only suggest. No body or State is named in the code |
| 8 | The setting placed in a central rule set | Loading fails |
| 9 | Project and profile disagree | Refused. The engine does not choose |
| 10 | Hindi in the department's name | R012 finding that blocks the publish copy |
| 11 | Neither field given | Old profiles and projects give the same results |

## Done when

- Every test passes, clippy is clean, and CI is green on Windows, Mac and Linux.
- The report is in `docs/reports/` and the pull request is open.
