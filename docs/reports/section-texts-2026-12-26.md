# Text for T3 to T5, 26 December 2026 (TASK-015, part 015b)

The larger documents had 45 sections and forms with a heading and no text. 44 of them now have a text: 29 clauses and 15 bidder forms. The last one, the split of the order for local suppliers, waits for the rules of TASK-014, as planned.

**Every new text is `verified: false`.** The publish copy stays blocked until you verify the clauses it uses. The sheet for that is `docs/verify/TASK-015b.md`. Each entry has a question to check.

## What changed

| Part | Change |
| --- | --- |
| Clauses | CL-62 to CL-90, in `data/clauses.json` |
| Forms | FM-11 to FM-25, in the same file |
| Links | 44 sections in `data/templates/sections.json` now name their clause. Their blanks moved from a list above the text into the text |
| New blanks | Six. Three for the service levels of recurring services: before, one answer would have filled both service level tables. Two yes or no questions: are samples needed, and is a number of staff asked for. One for the changes in law that change the price, outside GeM |
| A heading | "If L1 withdraws" is now "If the lowest bidder withdraws" |
| Page limit | A note tells the officer if the body has more words than fit the pages of its tier, and by how many |

## The seven tests

| # | Test | Result |
| --- | --- | --- |
| 1 | Every tier, both types, each module alone and all together, on GeM and outside | Text everywhere, except the split of the order in T5 |
| 2 | The same drafts through the document checks | No finding from our text |
| 3 | The clauses against the 12 reference RFPs | No run of eight equal words. The old clauses pass too |
| 4 | No figure, buyer, place, brand or citation in a new text | Holds |
| 5 | A module that is off | None of its text is left, and nothing refers to it |
| 6 | Length of T3 and T4 | All fit, even with every module. With real-looking answers and every module, the largest T4 draft tried had about 6,900 words, and 7,000 fit |
| 7 | T1 and T2 | No new clause is used. 23 sample drafts of T0 to T2 were compared with the data before this change. All are the same |

- Test 3 needs the reference files, which are not in git. So CI skips it. To run it, set `NIVID_REFERENCE_RFPS` to their folder and run `cargo test --test sections -- --ignored`.
- The new note on length can also appear in T0 to T2, if the officer's own answers are long. The text of those documents does not change.

## Where the text holds back on purpose

- **GeM first.** On GeM, the texts on a lowest bidder who withdraws, a change in law, a change of the contract and technical scoring go only as far as GeM's terms allow.
- **Samples** come only after the award, and only if the department says that it needs them.
- **The EMD guarantee** has the same amount, validity and cases as the EMD section. The bank pays in no other case.
- **The split of the order** still says "Text not written yet" in T5, and blocks the publish copy.

## How it was checked

- 642 tests pass on the Mac, and the test against the reference RFPs passes too. Clippy is clean. CI runs the tests on Windows, Mac and Linux.
- 50 sample drafts pass the official Word schema. This check is a script outside the test suite. The look in Word was not checked by eye.
- One older test expected a T4 draft to have a section without text. There is none now, so the test uses a T5 draft. It checks the same things.

## Independent review

An agent that did not write the texts reviewed them. First result: not ready, with 3 serious, 12 medium and 9 smaller points. The main ones:

- **Serious.** The recurring payment started too early for paid O&M after the warranty, and named service levels in bids that have none. A department could not say that it needs no sample. One older test failed.
- **Medium.** Some texts did not fit each other, for example on sharing and deleting data, on conditions in a bid, and on insolvency. Some decided a policy that is yours. 13 of 18 planted mistakes were not found by the tests.
- All were fixed, and the tests are stricter.

Second review: ready. All points are closed, and all 18 planted mistakes are now found. It left one odd sentence in CL-83, which is fixed. That last fix was not reviewed again.

## Known limits

- FM-08, the older authorisation form, says "we make the items". A company that only owns the brand cannot sign that. The new form FM-17 allows it. FM-08 was not changed here.
- "Device management" appears with the software module, and "Learning software and content" with software and recurring services together, even if the purchase has no devices or no learning content.
- With real answers, a T4 bid with every module comes close to its page limit. The note then says by how much it is over.

## For the owner

1. **Verify the 44 texts** in `docs/verify/TASK-015b.md`, when you have time. Nothing is published until then. Recommended order: EMD guarantee, technical scoring, lowest bidder withdraws, data protection, change in law.
2. **Data changes to approve:** the 44 new entries in `clauses.json`, their links and one heading in `templates/sections.json`, and six blanks in `templates/slots.json`. Recommended: accept as drafts.
3. **A lawyer should read** CL-81 (data protection), CL-82 (intellectual property) and FM-13 (EMD guarantee).

## Files changed

`data/clauses.json`, `data/templates/sections.json`, `slots.json` and `master-skeleton.json` (the heading), `engine/src/draft.rs` (the note on length), `engine/tests/sections.rs` (new), `engine/tests/word_draft.rs`, `docs/verify/TASK-015b.md` (new).
