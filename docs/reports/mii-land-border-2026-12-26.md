# Make in India and land border, 26 December 2026 (TASK-014)

Nivid now writes the Make in India section, the land border section, both declarations and the split of the order, with figures from dated rules. It also checks a finished document for them. No section of the templates is without text any more.

## Decisions for the owner

1. **Extra row LB-15.** It was not in the approved table. It holds the reason why Order No. 4 binds State buyers outside GeM: the Department of Expenditure OM of 11.09.2023 (page 1). Recommended: okay.
2. **Small purchases from Rs. 5 lakh.** The Make in India exemption ends at Rs. 5 lakh, but a very small document (T0) can go up to Rs. 10 lakh on the L1 route. The approved task gives T0 no Make in India text, so Nivid only adds a note to the officer. Recommended: okay for now, and add a short text in a later task.
3. **Verification.** 40 rows and 7 texts wait in [TASK-014.md](../verify/TASK-014.md). Two older forms changed a little too: the eligibility checklist (FM-12) names local content only where the policy applies.

## What the draft does

| Buyer | Make in India | Land border |
| --- | --- | --- |
| Central, on or outside GeM | Applies | Applies |
| State, on GeM | Only if the State chooses it. Nivid asks once, and the profile can keep the answer | Applies |
| State, outside GeM | Suggested only | Applies (owner's decision) |
| Very small purchase (T0) outside GeM | Note only | One short clause and the declaration |
| Very small purchase (T0) on GeM | Note only | Nothing added. GeM takes the declaration |

- **Local content:** the classes that may bid, the share each needs, the margin, the penalty if the class falls, and the exemptions. An item can have a higher figure, or be open to Class-I only, if a ministry has notified it.
- **Proof:** a self-certificate with the bid. Above Rs. 10 crore, also a certificate from an auditor or accountant during the contract. The limit is compared with the estimated value.
- **Two new questions,** both about one bid: can the quantity be divided, and could a bidder depend on a transfer of technology from such a country? For items in a listed sector, a note names the sector.
- **Optional, off by default:** the accountant's certificate from Class-II bidders. If it is chosen, a comment says that it asks for more than the order, and shows the recorded reason.

## New checks on a document

| Check | Result |
| --- | --- |
| No land border declaration by the bidder | Serious. Blocks the publish copy |
| A clause on local content that names no proof | Medium |
| An order that a later one has replaced | Suggestion, with the order in force |
| Wrong classes, wrong margin, or a small global tender without approval | Serious for a buyer who is bound. A suggestion for others |

## How it was checked

- 727 tests pass on the Mac, and clippy is clean. CI runs the tests on Windows, Mac and Linux.
- All 17 cases of the task have tests.
- Older tests were changed where the old state was "no text yet", or where a small purchase now has the declaration. The tests on EMD, PBG and payment now say that the State buyer does not follow Make in India, so that the new question does not appear there.

**Source check, by an agent that did not write the rows.** It compared 37 of 40 rows with the stored orders. It found wording that was looser than the orders in several rows and texts, for example on agents, on parts bought abroad and on when the later certificate is allowed. All were corrected. Three rows (MII-24, MII-25, LB-14) rest on GeM GTC 1.29, which it could not open. **Please check these three yourself.** In version 1.26, the note for State buyers speaks of "ATC / STC", while our row says ATC only.

**Independent review, by an agent that did not write the code.** First result: not ready, with 1 serious, 5 medium and 5 small points. Second result: also not ready.

- **Serious, in both reviews.** The check for the land border declaration missed valid declarations, for example with a long title, as a list, or with a line break inside "land border". That would have blocked a correct document.
- **Medium.** The same check accepted some texts that are no declaration. Some drafts without Make in India still asked for proof of local content. The general figure was printed where every item has a higher one. A small purchase lost the section without a word.
- All named points are fixed, with tests. The reviewer's own test sentences were run again after the last fixes. One stays wrong: a single sentence that holds the land border condition and also another undertaking of the bidder is taken for the declaration.
- **The last fixes were not reviewed a third time.** They only change how a document is read for these checks.

## Known limits

- **Length.** The largest T4 sample (turnkey, outside GeM, every module) has exactly the 7,000 words that fit. It goes over once the quantity can be divided, or the Class-II certificate is chosen. The draft then says by how much.
- **Telecommunications** is a stricter sector than electronics in Order No. 4. Network items are listed under electronics. The officer must decide whether a purchase is for telecommunications.
- Rules of single ministries (telecom, medical devices, steel and others) are not in the table. The officer enters them for each item.
- The checks read English wording by patterns. An unusual sentence can be missed or wrongly flagged.

## Copies still needed

The notifications of the electronics ministry of 07.09.2020 and 19.11.2026, the 2026 order on UK suppliers, any State order that adopts either policy, and any change to Order No. 4.

## Next

TASK-015f (help desk question, tables, extra specification lines), then TASK-L1.
