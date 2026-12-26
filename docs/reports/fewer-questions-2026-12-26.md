# Fewer questions, 26 December 2026 (TASK-015, part 015d)

Nivid now fills a blank from what it already knows, and asks only for the rest. Each filled value shows where it comes from. Nothing is guessed.

| Draft made from the 20 fields | Open questions before | Empty profile | Filled profile | Aim |
| --- | --- | --- | --- | --- |
| Largest draft (T5, every module) | 104 | 91 | **22** | 20 |
| IT bid (T5: installation, training, many places, O&M) | 79 | 66 | **12** | 13 |

**The largest draft misses the aim by two.** Five of the 22 questions wait for the rules of TASK-014 (local suppliers and splitting the order). After that task, 17 should be left. The other 17 are about one bid only, such as its objectives, so a guess would be wrong.

## Where values now come from

| Source | What it fills |
| --- | --- |
| Fields | Date of issue, key dates, list and number of places, quantity at each place, components, period of implementation and of service |
| Profile | "Usual answers", new. They start empty. The officer saves them one by one, and later bids fill them in |
| Rules | EMD validity and time for payment, only from a row that binds this buyer and is in force on the bid date |
| Formulas, library | As before, now shown in the list |

- **Order of the questions:** first the fields, then what only this bid can answer, then what a profile can answer. Each names the sections that need it.
- **A row that nobody has verified** gives its value with the mark "Not verified", and the publish copy stays blocked.
- **An answer for one bid** wins over the profile and does not change it.
- **Places** can be typed in the project, or read from a table saved as CSV.
- **Something basic is missing,** such as the estimated value: Nivid asks for it instead of stopping with a technical error.
- **From the relay:** a rule set is accepted in any letter case, and `om_months: 0` means no O&M.

New on the command line: `draft --places`, `profile save-answers`, and `--profile` for `check-text`, `review`, `summary` and `publish`.

## The eight tests

| # | Test | Result |
| --- | --- | --- |
| 1 | 20 fields, empty profile | A draft and a list of questions. None comes twice |
| 2 | Filled profile | Only questions of this bid |
| 3 | A usual answer changed for one bid | Only that bid changes |
| 4 | A usual answer that breaks a rule | Found as if typed, in the draft and in a later review |
| 5 | A row not in force on the bid date | Not used. The value is asked. See the PBG below |
| 6 | A value that no source gives | Asked |
| 7 | Every filled value | Shows its origin |
| 8 | A field left out | The question comes back. No crash |

**The PBG.** Your rule of 25.12.2026 (to the end of the last obligation, plus two months) still applies to every buyer. Where no rule in force sets that time for the buyer, the list and a note now say that it is the usual time and not a rule.

## How it was checked

- 674 tests pass on the Mac, and clippy is clean. CI runs the tests on Windows, Mac and Linux.
- 50 sample drafts pass the official Word schema. The look in Word was not checked by eye.
- One older test now types the EMD validity by hand, so that the new rule value adds no mark there. What it checks is the same.

## Independent review

First result: not ready, with 2 serious, 3 medium and 10 smaller points.

- **Serious.** A later review with the project file alone did not see the usual answers, so it closed a point by itself. And the PBG period named a rule that was not in force for the buyer.
- **Medium.** Some "Not required" values looked verified. Nivid decided by itself that the conditions for the OEM apply to every item. A table with semicolons was read wrongly.
- All are fixed, with tests, except one small point: absurdly large numbers are still printed as they are. Four planted mistakes that no test had found are now found.

Second review: ready. It left two medium and four small points:

- A project without its own rule set could be drafted, but not reviewed later. Fixed.
- A ratio from the profile was lost in a later review. This fault was older than this task. Fixed: the record now keeps all that a draft filled in.
- Three of the small points are fixed: missing tests, dates written year first, and the question on places. The fourth is under "Known limits".

These last fixes have tests, but were not reviewed again.

## Known limits

- The Word file marks open values and unverified rows. The list of origins is on the screen and in the JSON output, not in Word. A comment on each filled value would hide the comments that matter.
- The table of places must be CSV with commas, in UTF-8.
- If you remove a usual answer from the profile after a draft was made, a later review of that draft still uses it, because the document still shows it.
- A usual answer that names a year gets a note, because it may be out of date.

## For the owner

1. **Data changes to approve,** all in `data/templates/slots.json`: which blanks can be a usual answer, which are asked first, which a field or a rule fills, and the seven questions needed to begin. Recommended: approve.
2. **The aim of 20.** Recommended: accept 22 now, and 17 after TASK-014.
3. **Suggested usual answers.** They start empty, as planned. Recommended: keep it so, because each figure needs a source.

## Files changed

`engine/src/answers.rs` (new), `draft.rs`, `document.rs`, `intake.rs`, `lib.rs`, `main.rs`, `precedence.rs`, `profile.rs`, `terms.rs`, `word/round.rs`; `engine/tests/answers.rs` (new), `engine/tests/draft.rs`; `data/templates/slots.json`.
