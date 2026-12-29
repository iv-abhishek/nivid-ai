# TASK-L1 — Legal risk layer

**Status: both parts built, 30.12.2026. Part 2 waits for the owner.**

**Changed while building part 1:** the seed table below is the first plan. The rows that hold are in `data/legal_risks.json` and in the [verification sheet](../verify/TASK-L1.md). LEG-01 waits for its judgment. LEG-02 is split into LEG-02 (outside GeM) and LEG-17 (on GeM). LEG-03 is advisory. LEG-16 (an officer of the purchaser as arbitrator) is new. The [report](../reports/legal-risk-2026-12-30.md) gives the reasons.

**Goal:** for a clause that Nivid suggests or checks, also tell the person preparing the RFP what could go wrong legally, why, what safer wording looks like, and the source. This protects the officers who prepare the RFP.

**Read first:** `docs/SPEC.md`, "Which rule decides", "Reference comments and output files" and "Confidentiality"; `CLAUDE.md`, product rules 1, 3, 5 and 8.

**Not legal advice.** The layer points to a risk and a source. It does not decide, and it never changes the text.

## Scope

The owner's decision, 23.12.2026: keep it basic. The purpose is to avoid clauses that a court can strike down or that a bidder can challenge. `high` is kept for those. Every other point is `medium` or `advisory` and stays a short comment.

## The comment

In the file copy only. These are the parts it must have. How they look in Word is decided in TASK-W1:

- category and severity
- what can go wrong, in one or two short sentences
- safer wording
- source: document, section, date
- "Not legal advice." For `high`: "Ask your legal cell to vet this clause."

- The source comes only from the data row. The model never writes a citation.
- Until the owner verifies a row, the source reads "not verified" and shows no document, section or date.
- If no row applies, there is no legal comment. There are no general warnings.
- A legal comment never blocks the publish copy, and the publish copy has none.

## Data: `data/legal_risks.json`

| Field | Meaning |
| --- | --- |
| `id` | `LEG-01` and so on |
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
| `checked_by_lawyer` | False at first. It records a lawyer's review. It does not make a row verified |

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
| LEG-01 | One party alone appoints the sole arbitrator, or the other side must choose from one party's panel | `text` | high | 2024 INSC 857, 08.11.2024, para 169(b) to (e) | Read in the judgment. See note 1 |
| LEG-02 | Arbitration is included as a routine, or for disputes above the norm | `text` | medium | On GeM: GTC 1.29, clause on disputes, page 36, which applies the order below. Elsewhere: Department of Expenditure OM F.1/2/2024-PPD, 03.06.2024, para 7(i) to (iii) | Both read, the order in a copy. See note 2 |
| LEG-03 | Damages have no cap, or no stated rate or base | `text`, `missing` | high | Indian Contract Act 1872, s. 74 | Not read |
| LEG-04 | Qualification terms or a specification that shut out bidders, with no reasons in the file | `finding` (R001 to R003, R008, ATC-05) | high | Constitution, Article 14; a CVC guideline to be named | Not read. No judgment chosen yet |
| LEG-05 | Blacklisting without notice and hearing | `text` | high | Gorkha Security Services v Govt of NCT of Delhi, 2014 | Summaries only. See note 3 |
| LEG-06 | Wording that is unclear or disagrees with itself | `finding` (R009 to R011, R013, R015) | medium | The rule that unclear words are read against the drafter. Source to be named | Not read |
| LEG-07 | Payment to micro and small enterprises later than 45 days | `figure`, `text` | high | MSMED Act 2006, ss. 15 and 16 | Summaries only. See note 4 |
| LEG-08 | The supplier handles personal data and there is no data clause | `missing`, modules or types with software | medium | Digital Personal Data Protection Act 2023, s. 8, and the 2025 Rules | Summaries only. See note 5 |
| LEG-09 | Staff are supplied and there is no labour law clause | `missing`, manpower module or facility type | medium | The labour codes in force from 21.11.2025 | Summaries only. See note 6 |
| LEG-10 | Replies or changes are not sent to every bidder | `text` | high | To be named | Not read |
| LEG-11 | All bids may be rejected without giving a reason | `text` | advisory | To be named. The comment says that the reasons must be in the file | Not read |
| LEG-12 | Liability or indemnity has no limit | `text`, `missing` | medium | Indian Contract Act 1872; central manual, clause to be named | Not read |
| LEG-13 | No governing law or jurisdiction clause | `missing`, outside GeM only | advisory | To be named. On GeM the GTC already fixes both | GTC read |
| LEG-14 | Stamp paper has a fixed value | `text` | advisory | The State's stamp law, by rule set | Not read |
| LEG-15 | The seat of arbitration and the courts are in different places, or differ from what the GTC says | `text` | high | On GeM: GTC 1.29, clauses on disputes and on laws, page 36. Elsewhere: to be named | GTC read. See note 7 |

**Notes that change the seed list**

1. **LEG-01 is narrower than first written.** A public body may keep a panel. It may not force the other side to choose from it. The rule for three-member tribunals applies to appointments made after the judgment. The parties may waive the objection in writing after a dispute has arisen.
2. **LEG-02 is about the value of the dispute, not of the contract.** The norm is disputes below Rs. 10 crore. Above it, a senior officer may approve arbitration with recorded reasons. The order itself names central bodies and does not mention the States. On GeM, GTC 1.29 applies it to every contract, so there it is a level 1 rule for State buyers too. Outside GeM it only suggests to a State buyer that has not adopted it.
3. **LEG-05:** summaries say the notice must itself state that blacklisting is proposed. The safer wording should include that.
4. **LEG-07:** 45 days is the outer limit even if the contract says more. The clock starts at acceptance. Whether "supplier" covers medium enterprises must be read in the Act.
5. **LEG-08:** the Rules were notified in November 2025 and start in stages. The duties that matter here appear to start about May 2027. The row needs that start date, so before it the comment only advises. The date must come from the Gazette.
6. **LEG-09:** the Minimum Wages Act and the EPF Act were repealed when the labour codes began. A clause that names only the old Acts is out of date. Whether principal-employer liability is worded the same must be read in the codes.
7. **LEG-15:** on GeM, disputes go to the courts where the buyer's principal place of business is, and the contract is treated as made at the buyer's registered address. See "Seat and courts" below.

