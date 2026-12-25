# The draft as a Word file, 26 December 2026 (TASK-015, part 015a)

Nivid now writes the draft as a finished Word file: `draft <project> --profile <file> --word <out.docx>`. Each open point is marked in the text and has a comment that says what to do. The words are the same as in the plain draft.

## What it does

| Part | In the Word file |
| --- | --- |
| Styles | One built-in template with real heading, body, table and list styles. No text is formatted by hand |
| Numbers | Word's own numbering. When a section goes, the numbers close up |
| References | "Section 4.1" and "Annexure 4" are links. They follow the number when Word updates its fields |
| Contents list | Filled in from the start, without page numbers. In Word, click on it and press F9 to get them |
| Tables | The first row repeats on each page, and no row breaks across pages |
| Forms | Each annexure starts on a new page |
| Header and footer | Logo, header, footer and watermark from the profile, and the page number. What the profile leaves empty is left out |
| Signature | The blocks from the profile, before the schedules. Officer names only if the profile allows it |
| Open points | Missing value, missing text or unverified clause: yellow, with a comment. A missing value has its question in the comment |

The publish copy is refused while one of these marks is left, also if it stands in a header or footer. A mark that somebody changed only in part, for example without its brackets, still counts if it names a blank or clause that Nivid knows.

## The PBG period (owner's decision of 25.12.2026)

The PBG runs from the award to the end of the last obligation, plus two months.

| Example: 6 months delivery, 3 years warranty, 5 years O&M | PBG |
| --- | --- |
| O&M follows the warranty | 6 + 36 + 60 + 2 = 104 months |
| O&M runs together with the warranty | 6 + 60 + 2 = 68 months |
| Not answered | The PBG stays open and the question is asked |

- The intake asks for the delivery and installation period, and whether upkeep starts after the warranty.
- The PBG also stays open when the warranty is not entered. Before, the draft then showed a period that was too short.
- There is now one O&M period, in months, for the text and for the PBG. The separate answer in years (`om_years`) is gone.
- The document tells bidders how long O&M runs and when it starts, in the data sheet and in the O&M section.

## How it was checked

- All tests pass on the Mac and clippy is clean. CI runs them on Windows, Mac and Linux.
- **Format.** 44 sample drafts (all tiers, goods and turnkey, GeM and outside GeM, with and without the detail modules) pass the official Word schema. This check is a script outside the test suite, so CI does not repeat it. The tests check the links, styles, bookmarks and file parts of such drafts.
- **Read back.** Nivid's own reader finds the same text, headings and numbers as in the draft, and the review finds the same points on the same words.
- **Word for Mac.** The files opened without a repair message. Word updated the contents list and the references of the largest sample, and the entries and references were right. This showed one fault: with "Annexure 4: Title", Word wrote "Annexure 4:" into each reference. So headings now read "Annexure 4. Title".
- The three new checks give no finding in the 12 reference RFPs.
- **Windows was not tried by hand.** This is for the owner.

## Independent review

An agent that did not write the code reviewed it twice.

1. **First review: not ready, 3 serious and 4 medium faults.** A mark without its brackets went into the publish copy as text. Lines in a letterhead were joined into one word. The PBG period looked final while the warranty or the O&M period was missing. All 7 are fixed, with tests, and the reviewer confirmed the fixes.
2. **Second review: one fix away.** The check for changed marks also blocked normal sentences, such as "Missing: damaged goods are replaced within 7 days". Now a changed mark counts only if it names a blank or a clause that Nivid knows. Small documents did not show the O&M period and its start. They are now in the data sheet. 6 of 20 planted mistakes were not caught by the tests. All 6 now have a test.

The fixes after the second review have tests, but were not reviewed again.

## Known limits

- Page numbers in the contents list come only when Word updates it.
- Word keeps the yellow look on words that are typed over a mark. The publish copy removes it, the final draft does not.
- If an officer deletes a "[Not verified: …]" mark, nothing stops the publish copy for that clause any more.
- If one of two equal marks is filled in, the next review shows the point as "changed" and the other place as a new point.
- An old project file with `om_years` is refused as "Unknown blank". Enter `om_months` in its place.
- The PBG check allows up to three days of rounding between days and months.
- A photo-type logo (JPEG) that relies on a turn setting may look stretched.
- A large document still has many gaps: the biggest sample has over 130 missing values. Parts 015b to 015e reduce them.

## For the owner

1. **Warranty not entered.** The PBG then stays open. For a purchase with no warranty at all, the department enters the PBG months itself. Recommended: accept.
2. **Watermark.** A watermark such as "DRAFT" comes from the profile, so it also stays in the publish copy. Recommended: remove the watermark in the publish copy, as a small later change.
3. **Unverified clauses.** Deleting the mark by hand is enough to publish. Recommended: accept for now, because a clause that you verify in the library no longer gets a mark.
4. **Data changes to approve:**
   - `rules.json`: rules R022 (missing value), R023 (text not written) and R024 (not verified). All three block the publish copy, and a written reason does not settle them.
   - `intake.json`: the questions on the delivery period and on the start of upkeep.
   - `templates/slots.json` and `sections.json`: O&M period in months and start of O&M (also in the data sheet), a longer PBG question, and the text "Page 1 of 9" at the foot.
   - `clauses.json`: CL-33 now says that the PBG runs "from the date of the award". It is still not verified.
   - `comments.json`: the new checks also look at headers, footers, notes and text boxes.
5. **Windows.** Please open one draft in Word on Windows, press F9 on the contents list, and look at the header and one form.

## Files changed

`engine/src/word/build.rs` and `engine/src/word/template/` (new), `draft.rs`, `document.rs`, `intake.rs`, `lib.rs`, `profile.rs`, `main.rs`, `word/mod.rs`, `word/clean.rs`, the data files named above, `docs/verify/TASK-008.md`, and tests, mainly `engine/tests/word_draft.rs` (new).
