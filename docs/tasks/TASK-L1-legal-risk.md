# TASK-L1 — Legal risk layer

**Status: draft. Nothing is built. It waits for the owner's approval.**

**Goal:** for a clause that Nivid suggests or checks, also tell the person preparing the RFP what could go wrong legally, why, what safer wording looks like, and the source. This protects the officers who prepare the RFP.

**Read first:** `docs/SPEC.md`, "Which rule decides", "Reference comments and output files" and "Confidentiality"; `CLAUDE.md`, product rules 1, 3, 5 and 8.

**Not legal advice.** The layer points to a risk and a source. It does not decide, and it never changes the text.

## The comment

In the file copy only:

`Legal risk – <category> – <severity> – <what can go wrong> – Safer wording: <pattern> – Source: <document, section, date> – Not legal advice; high-risk clauses should be vetted by the department's legal cell.`

- The source comes only from the data row. The model never writes a citation.
- Until the owner verifies a row, the source reads "not verified" and shows no document, section or date.
- If no row applies, there is no legal comment. There are no general warnings.
- A legal comment never blocks the publish copy, and the publish copy has none.

## Data: `data/legal_risks.json`

| Field | Meaning |
| --- | --- |
| `id` | `LR-01` and so on |
| `clause_type` | The section id in the master skeleton, such as `disputes` |
| `trigger` | One of the kinds below |
| `category` | `challenge`, `vigilance`, `enforceability`, `dispute_forum`, `statutory`, `drafting` |
| `severity` | `high`, `medium` or `advisory` |
| `risk`, `safer_wording` | Plain text. The wording has slots and no project values |
| `source` | Document, section or para, page, date, citation |
| `level` | The existing levels 0 to 5. Acts and judgments are level 0 |
| `strength`, `source_status` | As in `terms.json` |
| `applies_to` | Route, buyer, value band, procurement type, modules |
| `effective_from`, `effective_to` | A row is used only if it is in force on the bid date |
| `verified`, `to_check` | `verified` is false until the owner checks it |

**Triggers**

| Kind | Fires when |
| --- | --- |
| `text` | A pattern is found, and its exception is not |
| `missing` | The whole document was checked and has no clause of this type, and `applies_to` says it should |
| `finding` | An existing rule fired, such as R002 or R009 to R015 |
| `figure` | A project figure passes a limit held in the row |

`missing` needs the whole document. It stays silent on a part of one.

**Precedence:** as in the spec. For a State buyer, a central order that the State has not adopted is a suggestion, not a warning.

## Seed rows

All are `verified: false`. "Checked" says what I read on 23.12.2026.

| Id | Risk | Trigger | Severity | Source to verify | Checked |
| --- | --- | --- | --- | --- | --- |
| LR-01 | One party alone appoints the sole arbitrator, or the other side must choose from one party's panel | `text` | high | 2024 INSC 857, 08.11.2024, para 169(b) to (e) | Read in the judgment. See note 1 |
| LR-02 | Arbitration is included as a routine, or for disputes above the norm | `text` | medium | Department of Expenditure OM F.1/2/2024-PPD, 03.06.2024, para 7(i) to (iii) | Read in a copy of the order. See note 2 |
| LR-03 | Damages have no cap, or no stated rate or base | `text`, `missing` | medium | Indian Contract Act 1872, s. 74 | Not read |
| LR-04 | Qualification terms or a specification that shut out bidders, with no reasons in the file | `finding` (R001 to R003, R008, ATC-05) | high | Constitution, Article 14; a CVC guideline to be named | Not read. No judgment chosen yet |
| LR-05 | Blacklisting without notice and hearing | `text` | high | Gorkha Security Services v Govt of NCT of Delhi, 2014 | Summaries only. See note 3 |
| LR-06 | Wording that is unclear or disagrees with itself | `finding` (R009 to R011, R013, R015) | medium | The rule that unclear words are read against the drafter. Source to be named | Not read |
| LR-07 | Payment to micro and small enterprises later than 45 days | `figure`, `text` | high | MSMED Act 2006, ss. 15 and 16 | Summaries only. See note 4 |
| LR-08 | The supplier handles personal data and there is no data clause | `missing`, modules or types with software | medium | Digital Personal Data Protection Act 2023, s. 8, and the 2025 Rules | Summaries only. See note 5 |
| LR-09 | Staff are supplied and there is no labour law clause | `missing`, manpower module or facility type | high | The labour codes in force from 21.11.2025 | Summaries only. See note 6 |
| LR-10 | Replies or changes are not sent to every bidder | `text` | high | To be named | Not read |
| LR-11 | All bids may be rejected without giving a reason | `text` | advisory | To be named. The comment says that the reasons must be in the file | Not read |
| LR-12 | Liability or indemnity has no limit | `text`, `missing` | medium | Indian Contract Act 1872; central manual, clause to be named | Not read |
| LR-13 | No governing law or jurisdiction clause | `missing` | advisory | To be named | Not read |
| LR-14 | Stamp paper has a fixed value | `text` | advisory | The State's stamp law, by rule set | Not read |

