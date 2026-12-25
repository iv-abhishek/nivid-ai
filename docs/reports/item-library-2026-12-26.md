# Item library and specifications, 26 December 2026 (TASK-015, part 015c)

Pick an item from the library, enter the quantity, and Nivid writes the specification, the BoQ, the price schedule and the bidder's compliance sheet from that one list. The library suggests values. The officer confirms them.

## What it does

| Part | Behaviour |
| --- | --- |
| Library | 43 kinds of items in five groups, in `data/items.json`. `nivid-engine items` lists them |
| In the project | `items` stays as it was (name and quantity). New: `specifications`, by the same name |
| For each item | Library entry, unit, own values, lines to leave out, own lines. An item that is not in the library works the same way |
| Suggested values | Marked "[Not confirmed: …]" until the officer confirms the item. This blocks the publish copy. If the library entry changes later, Nivid asks again. A confirmation holds for one entry only |
| No value | The question is asked, and the mark blocks the publish copy |
| Price schedule | Empty columns for the bidder. No price from us |
| Compliance sheet | One line for each requirement, in the same words as the specification |
| GeM category | A note for the officer, not text of the document |
| Old project files | A project without `specifications` gives the same draft as before |

Example:

```json
"items": {"Desktop for the lab": 20, "Reading stand": 7},
"specifications": {
  "Desktop for the lab": {"item": "desktop_computer", "confirmed": "desktop_computer@730b5572", "values": {"memory": 16}},
  "Reading stand": {"unit": "Nos.", "rows": [{"label": "Load it carries", "value": 12, "unit": "kg", "compare": "at_least"}]}
}
```

## The new checks

| Rule | Finds | Effect |
| --- | --- | --- |
| R025 | A suggested specification that is not confirmed | Blocks the publish copy |
| R026 | A brand or model | Advice only |
| R027 | A named operating system or glass without "or equivalent" | Advice only |
| R028 | An exact weight or size | Advice only |
| R029 | A foreign mark or certificate by name, without "or equivalent" | Advice only |

An empty line of a specification is found by R022, which was there before. The advice comments say "Advisory – no specific rule".

## Where the values come from

- The 12 reference RFPs. Eight of them are one family and count as one source. Each item says how many files and how many independent sources it has.
- Where the sources differ, the library has the less strict value and shows the range that was seen.
- If an item stands on one source, Nivid tells the officer so until the item is confirmed.
- Processor makers and models became needs: cores, speed, and "in production, and still supported by its maker". The sources give no cores or speed for desktops, so the officer is asked.
- Values that depend on the project are empty, such as the capacity and backup time of a UPS, or the days that recordings are kept.
- GeM category names were read on 26.12.2026 from stored bids. 21 items have a name. The others say "not confirmed".

## Gaps

- **Projector: not in the library.** None of the 12 RFPs has a specification. It stays out until there is a source.
- **Thin evidence.** 27 of the 43 items stand on one independent source, for example the phone, device management software, servers, storage, access control, detectors and the barrier. Cameras stand on two.
- Only IT goods, furniture for a lab, and security items are covered. Other goods work as the officer's own items.
- The library has values that a maker could still match better than others. The officer reads every line before confirming it.

## How it was checked

- All tests pass on the Mac and clippy is clean. CI runs them on Windows, Mac and Linux.
- 50 sample drafts pass the official Word schema, 6 of them with item tables. This check is a script outside the test suite.
- Word for Mac opened a draft with all 43 items without a repair message (74 pages, 65 tables). The look of the tables was not checked by eye.
- The four advice checks give 63 findings in the 12 reference RFPs. They are real brands, products, marks and one exact size. R025 gives none.
- Old project files: 192 drafts were compared with the version before. None differs.

## Independent review

An agent that did not write the code reviewed it. First result: not ready, with 1 serious, 5 medium and 5 smaller faults.

- **Serious.** A mark that was half deleted, such as "[Not confirmed]" or "[Missing]", went into the publish copy.
- **Medium.** A normal sentence with "missing specification" was blocked. A confirmation still held after the officer changed the item. Two items with the same name after trimming were accepted. Some library entries claimed more than their sources. The check for exact sizes flagged normal limits.
- All are fixed, with tests. The smaller faults are fixed too, except those under "Known limits".

Second review: the fixes hold, but one medium fault was new: a mark that lost only its colon, such as "[Missing specification of X]", was not found. Two normal sentences were still blocked, and two small texts were wrong. All are fixed, with tests. These last fixes were not reviewed again.

## Known limits

- A lone word "Missing" in a table cell, without brackets, does not block. It is also a normal column heading.
- If an officer deletes a whole "Not confirmed" mark by hand, the publish copy is allowed. This follows your decision on part 015a.
- The brand check knows a list of names. It does not find every brand.
- A name with "or equivalent" is still flagged for processors and makers, because a measurable need is better.
- `component_list` for turnkey projects is left to part 015d.

## For the owner

1. **The library values.** They are suggestions from the reference RFPs, and no value is marked as verified. Recommended: accept as a start, because each item must be confirmed by the officer in each project.
2. **Confirmation blocks the publish copy.** Recommended: accept.
3. **Data changes to approve:**
   - `items.json` (new): the library and the words around the tables.
   - `rules.json`: R025 (blocks), and R026 to R029 (advice only). R022 now also finds the marks of an item.
   - `clauses.json`: the table of FM-02 gets one row for each requirement. Its text is unchanged and it is still not verified.
   - `templates/slots.json`: four blanks can be filled from the item list.
   - `comments.json`: R025 also looks at headers, footers, notes and text boxes.
4. **Sources wanted:** a projector specification, and more RFPs with cameras and phones.

One existing test was made narrower: the test that no bid is named in the data now allows the word "desktop" in `items.json` only.

## Files changed

`engine/src/items.rs` (new), `draft.rs`, `document.rs`, `lib.rs`, `main.rs`, `word/build.rs`, the data files named above, and tests, mainly `engine/tests/items.rs` (new).
