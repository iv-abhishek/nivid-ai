# Benchmark, 26 December 2026 (TASK-015, part 015e)

Nivid rebuilt S5 (computer lab, large) and S8 (smart class) from the 20 fields, and a new tool compared the drafts with the final RFPs. **The structure is there:** all items match, and the draft has text for 92 of the 96 sections and forms of each final. At the start of TASK-015 it was 68. With help desk and staff switched on, it is 96 of 96.

**Correction, made with TASK-015f:** each final has 97 sections and forms, not 96. The count left out the finals' section on software maintenance (AMC), which Nivid covers with its section on O&M. So the 20 fields gave 92 of 97, and with help desk and staff switched on it was 97 of 97. The text and table below still show the old total. The new result is in the [report on TASK-015f](helpdesk-tables-specs-2026-12-26.md).

This compares structure, not wording or quality. "Text" can still hold open questions, and most clauses are not verified yet. The profile for the test was filled with stand-in answers, such as "Usual words on …", and a section filled that way counts as text.

## The result

Each RFP was compared twice: with the 20 fields only, and with the modules for O&M and staff switched on as well.

| What both have | S5, 20 fields | S5, with help desk and staff | S8, 20 fields | S8, with help desk and staff |
| --- | --- | --- | --- | --- |
| Sections and forms of the final | 92 of 96 | 96 of 96 | 92 of 96 | 96 of 96 |
| Items | 15 of 15 | 15 of 15 | 9 of 9 | 9 of 9 |
| Kinds of condition | 56 of 61 | 59 of 61 | 56 of 61 | 59 of 61 |
| Words of the final (body, forms) | 20,973 and 3,896 | the same | 20,219 and 3,918 | the same |
| Words of the draft (body, forms) | 8,314 and 4,813 | 8,886 and 4,943 | 7,503 and 4,151 | 8,075 and 4,281 |
| Open questions | 33 | 35 | 27 | 29 |

- **The draft is much shorter.** On GeM, Nivid points to GeM's own terms in place of repeating them. The list of places was left out of the count: with a row for each place, it adds about 36,000 words for S5 and 84,000 for S8.
- **Open questions** are higher than in the last report, because these projects have more items. Each item brings questions of its own, such as the backup time of a UPS.

## What only the finals have

Points 2 and 3 are counted with help desk and staff switched on. With the 20 fields only, 16 sections have such a table, and five kinds of condition are missing.

**1. Help desk, staff, service levels and the CV form.** Nivid has text for all of them, but only uses it if O&M or staff is switched on. Both finals ask for a help desk and staff during the warranty, without a separate O&M period. The 20 fields have no question on this.

**2. Fifteen sections with a table where Nivid has only text.** They include payment milestones, service levels, training, staff, roles, project duration and eligibility.

**3. Two kinds of condition:** a minimum number of years in business, and named roles for the project staff.

**4. Some lines of the specifications:**

| Item | Lines that the library does not have |
| --- | --- |
| Interactive flat panel | Display colour, body type, graphics, coating of the circuit board, two pens at once, video decoder |
| Slot-in computer | Graphics, slots |
| UPS for the panel | Efficiency, charger current, working temperature, humidity, form |
| Desktop computer | Chipset, motherboard |
| Printer | Supported operating systems |
| Chair | Armrests and height |
| Device management | Versions of Windows and Android, adding and removing apps, remote repair |
| Learning software | Bookmarks, updates of the syllabus |

A line that only the final has is not always a gap. Some of them narrow the competition.

## What only Nivid has

- **Four kinds of condition:** the courts, a limit of liability, indemnity and the order of documents.
- **17 sections** with help desk and staff, 15 without, among them limits of liability, indemnity, data protection, ownership of data, labour laws, change control, courts, items not in the scope, the list of places and the price schedule.
- **8 forms,** among them the eligibility checklist, the technical compliance sheet and the local content declaration.

## What the finals themselves get wrong

Nivid's own checks, run on the finals:

| Check | S5 | S8 |
| --- | --- | --- |
| Points to an annexure or schedule that is not there | 12 | 12 |
| The same figure has different values | 0 | 1 |
| The PBG may end too early | 1 | 1 |
| The same event has different time limits | 3 | 3 |
| Rupee symbol in place of "Rs." | 1 | 1 |
| A brand or model is named | 2 | 0 |
| A product is named without "or equivalent" | 2 | 2 |
| A foreign mark or certificate is asked for by name | 2 | 1 |

These are points to look at, not proven faults.

## The four tests

| # | Test | Result |
| --- | --- | --- |
| 1 | A made-up final with one section, item and parameter too many | Each is named |
| 2 | The same content under another heading | Matched, or listed as "to be checked by hand" |
| 3 | No buyer, place, person or figure in the report | Passes. The report shows no word of the RFP at all, only where a part stands, such as "Table 18, line 4" |
| 4 | S5 and S8: every section matched or listed with a reason | Passes on this Mac. It cannot run on GitHub, because the finals are not in git |

## How it works

`cargo run --example benchmark -- <final.docx> --project <file> --label S5`

- It is a tool for us, not part of the product. Nothing in `data/` has changed.
- It knows the parts of an RFP by a list of words, `engine/benchmark/words.json`. The list was written with these two finals in view, so a new RFP will leave more to check by hand.
- The 96 includes the cover, which always counts as found.
- 18 sections of each final have no title that the tool knows. They count as matched because the earlier study of the RFPs found them. The report gives them a column of their own. For one of them, the order of documents, the tool finds no such condition in the text, so the study may be wrong there.
- Titles on the cover, titles above other sections and lines that name no item are all listed.
- `--open` shows the words of the RFP as they are. Keep such a report on this Mac.

## Known limits

- Some things can still be missed without a note: the second of two items in one supply line, an unknown item whose line also speaks of a certificate or a warranty, and the second subject of a title such as "Penalty and insurance". The two finals were read by hand for the study, but not checked for each of these.
- In an RFP that has only bold titles and no heading styles, the forms count as body text.
- It compares the name of a specification line, not its value. A line such as "monitor size and resolution" in one cell is matched with the size only.
- A kind of condition counts as present if its words are in the text, outside the forms. One line is enough. It does not show that the condition is the same.
- A cell that is merged across columns counts as one cell.
- The projects were typed by hand from the finals. The estimated value was not known, so a T5 value was used.
- The final RFPs, the project files and the open reports are not in git.

## Checks

- 694 tests pass on the Mac. Clippy is clean. Windows is checked on GitHub.
- An independent review found the first version not ready. A buyer's name made of ordinary words could be shown, some titles and lines were dropped without a note, and some searches were too wide. All of this is fixed.
- A second review found no way for the words of the RFP to reach the report. It found one false match and some lines that could still be lost. These are fixed too, apart from the known limits above. Nine planted mistakes were then all caught. The last fixes were not reviewed again.

## For the owner to decide

1. **Help desk and staff during the warranty.** Add one question: "Is a help desk or staff needed during the warranty?" Recommended: yes, as a small task of its own.
2. **Tables** for payment milestones, service levels, training and staff in place of text. Recommended: yes, in the same task.
3. **The specification lines above.** Recommended: add only those that do not narrow the competition, after you have looked at the list.
