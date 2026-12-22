# TASK-W1 — Word comments, final draft and decision summary

**Status: draft, 23.12.2026. Nothing is built. It waits for the owner's approval.**

**Goal:** everything Nivid finds appears as a normal Word comment on the exact words it is about. An ordinary user can see what was found, why it matters and what to do, and can reply, resolve or delete it in Word. Afterwards Nivid makes a clean final draft and a short decision summary for the competent authority.

**Read first:** `docs/SPEC.md`, "Reference comments and output files"; `CLAUDE.md`, product rules 1, 3, 4 and 5.

## 1. The comment

| Part | Example |
| --- | --- |
| Id and severity | `R003` · High |
| What | Turnover asked is 6 times the bid value. |
| Why it matters | This may keep out capable bidders. It can be questioned by vigilance or in court. |
| What you can do | Keep it, change it or delete it. If you keep it, reply with your reason. |
| Source | Document, para, page and date. Or "Not verified yet". Or "Advisory – no specific rule" |

- **Four kinds, shown by the author name:** `Nivid – Rule`, `Nivid – Legal`, `Nivid – Suggestion`, `Nivid – Missing`. The user can filter by author in Word.
- **Place:** the smallest range that holds the point, such as the figure. A missing item is placed at the heading where it belongs.
- **One comment for each finding.** Findings on the same words are merged into one comment with sections. A merged comment takes the kind and severity of its most serious finding, and lists every id.
- **Safer wording** is shown when the data row has it.
- **The engine writes the text from data.** The model never writes a citation.
- **Short.** The length limit is data, and a test checks it.
- The text of the document is never changed.

## 2. Pages in the file copy only

1. "How to read Nivid comments": one page.
2. Findings summary: id, severity, page, status.
3. Legal vetting list, when TASK-L1 asks for it.

**Page numbers:** Word sets them when it lays out the file, so the engine cannot know them. The summary uses Word's own page reference fields, and shows the clause number as well.

## 3. Round trip

When a reviewed file comes back, Nivid compares it with its own record of the comments it wrote. The record stays on the machine.

| What the user did | Status |
| --- | --- |
| Changed the words the comment is on | Changed |
| Resolved it, or replied, and left the words | Kept. The reply is the reason |
| Resolved it without a reply, and left the words | Kept – reason not recorded |
| Deleted the comment, and left the words | Kept – comment deleted, reason not recorded |
| Deleted the clause | Deleted |
| Nothing | Pending decision |

- A finding that the user kept is not raised again unless the words, or the rule row behind it, change.
- The user's own comments and replies are never touched in the file copy.
- The record lets Nivid tell "deleted by the user" from "never raised". Without it, Nivid says that it cannot tell.
- Changed words are checked again. If the point is still there, a new comment says so.

## 4. Two outputs after the review

- **Final draft:** the document with every Nivid comment and page removed. If the user's own comments are still open, Nivid lists them and asks. The publish copy then removes all comments and all personal and machine metadata, as today's rule says.
- **Decision summary for the competent authority:** a short note sheet, not for publication. It lists each High and Medium finding once: clause, what was flagged, decision, reason in the officer's words, source. Pending ones come first, under "Pending decision". Plain sentences, "Rs.", English only.

An officer's reply may be in Hindi. The summary is English only, so the reply is flagged for the officer to put into English. Nivid does not translate it silently.

Tracked changes that are still open are listed too, because the publish copy must not carry them.

## 5. Word integration

**Stage 1, this task:** Nivid reads and writes `.docx` files. It works offline, and needs no add-in.

**Stage 2, a later task:** a "Check with Nivid" button inside Word. Findings on 23.12.2026, from Microsoft's pages unless marked:

