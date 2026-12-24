# Body sections for T1 and T2, 24 December 2026 (TASK-011)

Every section of a T1 or T2 draft now has text. Before, 5 or 6 sections of T1 and 13 to 15 of T2 were headings only.

**Merge pull requests #9, #14, #15, #16, #17 and #18 first.** This branch is built on them.

| First used in | Sections |
| --- | --- |
| T1 | Legal entity and registrations, no blacklisting or insolvency, micro and small enterprises and startups, financial evaluation, payment milestones |
| T1, with the module | Installation |
| T2, in addition | General instructions, bidding process, right to cancel, submission and signing, evaluation process, manufacturer authorisation, award criteria, notice of award and signing |
| T2, with the module | Training |

All 15 clauses (CL-47 to CL-61) are unverified. They block the publish copy until you mark them in the [verification sheet](../verify/TASK-011.md).

## How they work

- **On GeM,** the draft says that it is part of the bid on GeM. It points to that bid for the type of bid, the packets, the last date and the method of evaluation. It does not ask for the price basis, the way of submission or a separate agreement.
- **Outside GeM,** the department answers these questions, and the draft prints the answers.
- **Rejection:** each clause that rejects a bid or cancels the process also asks for the reasons in writing.
- **Blacklisting:** on GeM the clause covers the present only, because of row ATC-06.
- **Amount held back:** the draft names it only if you enter one, and then asks when it is paid. Zero means none.
- **An advance** is paid only after the contractor gives a bank guarantee for it.

## Page limit

You decided that the limit applies to the body only. The engine now counts the forms apart. Schedules count as part of the body. The spec says so in one new sentence.

A turnkey project with its main figures entered. "All" means with every module.

| Tier | Modules | Body sections without text | Forms without text | Words of the body | Words of the forms | Limit for the body |
| --- | --- | --- | --- | --- | --- | --- |
| T1 | none | 0 | 0 | 1217 | 612 | 2100 |
| T1 | all | 0 | 0 | 1333 | 612 | 2100 |
| T2 | none | 0 | 0 | 2785 | 1371 | 3500 |
| T2 | all | 0 | 0 | 3036 | 1371 | 3500 |
| T3 | none | 5 | 7 | 3172 | 1433 | 5250 |
| T3 | all | 14 | 7 | 3698 | 1433 | 5250 |
| T4 | none | 12 | 13 | 3753 | 1486 | 7000 |
| T4 | all | 27 | 15 | 4684 | 1503 | 7000 |
| T5 | none | 14 | 13 | 3830 | 1486 | 42000 |
| T5 | all | 30 | 15 | 4791 | 1503 | 42000 |

With every blank filled by a short answer, a T2 body has 2,795 to 3,427 words. The longest is a turnkey bid outside GeM with all modules. **It is close to the limit of about 3,500 words, so long answers can still pass it.** No page count is checked yet; words stand in for pages until Word output exists.

## Other changes

- A wrong answer is now refused even if the draft does not use it.
- The covering letter (FM-06) asks for proof of authority only if the signatory is not the bidder. Before, it did not agree with the new clause. The TASK-010 sheet has the new sentence.

## Checks

- All 411 tests pass on the Mac, and clippy is clean. CI runs the same on Windows, Mac and Linux.
- 24 mistakes were planted. The tests catch all of them, two only after the tests were improved.
- No clause shares eight words in a row with one of the 12 reference RFPs.
- An independent reviewer checked the work twice, on 768 drafts and more. The main faults, now fixed:
  - A bid could be rejected without reasons in T1.
  - On GeM, the draft left out the GeM bid and the terms of GeM.
  - The payment clause asked for acceptance before an advance.
  - Two clauses differed on who is given the reasons.
- The last corrections were checked by the tests only, not by the reviewer.

## Limits

- **T1 and T2 can still not be published,** because the clauses, forms and rule rows they use are unverified.
- **From T3 on,** 5 to 30 body sections and 7 to 15 forms are still headings only.
- **Direct and L1 purchases on GeM that are not marked as small** get the text of a bid. This was so before this task.
- **On GeM, the data sheet still asks for the key dates,** so they could differ from the bid on GeM.

## For your decision (okay / not okay)

**Owner, 24.12.2026: okay to all three.** Point 3 is done in TASK-012.

1. **Money held back together with a PBG:** keep it possible, but only if the department enters an amount? Recommended: okay. On GeM, check it against the PBG limit in row PBG-02.
2. **Open questions in the clauses:** answer them when you fill in the [verification sheet](../verify/TASK-011.md), under "To check"? Recommended: okay. The clauses block publishing until then.
3. **Next task:** the smaller rounding step for very small bids, which you have already approved? Recommended: okay.
