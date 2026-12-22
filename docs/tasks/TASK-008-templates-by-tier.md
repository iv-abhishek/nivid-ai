# TASK-008 — Templates by tier

**Status: draft, 23.12.2026, with the owner's four decisions. Nothing is built. The build waits for the merge of pull request #9 (TASK-R1) and the planning chat's answers below.**

**Goal:** from a project, its tier, type and modules, the engine puts together a structured draft of the bid document: the right sections, in order, with every blank filled or listed as missing.

**Read first:** `docs/SPEC.md`, "Procurement types, GeM categories and document tiers" and "Core modules and data model"; `data/templates/master-skeleton.json`; `docs/research/clause-candidates.md`.

## What the skeleton gives us today

Counted from the skeleton on 23.12.2026. "Core" means sections that need no module.

| Tier | Core sections | Of these, forms for the bidder | Filled by one of the first ten clauses | Slots | Slots that today's inputs can fill, about |
| --- | --- | --- | --- | --- | --- |
| T0 | 4 | 0 | 1 | 8 | 4 |
| T1 | 28 | 5 | 2 | 58 | 26 |
| T2 | 61 | 10 | 7 | 99 | 29 |
| T3 | 81 | 17 | 9 | 112 | 30 |
| T4 | 97 | 23 | 9 | 116 | 30 |
| T5 | 99 | 23 | 9 | 119 | 30 |

Modules add up to 24 more sections. All 123 together hold 160 different slots.

**What this means**

- **Most sections will have no text at first.** With ten clauses, a T5 draft has 99 core headings and nine with clause text. The draft must say so plainly and never fill the gap with invented text.
- **Goods and turnkey only.** All 12 RFPs were for goods or turnkey work. The skeleton has no sections for scoring by quality and cost, service charge, call-off orders or source escrow.
- **T0 lacks a requirement note.** The spec asks for one, with a specification and the ATC. The skeleton has neither the note nor an ATC section.
- **The module "Warranty beyond standard" has no section.**
- **T2 may be too long.** Sixty-one sections with ten forms are unlikely to fit in 6 to 10 pages.

## Behaviour

- **Choosing sections:** a section is used if it fits the tier, the type and the modules. A smaller tier drops sections. It never shortens a clause by rewriting it.
- **Order and numbers:** the order comes from the skeleton. The engine gives the numbers, so a dropped section leaves no gap. Text refers to a section or annexure by its id, never by a typed number. The engine writes the number.
- **Annexures:** a form is added only if a section that is used refers to it. Every form in the list is mentioned in the body.
- **Slots:** each slot names where its value comes from: profile, intake, project, rule table, formula or the user. A slot with no value is shown as `[Missing: name]` and is listed. It is never guessed.
- **Figures** come from the formula engine and the project. A template holds no number of its own.
- **Rules:** each section lists the rows that apply to it. Only rows that apply to this buyer and route are kept. The existing checks run on the finished draft.
- **Points that GeM's terms cover:** on GeM, such a section holds one line that points to the GTC. The full clause is used only if the department chooses it, and the checks then compare it with the GTC rows. Outside GeM the full clause is always used, because the GTC does not apply there.
- **Which points are covered** is data: each such section names its GTC row. With no row, the engine does not claim that the GTC covers the point. It shows "[Check: GTC cover not confirmed]" and lists it. The line gives no para until the row is verified.
- **A section with no clause yet** shows its heading and "[Text not written yet]", and is listed.
- **Unverified clauses** are marked "not verified" in the draft, with no citation. They block the publish copy until the owner verifies them.
- **Command:** `nivid-engine draft <project> --profile <file>`, as Markdown or `--json`. No Word file yet.

## Data

| File | Holds |
| --- | --- |
| `data/templates/sections.json` | The sections, from the skeleton. Adds to each: the types it fits, whether all or any of its modules are needed, the forms it refers to, its clause ids. `seen_in` stays in the research file |
| `data/templates/slots.json` | Each slot once: label, kind of value, source, and the question to ask if it is missing |
| `data/clauses.json` | Clause text with slots, source, version, types, `verified`: false. The ten first drafts |

