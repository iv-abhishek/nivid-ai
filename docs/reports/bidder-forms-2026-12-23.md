# Bidder forms for T1 and T2, 23 December 2026 (TASK-010)

The ten forms that a T1 or T2 draft can include now have their text. Before, they were headings only.

**Merge pull requests #9, #14, #15, #16 and #17 first.** This branch is built on them.

| Tier | Forms |
| --- | --- |
| T1 | Bidder information, technical compliance sheet, no blacklisting, land border, local content |
| T2, in addition | Covering letter, PBG format, manufacturer authorisation, past experience, financial capacity |

## How they work

- What the department decides, such as the PBG rate, is filled in by the engine. It is the same value as in the body.
- What the bidder, the OEM or the bank fills in is a line or an empty table cell.
- A form speaks of an EMD, a PBG or GeM only if the bid does.
- All ten are unverified. They are marked in the draft and block the publish copy until you mark them in the [verification sheet](../verify/TASK-010.md).
- Tables are now part of the clause data. Word output (TASK-W1) can use them as they are.

## Faults of the reference RFPs that are avoided

- A guarantee form with another period than the clause.
- An old year printed inside a form.
- A financial form that asks for other years than the eligibility clause.

## What a draft looks like now

A turnkey project with its main figures entered. "All" means with every module.

| Tier | Modules | Sections | Forms | Without text | Values missing | Words |
| --- | --- | --- | --- | --- | --- | --- |
| T0 | none | 5 | 0 | 0 | 5 | 220 |
| T1 | none | 23 | 5 | 5 | 31 | 1618 |
| T1 | all | 26 | 5 | 6 | 36 | 1691 |
| T2 | none | 51 | 10 | 13 | 62 | 3504 |
| T2 | all | 56 | 10 | 15 | 70 | 3680 |
| T3 | none | 63 | 17 | 18 | 74 | 3951 |
| T3 | all | 78 | 17 | 29 | 101 | 4402 |
| T4 | none | 73 | 23 | 25 | 77 | 4585 |
| T4 | all | 96 | 25 | 42 | 120 | 5458 |
| T5 | none | 75 | 23 | 27 | 80 | 4662 |
| T5 | all | 99 | 25 | 45 | 125 | 5565 |

**T2 drafts have reached their page limit.** The spec gives T2 up to 10 pages, about 3,500 words. With all values filled in and no modules, a T2 bid has:

| T2 bid | Words |
| --- | --- |
| Goods, on GeM | 3397 |
| Turnkey, on GeM | 3449 |
| Goods, outside GeM | 3659 |
| Turnkey, outside GeM | 3711 |

At least 13 sections still have no text, so every T2 bid will pass the limit once they are written. The ten forms take about 1,300 of the words.

## Checks

- All 399 tests pass on the Mac, and clippy is clean. CI runs the same on Windows, Mac and Linux.
- 24 mistakes were planted in the forms and the table code. The tests catch all of them.
- No form shares eight words in a row with a reference RFP.
- An independent reviewer found faults in the first version. The main ones, now fixed:
  - **Past blacklisting on GeM.** The form asked about a past period. Row ATC-06 says that GeM voids a bid which rejects sellers for a suspension that has ended. On GeM the form now covers the present only, and the body no longer asks for a period.
  - **PBG:** the bank could enter a last date for a demand that is before the end of the guarantee.
  - **Covering letter:** it left no room for a difference that the bidder states in the compliance sheet.
  - **Financial form:** it always asked for an accountant's signature, though the clause also accepts audited accounts.
  - **Bid number:** the forms left it blank even when it was known.
- The same reviewer checked the fixes on 180 drafts and found no fault left in the forms. It named two small gaps in the tests and the loader, which are closed. Those last two changes were checked by the tests only.

## Limits

- **T1 and T2 cannot be published yet,** even with verified forms. Some sections of the body still have no text: 5 or 6 in T1, and 13 to 15 in T2.
- **The 15 other forms,** used from T3 on, are still headings only.
- **No rule rows** for the land border and local content orders are in the rule table, so those two forms rest on no row.

## For your decision (okay / not okay)

**Owner, 24.12.2026: okay to all four.** Points 1 and 2 are done in TASK-011.

1. **Page limit:** count the forms apart from the document, so that the limit applies to the body only? Recommended: okay. Bidders fill in the forms, and a bank guarantee cannot be made shorter.
2. **Body sections next:** write the sections of T1 and T2 that still have no text? Recommended: okay. After that, a T1 or T2 draft has no gap left in its text.
3. **Open questions in the forms:** answer them when you fill in the [verification sheet](../verify/TASK-010.md), under "To check"? They are: a time for demands after the PBG ends and how a PBG is extended; who is exempt from the land border rule; past blacklisting outside GeM; and when a chartered accountant's certificate is enough. Recommended: okay. The forms block publishing until then.
4. **Rule rows for the land border and local content orders:** add them as a task of its own, once you have named or supplied the orders? Recommended: okay.
