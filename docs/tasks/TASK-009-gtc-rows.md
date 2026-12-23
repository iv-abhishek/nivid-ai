# TASK-009 — GeM contract terms as rule rows

**Status: approved by the owner and built, 23.12.2026. Waiting for the owner's review. See the [report](../reports/gtc-rows-2026-12-23.md).**

**Goal:** the rule table knows which contract points GeM's own terms cover, so a draft on GeM can point to them and a check can compare a department's own wording with them.

**Source:** GeM General Terms and Conditions 4.0, version 1.29, 25.03.2026, 57 pages. The stored copy is used. Nothing is downloaded. Pages are the numbers printed on the page.

**Read first:** `docs/SPEC.md`, "Which rule decides"; `docs/tasks/TASK-008-templates-by-tier.md` in pull request #14; the TASK-003 report.

## What the terms say

All rows are level 1, GTC, on GeM only, and `verified`: false. "ATC may change it" is yes only where the text says "unless otherwise specified" or gives the buyer a choice.

| Point | What it says, in short | Para | Page | ATC may change it |
| --- | --- | --- | --- | --- |
| Order of documents | STC and SLA over GTC; ATC over both, where they conflict | 5 | 27 | – |
| Price basis | All-inclusive price, delivered to the consignee | 6(ii), (iii) | 27, 28 | Yes |
| Warranty | One year from final acceptance | 10(i) | 31 | Yes, by the bid |
| Warranty repair | Repair or replace within 7 days | 10(ii) | 31 | Not stated |
| Spare parts | For three years after the warranty ends | 10(ii) | 31 | Yes |
| Inspection and rejection, goods | Within 10 days of receipt | 11(i) | 32 | Yes |
| Rejection, services | Within 10 days of receipt | 11(ii) | 32 | Yes |
| Rejected goods | Seller removes them within 10 days. After a reasonable time the buyer may dispose of them at the seller's risk and cost | 11(iv) | 32 | Not stated |
| Place of delivery | Free delivery at site, with loading and unloading | 13 | 33 | Not stated |
| Delivery period | Time is the essence of the contract | 14 | 34 | Not stated |
| More time | Without damages for force majeure or the buyer's delay; otherwise with damages | 15(i), (ii) | 34 | Not stated |
| Delay damages | 0.5% of the delayed value per week or part week, up to 5% of the contract value; up to 10% for inordinate delay, which is over 25% of the period | 15(iii) | 34 | Not stated |
| Force majeure | Notice within 10 days; either side may end the contract after 90 days | 15(iv) | 35 | Not stated |
| Disputes, no bid | Settle in 30 days, then a committee for 30 days, then the 03.06.2024 guidelines | 16(a) | 35, 36 | Not stated |
| Disputes, bid or RA | The option the buyer selects in the bid, under the same guidelines | 16(b) | 36 | Buyer's choice in the bid |
| Governing law and courts | Indian law. For the courts, see decision 2 | 16(c), 17 | 36 | Not stated |
| Limit of liability | The contract value, with two exceptions | 18 | 37 | Not stated |
| Termination for default | The buyer may cancel the part not supplied and forfeit the PBG | 19 | 37, 38 | Not stated |
| Indemnity | The seller indemnifies the buyer. Exact scope to be read when built | 23.2 | 42 | Not stated |
| Bid period | At least 10 clear days | 4(xiii)(e) | 18 | Not stated |
| Bid validity | 15 days, or as the buyer sets in the bid | 4(xiii)(f) | 19 | Yes |
| Split award | Allowed for stated reasons. The ratio is shown in the bid | 4(xiii)(y) | 26 | Buyer's choice in the bid |
| Purchase limits | Direct up to Rs. 50,000; L1 above that and up to Rs. 10 lakh, with three makes; bid or RA above | 4(i) to (iii) | 14, 15 | Not stated |

Payment, PBG, EMD, RA, splitting a demand and the protected items already have rows.