- **T0** gets its own short template: requirement note, specification, delivery, warranty and a short ATC.
- **Clause wording** is written new for the product, with slots. No sentence is copied from an RFP. The source label, such as "S1, Part 1", stays in the research file.
- **No new limit** is added to a clause. A rate, cap or period is a slot.

## Steps

1. Failing tests for the table below.
2. Section, slot and clause data. A check that every id, slot and form exists.
3. Choosing, numbering and cross-references.
4. Filling slots, and the lists of what is missing.
5. The ten clauses, by the rules agent, and a verification sheet for the owner.
6. Markdown and JSON output. The checks of TASK-007 run on it.
7. Independent review, report, pull request. Stop.

## Tests that must pass

| # | Case | Expected |
| --- | --- | --- |
| 1 | The same project in each tier | Exactly the sections of that tier, in order, numbered with no gap |
| 2 | Each tier compared with the next larger one | A smaller tier has no core section that a larger one lacks, T0 apart |
| 3 | T0 | Its five parts only, no annexures, and a word limit that fits two pages |
| 4 | T5 with every module | Every skeleton section that fits the type |
| 5 | T5 goods with no module | No section that belongs to a module |
| 6 | A small project with one detail module | Only that module's sections are added, at the depth of the tier |
| 7 | Goods, and then turnkey | No manpower or labour clause in goods. R014 finds nothing |
| 8 | A type with no template yet | A clear message. No goods template in its place |
| 9 | A section with a module that is not ticked | Left out, and nothing refers to it |
| 10 | Every form in the annexure list | Mentioned in the body. R016 finds nothing |
| 11 | A slot with a value in the profile, the project and a formula | Filled, and equal to its source |
| 12 | A slot with no value | `[Missing: …]`, listed, with the question to ask |
| 13 | EMD, PBG, warranty and delivery | The same everywhere. R017 and R018 find nothing |
| 14 | A draft with a missing slot or unwritten text | The publish copy is blocked |
| 15 | A clause that is not verified, and the same clause verified in a copy of the data | Marked, with no citation, and the publish copy is blocked. Then neither |
| 16 | An unknown slot, clause, form or module in the data | Loading fails and names it |
| 17 | The templates and clauses | Contain no figure, buyer, place, brand or RFP name |
| 18 | A buyer outside GeM | No GeM-only section or row |
| 19 | A point with a GTC row, on GeM and then outside it | One line that points to the GTC, then the full clause |
| 20 | The same point on GeM, with the department's own clause chosen | The full clause, checked against the GTC row |
| 21 | A point marked as covered, with no GTC row | The cover is not claimed. It is listed as not confirmed, and blocks the publish copy |
| 22 | All earlier tests | Still pass |

## Not in this task

- Word output, page counts and layout (TASK-W1). Until then a word count stands in for pages.
- Clauses beyond the first ten, and rows for the 17 sections with none. This includes new GTC rows, such as force majeure and disputes. They belong to the rule task.
- Legal comments (TASK-L1). The court and seat stay missing slots until its defaults are built.
- Encrypted storage. Use test projects only.

## Decided by the owner

1. **Clauses you have not verified:** decided, 23.12.2026. They may appear in a draft, marked "not verified". They block the publish copy.
2. **Points that GeM's terms already cover:** decided, 23.12.2026. On GeM, the draft points to GeM's terms. It adds a clause only where the department wants something tighter or different.
3. **Tiers in the skeleton:** decided, 23.12.2026. Accepted as a start. They are corrected when page counts are known.
4. **New data files** for sections, slots and clauses: decided, 23.12.2026. Okay. No clause is marked verified.

## For the planning chat

1. **Types:** build goods and turnkey now, and give a clear "no template yet" for the rest? The work order lists six types, but the 12 RFPs show only these two. Templates for the others would be invented. Recommended: yes, with software, manpower, services and consultancy as a next task once there are sources for them.
2. **"T5 includes every T5 skeleton section":** read as "every section that fits the type, with all modules on". Otherwise a goods bid would carry software clauses. Recommended: yes.
3. **Next clauses:** the first ten fill only two of T1's 28 core sections. After them, draft what T1 and T2 need, since every larger tier needs it too. Recommended: yes.
4. **Not found in the RFPs:** the requirement note and ATC for T0, and the extended warranty section, come from the spec. Recommended: okay.
