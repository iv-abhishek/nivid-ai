# Legal risk layer, part 1, 30 December 2026 (TASK-L1)

Nivid now points out clauses that can go wrong legally. In the file copy, each such comment says what can go wrong, gives safer wording and ends with "Not legal advice." It never changes the text and never stops the publish copy.

There are **15 rows**, and none is verified. Until you verify a row, its comment names no document.

## For the owner to decide

1. **LEG-03, damages for delay without a limit, is now "advisory", the lowest severity.** The task said high. The Contract Act does not ask for a limit. It comes from the central manual on goods, which says "may". Recommended: okay.
2. **LEG-16 is new: an officer of the purchaser is the arbitrator (high).** The Arbitration Act bars this. Recommended: okay.
3. **LEG-04, 05 and 10 are high, but rest on the GFR.** For a State buyer that has not adopted the GFR they are only suggestions. A judgment would make them hold for every buyer. A lawyer could name one.
4. **Please download one judgment by hand:** Supreme Court, 2024 INSC 857. The court's site asks for a CAPTCHA. With it, LEG-01 (one side alone chooses the arbitrator) can be added.
5. **Who checks the high rows?** The task recommends a lawyer's view before you mark one as verified.

The rows are in [the verification sheet](../verify/TASK-L1.md).

## What it does

| Part | How it works |
| --- | --- |
| Words | A risky clause is found. Words such as "shall not be" count only in the same sentence. A safeguard can stand in the lines next to it, but not after "without" |
| Missing clause | Only for a whole document, and only for bids that need the clause |
| Other checks | A point that Nivid already found, such as a high turnover, also gets its legal side |
| Figures | Payment days of the project above the limit in the row |
| Settled | A clause anywhere in the document can settle a point, such as 45 days for small enterprises |

- **Page for the legal cell:** it lists the open high points, with an empty column for the legal cell. It is only in the file copy, and only if there is such a point.
- **State buyers:** a central order that the State has not adopted is a suggestion. If the buyer is not known, the comment says so.
- **Dates:** a row counts only if it is in force on the bid date. The row on personal data starts in May 2027.
- **Drafts** run the same check as reviewed files.
- **Command line:** `nivid-engine legal --text <file> --project <file>`.

## The rows

| Id | Point | Severity | Source |
| --- | --- | --- | --- |
| LEG-02 | Every dispute goes to arbitration, outside GeM | medium | Central order of 03.06.2024 |
| LEG-03 | No limit on damages for delay | advisory | Goods Manual 2024 |
| LEG-04 | Conditions that may keep out bidders | high | GFR, Rule 144 |
| LEG-05 | Blacklisting without a chance to reply | high | GFR, Rule 151(iv) |
| LEG-06 | Unclear or unfinished words | medium | GFR, Rule 225(i) |
| LEG-07 | Payment later than 45 days | high | MSMED Act, ss. 15 and 16 |
| LEG-08 | Nothing on personal data | medium | DPDP Act, s. 8 |
| LEG-09 | Staff, and nothing on labour law | medium | OSH Code, s. 55(3) |
| LEG-10 | An answer goes to one bidder only | high | GFR, Rule 173 |
| LEG-11 | All bids may be rejected without a reason | advisory | GFR, Rule 173(xix) |
| LEG-12 | No limit on liability, outside GeM | medium | Goods Manual 2024 |
| LEG-13 | No word on the law that applies, outside GeM | advisory | GFR, Rule 173(vi) |
| LEG-14 | A fixed value of stamp paper | advisory | Stamp Act, s. 35 |
| LEG-16 | An officer of the purchaser is the arbitrator | high | Arbitration Act, s. 12(5) |
| LEG-17 | Every dispute goes to arbitration, on GeM | medium | GTC 1.29, para 16(b) |

**Different from the task**

- LEG-02 is split in two, because GeM's terms apply the order to every buyer there.
- LEG-15 (seat and courts in different places) comes with part 2.
- A word written twice does not bring up LEG-06. It is a typing mistake, not a legal risk.
- LEG-13 speaks only of the law that applies. No source was found that asks for a clause on courts.

## A trial run

| Documents | Legal comments in each |
| --- | --- |
| 12 reference RFPs, read as a State buyer outside GeM | 1 to 6, all suggestions or advisory |
| 6 drafts by Nivid, on and outside GeM | 0 to 2, none high |

Each comment on words was read again. All stand on a real clause.

## Changes to `data/`

- `legal_risks.json`: new, with the 15 rows.
- `comments.json`: the words around a legal comment and on the page for the legal cell.
- No other rule row or clause changed.

## Checks

- 767 tests pass on the Mac, and clippy is clean. Windows and Linux are checked on GitHub.
- **The sources were compared with the originals.** All places match. The texts of 13 rows said more than their source, or said it differently, and were corrected. LEG-17 was compared only with our own row on the GTC, because the PDF is not held here.
- **An independent review found the first version not ready.** An unrelated line could hide a real risk, and common wording on blacklisting was missed. Both faults are fixed.
- **A second review found the engine sound, but not yet the wording of four high rows.** A sentence that refuses a safeguard, such as "no hearing shall be given", still counted as one. All its must-fix and should-fix points are now fixed. These last fixes were checked with tests, not with a third review.
- **The sentences of both reviews are now tests:** 128 risky and 95 safe ones.

## Known limits

- The check looks for known wording. It can miss a risk that is written in another way.
- For GFR and manual rows, the start date is that of the edition read. Bids before it get no comment from those rows.
- A line in a contents list that reads like a full sentence can be taken for a clause.
- Two starting dates come from footnotes of India Code, because the Gazette site could not be opened safely.
- The guard that protects the cloud storage still stops harmless text with the word "laws". It is unchanged.

## Next

Part 2: the default city for the seat of arbitration and for the courts, with its new profile fields and LEG-15.
