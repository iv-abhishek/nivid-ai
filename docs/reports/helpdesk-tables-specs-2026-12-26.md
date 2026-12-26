# Help desk question, tables and specification lines, 26 December 2026 (TASK-015, part 015f)

Nivid now asks one more question: "Is a help desk or staff needed during the warranty?" With a yes, the draft has text for **96 of the 97** sections and forms of both finals, S5 and S8. Before, it was 92. Sections with a table on both sides went from 6 to 12.

## Two things that differ from what was expected

1. **The total is 97, not 96.** The benchmark report counted one too few. It left out the finals' section on software maintenance (AMC). That report now has a correction at the top.
2. **The last part is that same section.** Nivid covers it with its section on O&M, which comes in with the O&M module. With it, the result is 97 of 97. A help desk during the warranty does not switch O&M on, because that would add a period, and the PBG would run longer.

## For the owner to decide

1. **The limit on deductions during the warranty.** Without O&M there is no regular bill, so the old limit ("a share of the payment for that cycle") had nothing to rest on. The draft now asks for a share of the contract value, and for the payment that the deductions come from. Recommended: okay.
2. **Ten changed texts.** They are marked "Changed on 26.12.2026" in the verification sheets of [TASK-008](../verify/TASK-008.md), [TASK-011](../verify/TASK-011.md) and [TASK-015b](../verify/TASK-015b.md). None is verified.
3. **The lines that were left out,** listed below. Recommended: leave them out.

## 1. The question

| Case | What comes in with a yes |
| --- | --- |
| Turnkey, T3 to T5 | Help desk, service levels with their limit, staff, labour laws. From T4 also the CV format |
| Goods, T3 to T5 | Help desk and service levels. A note says that there is no section on staff |
| Turnkey, T2 | Labour laws only. A note says that there is no section on a help desk |
| Smaller | Nothing. A note tells the officer to state it in the bid or the order |

- The question is asked only where the answer changes the document.
- Help desk hours, escalation, service levels and qualifications can come from the department's usual answers. Positions and their number belong to each bid.
- In a project file, the field is `warranty_support`, true or false. Old project files still work.

## 2. The tables

| Table | Columns |
| --- | --- |
| Payment milestones | Milestone, share of the contract value |
| Service levels, and those of recurring services | Service, target, deduction if missed |
| Training | Subject, batches and people, length |
| Staff | Position, number, qualifications |

- Each answer is a list, with one entry for each row. The names in the first column can also be typed as one text, with semicolons.
- **Nothing is guessed.** An answer with too many or too few entries is asked again, with a note. An empty entry keeps its row.
- **Usual answers are not mixed with the project's own.** If the project names the services, the targets of the profile are not used, because they may stand in another order.
- One length of training can hold for all rows.
- "Subject of the training" is a new question. It belongs to field 15, training.

## 3. Specification lines

**Added,** each as a suggestion that the officer confirms:

| Item | New or changed line |
| --- | --- |
| Interactive flat panel | Colour depth of at least 8 bits; protection from electric shock if the body is of metal; circuit boards protected against humidity and dust; plays the common video formats |
| UPS, line-interactive | Efficiency of at least 90% on mains power; working temperature from 0 to 40 degrees C; humidity of the places in the project |
| Printer | Works with the operating systems of the project's computers |
| Chair | "Armrests: Not needed" in place of "Type: Without arms", which shut out chairs with arms |
| Device management | Works with the operating systems of the project's devices; removes apps too; help from a distance |
| Learning software | Bookmarks |

**Left out:**

| Item | Line | Why |
| --- | --- | --- |
| Desktop computer | Chipset | The finals name two makers |
| Desktop computer | Motherboard | The finals name two makers, and ask for a logo stamped on the board |
| Slot-in computer | Kinds of slots | They fix the design inside. Memory, storage and ports already state the need |
| UPS | Charger current | It depends on the battery of each maker. The finals differ, from 1 to 6 A. Backup time states the need |
| UPS | Form | The finals fix the shape, such as a tower |
| Panel, slot-in computer | Graphics | "Built in" would shut out others, and "built in or separate" asks for nothing |
| Panel | A video decoder by name | One named format. The new line asks for the common formats |
| Learning software | Updates of the syllabus | Already in the item for learning content, where it belongs |

"Two pens at once" was already in the library, inside the line on software.

## The benchmark again

| What both have | S5 before | S5 now | S5 now, with O&M and staff | S8 before | S8 now | S8 now, with O&M and staff |
| --- | --- | --- | --- | --- | --- | --- |
| Sections and forms of the final | 92 of 97 | 96 of 97 | 97 of 97 | 92 of 97 | 96 of 97 | 97 of 97 |
| Items | 15 of 15 | 15 of 15 | 15 of 15 | 9 of 9 | 9 of 9 | 9 of 9 |
| Kinds of condition | 56 of 61 | 59 of 61 | 59 of 61 | 56 of 61 | 59 of 61 | 59 of 61 |
| Sections with a table in both | 6 of 22 | 12 of 22 | 12 of 22 | 6 of 22 | 12 of 22 | 12 of 22 |
| Specification lines only in the final | 22 | 15 | 15 | 18 | 11 | 11 |

- **All figures were measured again,** the old ones with the version before this task. The list of places is left out, and stand-in usual answers fill the profile, as before.
- **Of the 15 lines in S5,** 8 are now covered under another name, which the tool does not see. The other 7 are left out on purpose.
- **Two kinds of condition are still missing:** a minimum number of years in business, and named roles for the staff.
- **Ten sections have a table in the finals and text in Nivid,** such as the data sheet, definitions and roles.

## Changes to `data/`

- `clauses.json`: CL-10, CL-25, CL-60, CL-61, CL-75, CL-77, CL-78, CL-88, CL-89, CL-90. Some are shorter, so that the longest T4 document still fits its 7,000 words.
- `slots.json`: four new blanks (the question, the subject of the training, and two for deductions during the warranty). The questions on staff now ask for each position.
- `sections.json`: five sections can come in with the new question.
- `items.json`: the lines above, and the unit "bits". An officer who confirmed one of these items is asked to look at it again.
- No rule row changed.

## Checks

- 738 tests pass on the Mac, and clippy is clean. Windows and Linux are checked on GitHub. Eleven tests are new.
- No clause shares eight words in a row with a reference RFP.
- **An independent review found the first version not ready.** Usual answers could stand beside the wrong row, and an empty part in a typed answer moved the later ones up. Both are fixed and tested, with ten smaller points.
- **A second review found these fixes right.** It asked only for two stray test files to be removed, which is done. After it, one clause got back three words ("at agreed times").

## Known limits

- The tool compares names, not values or wording.
- A department that keeps usual service levels must keep all columns of the table. If a project gives one column, it has to give the others too. So the usual qualifications help only until the positions are entered.
- The note on an unused usual answer also shows when the draft has no such table.
- If a file is reviewed with a profile that has changed since the draft, the check uses the new profile. This was so before this task.
- **The guard that protects the cloud storage is too strict.** It stopped an edit of a document, because "labour laws ... format" looks like a delete command to it. Nothing was at risk, and the guard is unchanged. A small fix of its pattern would help.
