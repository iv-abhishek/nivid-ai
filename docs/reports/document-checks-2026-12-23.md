# Document checks, 23 December 2026 (TASK-007)

The checker now reads a whole document and compares its parts with each other. It has six new checks and three fixes to older ones. It only comments; it changes no text. All 282 tests pass on the Mac, and clippy is clean. CI runs the same checks on Windows, Mac and Linux; check it on the pull request before merging.

## What was done

| Rule | Finds | Severity |
| --- | --- | --- |
| R016 | An annexure or schedule that is mentioned but missing, or present but never mentioned | High, medium |
| R017 | EMD, PBG, bid validity, warranty or delivery with different figures in two places, or different from the project file | High |
| R018 | PBG that ends before the warranty or too soon after it, and an item whose warranty differs from the project's | High, medium |
| R019 | Two time limits for one event: training, go-live, installation, service centres | Medium |
| R020 | A blank or drafting note outside a form for the bidder. **Only this one blocks the publish copy** | High |
| R021 | The rupee symbol in place of "Rs.", once for each document | Advisory |

- **Fixes:** R013 reads a whole table cell, not one line. R009 skips blanks such as "Rs. XX" in a bidder's form. R014 allows key personnel in a turnkey bid with the manpower or operations module.
- **Who fills a blank:** a part whose title names a form is the bidder's, so its blanks are ignored. A part that is plainly the buyer's blocks publishing. If the title does not tell, the user gets one medium note for that part, which does not block.
- **Source:** these are the product's own drafting checks, not government rules. R018 takes the time PBG must last after the obligations from rows PBG-07 and PBG-08. Neither is verified, so the finding says so and gives no citation.
- **Data:** the words and patterns are in `data/document.json`. The code names no buyer, form or figure.
- **Command:** `nivid-engine check-text <file> --type <type> --project <file>`. The project file is optional.
- **Tests are faster:** the libraries are now optimised in test builds. The full run fell from over 100 seconds to about 15.

## Run on the 12 reference RFPs

Run on this Mac only. No RFP text is in the repo. Eight of the twelve come from one template, so this shows that real faults are found, but says little about false alarms.

| Rule | Hits | Wrong |
| --- | --- | --- |
| R016 | 95 | 0 |
| R017 | 2 | 0 (see below) |
| R018 | 11 | 0 |
| R019 | 20 | 0 |
| R020 | 35 | 0 |
| R021 | 9 | 0 |
| R013, after the fix | 8 | 0 |

- The two R017 hits compare a 5-year warranty with 36 months of "maintenance support". Whether these are the same promise is for the department to say.
- **Missed:** blank quantities in one RFP's price schedule. That annexure is a form for the bidder, and the checker cannot tell whose blank it is.

## Independent review

An independent reviewer did two rounds, with about 300 made-up texts.

- **Round 1:** no crash and no wrong hit on the RFPs, but R020 and R017 flagged many ordinary sentences. A figure now counts only if nothing but linking words stand between it and its name, and a note must look like a note.
- **Round 2:** the stricter reading let real blanks in the buyer's own annexures pass in silence, and five points had to be fixed. All five are fixed, with the reviewer's examples as tests. That is when the "who fills this" note was added.
- **Not reviewed again:** the round 2 fixes were checked by me only, with the tests, the 12 RFPs and planted mistakes.
- **Planted mistakes:** 62 in all. The tests missed 13 at first. Tests were added, and all are now caught.

## Limits

- **Different groups:** "EMD of Rs. 5 lakh for MSEs" beside the main EMD is shown as a difference. Both places are shown, so the user can judge.
- **Units in the label:** "Warranty (years) | 5" and "EMD Amount (in Rs.) | 72,00,000" are not read.
- **Unusual wording** of a figure or a drafting note can be missed. The checker says nothing when it cannot read a value.
- **"Annex 1" and "Annexure 1"** count as the same part. A document that uses both for different things can hide one that is never mentioned.
- **"Schedule 1" in other senses,** such as "Payment Schedule 1", can be reported as missing.
- **R020 on odd text:** a file name or an ID format with underscores can block publishing.
- **R013** misses a pair of tests with an empty line between them. **R009** flags masked numbers such as "98XXXXXX10", but does not block.

## Changed older test

One test in `rules.rs` expected a warning for "Rs. XX lakh" inside a bid form. The approved fix to R009 allows it. "TBD" in a form is still flagged.

## Next

- N7 to N10 and N13 from the study, and the list-number fix (F3) after the Word reader.
- GTC 1.29 para 4 as rule rows, as the planning chat asked on #5.