| Question | Office.js add-in | Windows add-in (COM or VSTO) |
| --- | --- | --- |
| Office 2016 | No. It stops at WordApi 1.1; comments need 1.4 | Expected to work. To be tested |
| Office 2019 | No. It stops at WordApi 1.3 | Expected to work. To be tested |
| Office 2021 | Not stated on the page that was read. To be tested | Expected to work. To be tested |
| Office 2024 and 365 | Yes | Expected to work. To be tested |
| Insert, reply, resolve | Yes, in WordApi 1.4 | Expected, through Word's own object model. To be tested |
| Set the author name | **No.** It is read-only, so the four kinds cannot be shown by author | To be tested |
| Offline | Microsoft allows a local copy of its library for internal use only. Offline use is not described | No web library is needed |
| Installing it | A shared folder is for testing only. The other ways named are Microsoft 365 admin, the Marketplace or a SharePoint catalogue | An installer on each PC |

Microsoft ended security updates for Office 2016 and 2019 on 14.10.2025. They still run.

**Recommendation:** a Windows add-in, because it can serve the older versions and needs no internet. First run a small trial on Office 2016, 2019, 2021 and 365. No stage 2 work starts before the owner decides.

## Data and code

- `data/comments.json`: labels, the four kinds, the length limit and the text of the help page.
- Each finding gets "why it matters" and "what you can do" text. For existing rules this is a new field in `rules.json` and `terms.json`. The rules-curator proposes it, and the owner approves the wording.
- `engine/src/word/`: read the parts of a `.docx`, find a range, write comments, read them back, remove them.
- A finding needs a place in the document. Today it has a line of text at most, so `Finding` gets a position.
- The Word reader must also give automatic list numbers, merged cells and whole table cells. The study in TASK-R1 found false alarms and missed findings because these were lost.

**Libraries:** the choice between an existing Rust crate and writing the few XML parts by hand is made in step 1, after checking licence, upkeep and whether unknown parts of the file survive unchanged.

## Steps

1. Test files made by us, with no real bid text. Choose the library.
2. Word reader: text with positions, list numbers, cells, comments and replies.
3. Failing tests, then the comment writer.
4. File copy pages.
5. Round trip and statuses.
6. Final draft, decision summary and publish copy.
7. Command line: `nivid-engine review <file.docx>`, `summary` and `publish`.
8. Open the results in Word on Windows and on a Mac. Review, report and pull request. Stop.

This is large. If the owner agrees, it is built as two pull requests: steps 1 to 4, then 5 to 8.

## Tests that must pass

| # | Case | Expected |
| --- | --- | --- |
| 1 | One finding of each kind | One comment each, with the right author, on the right words |
| 2 | Words split by Word into several pieces | The comment covers exactly those words |
| 3 | A finding inside a table cell | The same |
| 4 | Two findings on the same words | One comment with two sections and both ids |
| 5 | A missing item | A comment at the right heading |
| 6 | An unverified row | "Not verified yet", with no document, para or page |
| 7 | No rule | "Advisory – no specific rule" |
| 8 | The file copy | Help page, summary, and the vetting list only when needed |
| 9 | The publish copy | No comments, no Nivid pages, no open changes, no personal or machine metadata |
| 10 | The document text before and after | The same |
| 11 | Parts of the file that Nivid does not know | Unchanged |
| 12 | A comment resolved with a reply | Kept, with the reason |
| 13 | A comment resolved with no reply | "Kept – reason not recorded" |
| 14 | A comment deleted, words unchanged | Kept, comment deleted, and not raised again |
| 15 | The words changed | Changed, and checked again |
| 16 | A kept finding, then its rule row changes | Raised again |
| 17 | Decision summary | Every High and Medium finding once, pending ones first |
| 18 | Final draft | No Nivid comments |
| 19 | A Hindi reply | Flagged, not translated silently |
| 20 | The user's own comment | Untouched in the file copy, listed before the final draft |
| 21 | File structure | Passes a check against the Word format |
| 22 | Word on Windows and Mac | Opens with no repair prompt. Checked by hand |

## Decisions for the owner

1. **Author name:** decided by the planning chat, 23.12.2026. The four names replace "Procurement Review". The spec line is changed in this pull request, so merging it accepts the change.
2. **Deleted comments:** should the decision summary show them as "kept – comment deleted, reason not recorded"? Recommended: yes, so that the competent authority sees every High and Medium point.
3. **Two pull requests** instead of one. Recommended: yes.
4. **Stage 2:** decided by the planning chat, 23.12.2026. A small trial of a Windows add-in comes later. It is not in this task.