## Legal vetting list

The owner's decision, 23.12.2026: a page in the file copy only, and only when there is at least one `high` legal comment. It is not automatic for T4 or T5. It lists each `high` comment, with clause, page, risk and an empty column for the legal cell.

## Seat and courts

The owner's decisions, 23.12.2026.

**On GeM, GeM's own terms decide.** The courts are those at the buyer's principal place of business, and arbitration follows the GTC (version 1.29, clauses on disputes and on laws). The draft fills in no other city.

**Outside GeM, and wherever the GTC leaves it open,** the table below gives the default. The default city comes from the profile. It is stored in `data/legal_defaults.json`, with the source "Owner's decision, 23.12.2026".

| Order | Buyer | City |
| --- | --- | --- |
| 1 | District level | The district headquarters |
| 2 | State level | The State capital, held as data for each State |
| 3 | Central | New Delhi |
| 4 | Any other case, such as a State body based outside the capital | The city of its head office, as a suggestion to confirm |

- The same city goes into the arbitration clause and the jurisdiction clause. The arbitration clause says "seat", not only "venue".
- The user can change it. If the two clauses then differ, LEG-15 fires.
- If arbitration is not included, only the jurisdiction clause is filled.
- **The profile needs new fields:** `issuing_level` (district, State, central), `state`, `district` and `head_office_city`. Today it has only a free-text address, and the engine must not guess from that. A missing field is listed as missing.
- **While building (30.12.2026):** a State or central office also gives its head office city, because without it the engine would have to guess. `district` is the town of the district headquarters. LEG-15 is medium, because no source read supports high. LEG-18 (other courts than those GeM names) is new. See the [report](../reports/seat-and-courts-2026-12-30.md).
- **The table is a product choice, not a rule.** It never replaces what the GTC names.
- **The principal place of business** is also a profile field (`principal_place`). If it is missing, it is listed as missing. The engine does not assume that it is the head office.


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
| 3 | A clause that lets both sides appoint, or a panel the other side may ignore | LEG-01 stays silent |
| 4 | OEM turnover above the warning limit | The rule warning and the "record reasons" legal comment |
| 5 | A row with no source, category, severity or level | Loading fails |
| 6 | A row that starts after the bid date, or has ended | Not used |
| 7 | An unverified row | "Not verified", with no document, section or date |
| 8 | A central order for a State buyer that has not adopted it | A suggestion |
| 9 | A guidance row that disagrees with a binding row | Not shown |
| 10 | No row applies | No legal comment |
| 11 | A `missing` row on part of a document | No comment |
| 12 | A goods bid with no manpower | LEG-09 stays silent |
| 13 | A legal comment of high severity | On the vetting list, and the publish copy is not blocked |
| 14 | No `high` legal comment, in a T5 RFP | No vetting list |
| 15 | The publish copy | No legal comment and no vetting page |
| 16 | No `legal_risks.json` rows for the buyer | `compute`, `terms` and `check-text` give the same results as today |
| 17 | Outside GeM, a district buyer | Its district headquarters, in both clauses |
| 18 | Outside GeM, a State buyer based in the capital | The State capital |
| 19 | Outside GeM, a central body based in New Delhi | New Delhi |
| 20 | Outside GeM, a State body based outside the capital | Its head-office city, as a suggestion |
| 21 | A seat and courts in different cities | LEG-15 |
| 22 | Arbitration not included | Only the jurisdiction clause is filled |
| 23 | Level, State or city missing | Listed as missing. No city is guessed |
| 24 | On GeM, any buyer, such as a central body based outside New Delhi | The courts at its principal place of business. New Delhi is not filled in |
| 25 | The arbitration order, for a State buyer | Binding on GeM. A suggestion outside it |

## Decisions for the owner

1. **Courts on GeM:** decided, 23.12.2026. Follow GeM's terms on GeM, and the owner's order of cities elsewhere.
2. **New sources:** decided, 23.12.2026. Okay. The tool may hold Acts, court judgments and CVC guidelines as rows. Acts are level 0. Supreme Court and High Court judgments are a "court" source within level 0, cited by case name, date, neutral citation and para. CVC guidelines stand at the level the spec gives them. Each row stays unverified until the owner checks it.
3. **Spec:** the comment list has no "Legal risk" type. The planning chat and I recommend adding it, together with the TASK-W1 changes. It matches the author name "Nivid – Legal".
4. **Who checks the legal rows?** The planning chat recommends you, as for all rows. A lawyer's review can be recorded in `checked_by_lawyer`. I recommend getting that review before you mark a `high` row verified.

**Decided, 23.12.2026:** the vetting list needs at least one `high` comment, and goes in the file copy only. The seat and courts follow the table above.

## For the planning chat

- `level` uses the existing 0 to 5, so one precedence rule serves both tables.
- `finding` triggers reuse existing rules, so no limit is written twice.
- `missing` triggers should wait until the reader sees the whole Word file.