**Notes that change the seed list**

1. **LR-01 is narrower than first written.** A public body may keep a panel. It may not force the other side to choose from it. The rule for three-member tribunals applies to appointments made after the judgment. The parties may waive the objection in writing after a dispute has arisen.
2. **LR-02 is about the value of the dispute, not of the contract.** The norm is disputes below Rs. 10 crore. Above it, a senior officer may approve arbitration with recorded reasons. The order names central bodies and does not mention the States, so it only suggests to a State buyer.
3. **LR-05:** summaries say the notice must itself state that blacklisting is proposed. The safer wording should include that.
4. **LR-07:** 45 days is the outer limit even if the contract says more. The clock starts at acceptance. Whether "supplier" covers medium enterprises must be read in the Act.
5. **LR-08:** the Rules were notified in November 2025 and start in stages. The duties that matter here appear to start about May 2027. The row needs that start date, so before it the comment only advises. The date must come from the Gazette.
6. **LR-09:** the Minimum Wages Act and the EPF Act were repealed when the labour codes began. A clause that names only the old Acts is out of date. Whether principal-employer liability is worded the same must be read in the codes.

## Legal vetting list

A page in the file copy. It lists every `high` legal comment, with clause, page, risk and an empty column for the legal cell. If there is none, the page says so.

## Steps

1. Failing tests for the table below.
2. Data model and loader for `data/legal_risks.json`, with the seed rows.
3. The `rules-curator` agent fills the sources. The `source-checker` agent compares each with its original. No row without a source is added.
4. Triggers, starting with `finding`, then `text`, `figure` and `missing`.
5. Command line: `nivid-engine legal --project <file> --text <file>`.
6. Verification sheet `docs/verify/TASK-L1.md`, review, report and pull request. Stop.

The Word comments and the vetting page wait for the Word output task. Until then the command line prints them.

## Tests that must pass

| # | Case | Expected |
| --- | --- | --- |
| 1 | Each row, with text or figures that should trigger it | One legal comment |
| 2 | Each row, with safe wording | No comment |
| 3 | A clause that lets both sides appoint, or a panel the other side may ignore | LR-01 stays silent |
| 4 | OEM turnover above the warning limit | The rule warning and the "record reasons" legal comment |
| 5 | A row with no source, category, severity or level | Loading fails |
| 6 | A row that starts after the bid date, or has ended | Not used |
| 7 | An unverified row | "Not verified", with no document, section or date |
| 8 | A central order for a State buyer that has not adopted it | A suggestion |
| 9 | A guidance row that disagrees with a binding row | Not shown |
| 10 | No row applies | No legal comment |
| 11 | A `missing` row on part of a document | No comment |
| 12 | A goods bid with no manpower | LR-09 stays silent |
| 13 | A legal comment of high severity | On the vetting list, and the publish copy is not blocked |
| 14 | The publish copy | No legal comment and no vetting page |
| 15 | No `legal_risks.json` rows for the buyer | `compute`, `terms` and `check-text` give the same results as today |

## Decisions for the owner

1. **When is legal vetting asked for?** Recommended: any `high` legal comment, at any value, and every T5 RFP.
2. **Where does the vetting list go?** Recommended: a page in the file copy only.
3. **New sources:** may the tool hold Acts, judgments and CVC guidelines as rows? The project's sources so far are GeM terms, GFR and government orders. Recommended: yes, each row unverified until you check it.
4. **Spec:** the comment list has no "Legal risk" type. Recommended: add it, with the format above.
5. **Who verifies the legal rows?** Recommended: a lawyer or the department's legal cell checks them, and you mark them verified.

## For the planning chat

- `level` uses the existing 0 to 5, so one precedence rule serves both tables.
- `finding` triggers reuse existing rules, so no limit is written twice.
- `missing` triggers should wait until the reader sees the whole Word file.
