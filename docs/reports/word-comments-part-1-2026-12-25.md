# Word comments, part 1, 25 December 2026 (TASK-W1, steps 1 to 4)

Nivid can now read a Word file and give back a copy with a normal Word comment on the exact words of each finding. The text of the document is never changed.

Part 2 (round trip, statuses, final draft, decision summary, publish copy) is not built yet.

## What it does

`nivid-engine review <file.docx>` writes "<name> - Nivid file copy.docx" beside your file. It never writes over a file. With `--type` it also checks for clauses of the wrong type. With `--project` it also checks the terms of the project.

| Part | Result |
| --- | --- |
| Comment | Id and severity, what is wrong, why it matters, what you can do, source |
| Author | Nivid – Rule, Nivid – Legal, Nivid – Suggestion or Nivid – Missing, so Word can filter by kind. Legal is not used until TASK-L1 |
| Source | Document, para and page only for a rule that the owner has verified. Otherwise "Not verified yet" or "Advisory – no specific rule" |
| Same words | Findings on the same words share one comment, with every id |
| No words | A point about something missing stands at the heading it belongs to, or at the start |
| Headers, footers, footnotes, text boxes | Checked line by line, and for blanks and the rupee symbol. Each different line with a blank there gives one Medium question that does not block publishing, because Nivid cannot see whether the bidder fills it. The checks that compare parts of the document leave them out. The comment stands at the start of the document |
| Added pages | "How to read Nivid comments" and "Findings summary", at the end of the file copy only |

The reader also gives automatic list numbers and whole table cells, which plain text copies lose.

## How it was checked

- All 500 tests pass on the Mac and clippy is clean. 77 of them are new. CI runs the same tests on Windows, Mac and Linux; its result is on the pull request.
- All 12 reference RFPs that are Word files were run through it on this Mac. In every one, each character and its look stayed the same. Only the text part, the list of links and the list of part types changed, and a comments part was added. Nothing from these files is in git.
- 11 of the 12 results pass the official Word schema. The twelfth has two double bookmark ids that are already in the original.
- Several copies were opened in Word for Mac. The comments show on the right words, and the added pages look right. Windows has not been tried by hand; that is step 8.
- A file that cannot be marked safely is refused with a plain message: one with macros, a template, a password, or an unusual inner form. No real file was refused.

## Two things found in Word, not by the tests

1. **Word hung.** The first version told Word to fill in the page numbers when the file opens. The file passed the schema, but Word stopped answering on a 100-page RFP. That instruction is gone, and a test keeps it out.
2. **Page numbers need one step.** The Page column shows "–" until you select the table and press F9. Word then fills in the right pages. The help page says so. Page marks that Word leaves in a file were tried instead, but they were 5 to 7 pages out on a 100-page RFP, so they are not used. The Clause column shows the nearest heading or numbered clause without any step.

## Independent review

An agent that did not write the code reviewed it in rounds.

1. **First review: 21 faults, 4 of them serious.** Two could damage text: a no-break space at the edge of a text could be deleted, and text inside a rare XML form could be spoiled. The first form does occur in the reference RFPs. No output file was changed by it there, but the checks read some words as joined ("Cror more"), and two findings were missed. The others were a file that never finished, and comments that hid their detail. The rest were wrong list numbers, repeated bookmark names, suggestions that read like orders, and smaller points. 20 are fixed. One is left and listed under "Known limits". 22 of 27 planted mistakes were not caught, so tests were added.
2. **Second review: 6 new faults, 2 of them Medium.** One came from the first round of fixes: some headers were skipped without a word. The other was a false High for a blank in a text box of a bidder's form. All 6 are fixed. 4 of 8 new planted mistakes were not caught; all 4 now are.
3. **Last check of the final fixes:** ready for the pull request. It named three small points: a note to the buyer in a footer could be hidden behind a blank, a template with macros was accepted, and two needless words in a comment. These were fixed after that check, with tests, and were not reviewed again.

## Libraries

`zip` and `quick-xml`, both under the MIT licence. The file is not built again from scratch: marks are put between the bytes that are there. Ready-made Word libraries rebuild the file and can lose parts they do not know.

## Known limits

- The full Word schema is checked with an outside tool on this Mac, not in the test suite. The suite checks that every part is well formed and that ids do not clash.
- If a comment splits words whose formatting change is tracked, the tracked change appears once for each piece, with the same id.
- The limit of 200 MB for one part of a file has no test.
- "Page 3 of 10" in a footer counts the added pages in the file copy. The publish copy (part 2) will not have them.

## For the owner

1. **Approve the wording.** Please read the texts once. Each of the 21 checks in `data/rules.json` has a new "why" and "advice" text. `data/comments.json` holds the labels, the help page and the same two texts for each topic of the term table (EMD, PBG, payment and so on). The term rows share a text by topic for now; a text for each row can come later.
2. **Suggestions name their document.** A suggestion from an old or guidance document says, for example, "Suggestion – based on UP Procurement Manual 2016 (obsolete), for guidance only. Not a binding rule." The spec asks for the name. The task says that a row that is not verified shows no document. The code follows the spec, without para or page. Recommended: keep it.
3. **Comment length.** The limit for one finding is 700 characters, set in `data/comments.json`. The longest on the reference RFPs is 529.

## Files changed

`engine/src/word/` (new), `engine/src/lib.rs`, `document.rs`, `terms.rs`, `intake.rs`, `main.rs`, `data/comments.json` (new), `data/rules.json`, `engine/tests/word.rs` (new). Two older tests were adapted, not weakened: one made-up rule row got the two new fields, and the test that the engine names no document now also looks in sub-folders.