## Not covered by the GTC

- **Risk purchase:** the terms have no such clause. They only let the buyer dispose of rejected goods at the seller's risk and cost. The draft must not say that the GTC covers it.
- **Quantity variation, sub-contracting, insurance, confidentiality:** a word search found no general contract clause. Each is read once more when built.

For these, a draft uses a full clause. It must not point to the GTC.

## Behaviour

- A new row kind, "contract term", names the point, any figures, and whether the ATC may change it.
- A section can ask: does a row in force on the bid date cover this point, for this buyer and channel? The answer is the row, or "not confirmed".
- On GeM, a department's figure that differs from the row gives a comment that shows both. It is never blocked. Where the terms allow a change, the comment is only for information.
- The purchase limits bind every buyer on GeM, whatever its entity type.
- The courts row follows para 16(c) and also names para 17. The engine compares the two places only if both are given. It never guesses either one. The profile field for the main place of business is part of TASK-L1.
- Outside GeM, none of these rows applies.
- The engine shows no para until the owner verifies the row, as now.

## Steps

1. Failing tests.
2. The row kind and the lookup.
3. The rows, by the rules agent. Each is then checked against the source by a separate agent.
4. `docs/verify/TASK-009.md`, one line per row.
5. Independent review, report, pull request. Stop.

## Tests that must pass

| # | Case | Expected |
| --- | --- | --- |
| 1 | Each point in the table, on GeM | Its row is found |
| 2 | The same points outside GeM | No row |
| 3 | Risk purchase, on GeM | "Not confirmed". The GTC is not named |
| 4 | A bid date before 25.03.2026 | The rows do not apply |
| 5 | Delay damages above the cap, on GeM | A comment with both figures. Publishing is not blocked |
| 6 | Warranty longer than the standard period | Accepted |
| 7 | An ATC figure where the terms allow a change | Information only |
| 8 | A row with an unknown point, or no point | Loading fails and names it |
| 9 | Any new row | `verified` is false, and no citation is shown |
| 10 | State and central buyers | The same rows, at level 1 |
| 11 | A body that has not adopted GFR, on GeM, above the direct or L1 limit | That route is not allowed, by the GeM row. GFR's own row still only suggests |
| 12 | The same body outside GeM | The GeM limits do not apply |
| 13 | Automobiles, on GeM | Direct purchase has no limit, by the note to para 4(i) |
| 14 | Courts on GeM, main place of business and registered address in different places | The main place of business is used, with a comment that shows both |
| 15 | Courts on GeM, the two places the same, or one not given | No such comment. A missing main place of business is listed as missing |
| 16 | All earlier tests | Still pass. A test that expected only a suggestion for such a body on GeM changes with this decision, and the report names it |

## Not in this task

- Clause text and templates (TASK-008), legal comments (TASK-L1), and STC rows.

## Decided by the owner

1. **Purchase limits:** decided, 23.12.2026. The para 4 limits bind every buyer on GeM, also a society, PSU, autonomous or local body that has not adopted GFR.
2. **Courts:** decided, 23.12.2026. On GeM, follow para 16(c), the buyer's principal place of business. Add a comment when the registered address (para 17) is in a different place.
3. **New rows in `data/terms.json`:** decided, 23.12.2026. Add them as in the table, all unverified.

## TASK-009b: six more points

Asked for by the planning chat on #5 and approved by the owner, 23.12.2026: acceptance certificate, taxes and GST changes, integrity pact, assignment, labour laws, and new and latest goods. Same method as above. The rows are data only; the engine code does not change.

- Each point is found on GeM for every buyer, and not outside GeM or before 25.03.2026.
- The rule on GST changes follows the way the contract is placed.
- New and latest goods rests on two paras. Both are shown, without a conflict.
- The integrity pact row holds only what GeM's terms say. A flag for the buyer's own threshold or CVC guidance waits for the owner's decision on legal sources in TASK-L1.
