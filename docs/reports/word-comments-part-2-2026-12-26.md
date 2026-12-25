# Word comments, part 2, 26 December 2026 (TASK-W1, steps 5 to 8)

Nivid now reads back the Word copy that the officer worked on. It sees what was decided on each point, and makes the final draft, the decision summary and the clean publish copy. It still never changes a word of the document's own text.

## What it does

| Command | What it makes |
| --- | --- |
| `review <file.docx>` | The file copy with comments, and a record file (.json) beside it. Run it again on the returned copy to see each decision and to check new words |
| `summary <file.docx>` | The decision summary, for the file and the competent authority |
| `publish <file.docx> --final-draft` | The draft without Nivid's comments and pages. The officer's own comments stay and are listed |
| `publish <file.docx>` | The publish copy: no comments, no Nivid pages, no open tracked changes, no names or computer data that Nivid can find |

| What the officer did | Status |
| --- | --- |
| Nothing | Pending decision |
| Resolved the comment with a reply | Kept, with the reason |
| Resolved it without a reply | Kept – reason not recorded |
| Deleted the comment only | Kept – comment deleted, reason not recorded |
| Changed the words | Changed, and checked again |
| Deleted the whole clause | Deleted |
| Nothing, but the rule or the project details changed | Closed – the rule or the project details changed |

A kept point is not raised again, unless its rule changes. A corrected page number or a new wording of the message does not count as a change of the rule.

The publish copy stops, with a list of what to do, when one of these is open: a point that blocks publishing and has no written reason, any text that is not in English (a reason does not settle this), a tracked change, the officer's own comment, a field that shows a person or a folder, or words on Nivid's own pages. A High point that does not block publishing is only counted in the message.

## Changes from the owner's decisions of 25 December

1. **R012.** The number or short title of an official order in Hindi is now an Advisory point and does not block. All other text that is not in English still blocks, now also in scripts from outside India. One line of `docs/SPEC.md` says so.
2. **R018.** The PBG must run until the last obligation ends (warranty or O&M) plus two months. The comment gives a short reason. Its source shows "Not verified yet" until the owner verifies the row.
3. **R014.** Training given to key personnel is no longer taken for a clause about the bidder's staff.

## How it was checked

- All tests pass on the Mac and clippy is clean. CI runs the same tests on Windows, Mac and Linux; its result is on the pull request.
- A script played the officer on the 12 reference RFPs: it answered, resolved and deleted comments, then made every output. The count of each status was as expected in all 12. The script does not change words of the RFPs; changed and deleted words are covered by the tests on made-up documents. The publish copy was made for 11, and a search found nothing left of the officer or of Nivid. The twelfth was refused, as it should be: it has Hindi text and open blanks.
- 44 of the 47 outputs pass the official Word schema. The other three come from one RFP with two double bookmark ids that are in the original.
- **Word for Mac.** The returned copy, final draft and publish copy of a 100-page RFP opened with no repair message. After the last fixes, Word saved the returned copies of two RFPs, and Nivid read all 27 decisions right. The RFP with the double bookmark ids gives Word's message "unreadable content". Its untouched original gives the same message, so the fault is not from Nivid.
- **Windows was not tried by hand.** This part of step 8 is still open.
- No reference file is in git, and no text or figure is taken over from one on purpose. An earlier commit of this branch had three test texts that were too close to them (see the last check below).

## Independent review

An agent that did not write the code reviewed it.

1. **First review: not ready, 5 serious and 8 medium faults.** The serious ones: words typed inside Nivid's pages were lost, Word's "remove personal information" setting made open points look decided, a hidden sign at the start of a part damaged the publish copy, some names and folders stayed in it, and whole Hindi sentences passed as an official reference. All 13 are fixed, with tests.
2. **Second review: no serious fault, 4 medium.** A heading typed on Nivid's pages could still be lost if Nivid had used the same words. An officer's comment that began with a pasted Nivid comment was removed. A point could show "Changed" when only the type had changed. Some references with a title still blocked. All 4 are fixed, with 5 of the 6 small points. 7 of 22 planted mistakes were not caught: 5 were real gaps and now have tests.
3. **Last check:** ready for the pull request. It named one medium point (a correction by the officer could show "Closed" when the project details had also changed) and small ones, among them three test texts that were close to sentences or an order number in the reference files. All are fixed, and the texts are now made up. It also found wrong claims in this report, which are corrected. These last fixes have tests, but were not reviewed again.

## Known limits

- Hidden text in the document is only noted, not removed.
- Pictures other than PNG and JPEG, and other objects inside the document, cannot be cleaned. The officer gets a list of them to check. An embedded Excel or Word file is cleaned, and noted, because readers can open it.
- Camera data is taken out of JPEG pictures. A photo that relies on it to stand upright may appear turned.
- If the same clause stands twice and one copy is deleted, the point shows "Changed", not "Deleted".
- If the record file is lost, Nivid does not see words that were typed into the table on its own pages. It says that the record is missing.
- Word in another language may write its own word for "Author" when it takes names out of a file. Nivid then takes its comments for the officer's, lists them, and does not delete them.
- About 2,000 replies in one file take several seconds.
- French or another language in Latin letters, and Greek, are not detected. Greek signs are common in specifications.
- A short Hindi sentence in quotes right after an order number is taken for a title (R012). It gets an advisory comment and does not block the publish copy. Accepted on 26.12.2026.
- The record file holds text of the document and is not encrypted. It stays beside the document until encrypted project storage is built.

## For the owner

1. **Wording.** Please approve the new texts: the statuses, the decision summary and the messages in `data/comments.json`, the milder R012 point and the R018 reason in `data/rules.json`.
2. **Patterns.** Please approve the pattern that recognises an official reference (R012) and the one for training of key personnel (R014). For R012 the line is: the number, the date, and a title in quotes of up to 8 words right after them (or after "titled", "subject" and similar words). So a short sentence in quotes at that place also passes, for example an order number followed by "The bidder gives a free warranty of five years" in Hindi. It still gets an advisory comment. Recommended: accept it, because Nivid cannot tell a title from a sentence.
3. **English always blocks.** A written reason does not settle a text that is not in English (`always_blocks` in `data/rules.json`). Recommended: keep it, because CLAUDE.md rule 2 says so. The profile and the intake form still refuse Hindi references too.
4. **O&M after the warranty.** As decided, the PBG follows the longer of warranty and O&M, plus two months. With a 3-year warranty and 5 years of O&M that is 62 months. If the O&M starts only after the warranty, the obligations run for 96 months, and 62 would be too short. Recommended: ask in the intake whether O&M starts after the warranty.
5. **From which day.** The PBG months count from the award, but a warranty mostly starts at delivery or go-live. The delivery time is not added yet. Recommended: add it with point 4.
6. **The two months** show "Not verified yet" until the owner verifies rows PBG-07 and PBG-08.

## Files changed

`engine/src/word/round.rs`, `outputs.rs` and `clean.rs` (new), the other files in `engine/src/word/`, `lib.rs`, `document.rs`, `draft.rs`, `terms.rs`, `intake.rs`, `profile.rs`, `main.rs`, `data/` (`clauses.json`, `comments.json`, `document.json`, `procurement_types.json`, `rules.json`, `templates/slots.json`), `docs/SPEC.md`, and tests, mainly `engine/tests/word_round.rs` (new).
