# Study of 12 reference RFPs (TASK-R1)

Date: 2026-12-23. Read-only research. No rule, engine code or source file was changed.

**The short version**

- Eight of the 12 RFPs (S1 to S8) come from one base text, so their mistakes repeat. The other four (O1 to O4) are separate families.
- The [master skeleton](../../data/templates/master-skeleton.json) has 123 sections. 17 of them need a rule that we do not have.
- Today's text checks catch repeated words and other scripts well. They catch none of the wrong cross-references or figures that do not agree. R013 missed its target in all eight S files.
- The most useful new checks compare one part of the document with another: warranty against PBG, eligibility against forms, annexure list against text.

## How to read this

The RFPs are labelled so that no department, quantity or value enters the repo. The key is in `sources/reference-rfps/LABELS.md`, which git ignores.

| Label | What it is | Tier by value | Words |
|---|---|---|---|
| S1 | Computer lab, T5 pair for the junior level | T5 | 26,854 |
| S2 | Smart class, T5 pair for the junior level | T5 | 26,004 |
| S3 | Computer lab, full turnkey, senior level | T5 | 31,032 |
| S4 | Smart class, full turnkey, senior level | T5 | 29,433 |
| S5 | Computer lab, large configuration | T5 | 27,012 |
| S6 | Computer lab, middle configuration | T4 | 26,804 |
| S7 | Computer lab, small configuration | T5 | 25,905 |
| S8 | Smart class, senior level | T5 | 26,050 |
| O1 | Monitoring system with software and operations | value left blank | 15,262 |
| O2 | Security system with a control room | T5 | 26,915 |
| O3 | Small classroom equipment bid | total left blank | 2,888 |
| O4 | Devices for field staff, goods | T5 | 15,368 |

Tiers for S5 to S8 use unit cost times quantity. Section references are to the RFP's own parts and clauses.

**Limits of the study**

- The text was read from the Word files by script. Automatic numbers, merged cells and pictures were lost. Findings that something is blank or missing were checked again in the Word files where a review doubted them, not everywhere.
- Two helper agents' readings of O2, O3 and O4 and one of O1 were used. The main claims were checked against the text; the smaller ones were not all checked.
- No statement here is legal advice, and no rule row was verified.

## 1. Size of each part

Words, then pages where Word recorded them. S3 and S4 recorded only some page breaks, so their page counts are too low in Parts 2 and 7. O1 to O4 recorded almost none, so only words are given.

| Part | S1 | S2 | S3 | S4 | S5 | S6 | S7 | S8 |
|---|---|---|---|---|---|---|---|---|
| Front matter | 782 / 6 | 797 / 6 | 880 / 6 | 879 / 6 | 795 / 5 | 782 / 6 | 780 / 5 | 800 / 6 |
| 1 Background, instructions | 8,448 / 23 | 8,433 / 23 | 9,064 / 23 | 8,876 / 23 | 8,467 / 23 | 8,434 / 23 | 8,431 / 23 | 8,442 / 22 |
| 2 Scope of work | 3,104 / 11 | 3,101 / 11 | 5,283 / 7 | 4,819 / 7 | 3,125 / 12 | 3,067 / 12 | 2,955 / 11 | 3,121 / 12 |
| 3 Contract terms | 4,493 / 18 | 4,493 / 18 | 4,490 / 18 | 4,490 / 18 | 4,498 / 18 | 4,493 / 18 | 4,497 / 18 | 4,493 / 18 |
| 4 Payment | 741 / 2 | 739 / 1 | 880 / 2 | 880 / 2 | 742 / 2 | 741 / 2 | 740 / 2 | 745 / 2 |
| 5 Service levels | 1,085 / 2 | 1,073 / 2 | 1,725 / 2 | 1,725 / 2 | 1,094 / 2 | 1,085 / 3 | 1,085 / 3 | 1,073 / 2 |
| 6 Duration | 141 / 1 | 141 / 1 | 157 / 1 | 157 / 1 | 141 / 1 | 141 / 1 | 141 / 1 | 141 / 1 |
| 7 Schedule A | 3,243 / 17 | 2,456 / 11 | 3,758 / 1 | 2,818 / 1 | 3,332 / 18 | 3,244 / 17 | 2,477 / 16 | 2,441 / 11 |
| 8 Annexures | 4,164 / 35 | 4,168 / 35 | 4,193 / 35 | 4,187 / 35 | 4,168 / 35 | 4,164 / 35 | 4,158 / 35 | 4,191 / 37 |

These leave out the contents list, so they add up to a little less than the totals above.

| O1 | Words | O2 | Words | O4 | Words |
|---|---|---|---|---|---|
| Front, bid particulars, background | 1,500 | Front, data sheet, background | 1,627 | Front, data sheet, acronyms, background | 1,360 |
| Scope and functional needs | 3,990 | Instructions, evaluation, award | 5,843 | Scope and roles | 1,362 |
| Timeline, roles, operations | 2,024 | Definitions | 470 | Warranty and service | 1,359 |
| Service levels | 699 | Contract terms (ATC, GCC, SCC) | 3,174 | Delivery, samples, inspection | 1,482 |
| ATC and contract terms | 3,043 | Scope of work | 5,022 | Instructions and evaluation | 2,016 |
| Annexures | 2,344 | Payment and service levels | 1,661 | Service levels and payment | 660 |
| Schedules | 1,662 | Schedules, data and security | 4,429 | Schedule A and contract terms | 1,945 |
| | | Annexures and price schedule | 4,689 | Annexures | 5,184 |

O3 is 2,888 words with no heading styles, so it is not split.

**What the sizes show**

- S6 is a T4 bid, and its parts add up to 117 pages. The spec says 10 to 20 pages for T4. It carries the same contract text as the T5 bids.
- Part 3 is within 8 words of the same length in all eight S files. It is boilerplate, and it can come from the clause library.
- O4 is a T5 goods bid in about 15,000 words. It is the best model for a goods RFP that stays short.

## 2. Master skeleton

`data/templates/master-skeleton.json` lists each section once, with its kind, proposed tiers, modules, the RFPs that have it, slot names and rule ids. The engine does not use it yet.

| Kind | Sections |
|---|---|
| Fixed text | 50 |
| Rule-checked | 40 |
| Project input | 17 |
| Module | 16 |

**Sections that should be checked but have no rule row (17):** sub-contracting; legal entity; staff and local office; land border; Make in India; technical scoring; split award; quantity variation; disputes; pre-delivery inspection; acceptance; insurance; order of precedence; liquidated damages; service levels; recurring service levels; penalty rules.

Where a section has a row, the row may cover only part of it. The tiers are a proposal for the owner.

## 3. Quality findings

"Caught" means the checker reported it when run on the text of that RFP. Existing rules that need project figures (R001 to R008) were not run, because the figures sit in the draft text and the engine reads them from the project file.

### 3.1 Cross-references

| Finding | Where | Caught by |
|---|---|---|
| Annexures never mentioned in the body: 13 of 17 | S1, S2, S5 to S8 | nothing |
| The same: 11 of 17, and 12 of 17 | S3, S4 | nothing |
| The same: one annexure each | O1 (pre-bid format), O3 (price schedule) | nothing |
| Body sends the bidder to a Schedule B (locations) that is not in the file | S1 to S8 | nothing |
| The termination list numbers its own opening and closing text as if they were events, so it runs (1) to (11) with nine events | S1 to S8 | nothing. The references to it are right |
| ATC note cites a page number of another document | S1 to S8 | nothing |
| The assignment clause talks about replacing the bidder, not about assignment | S1 to S8 | nothing |

O2 and O4 refer to every annexure they have.

### 3.2 Figures that do not agree

| Finding | Where | Caught by |
|---|---|---|
| PBG is said to last until the project ends, and also only until 18 months before the five-year warranty ends | S1, S2, S5 to S8 | nothing. PBG-07 (unverified) covers this, but needs the figures |
| Hardware maintenance is three years, but the warranty is five | S2, S8 | nothing |
| Some items carry a one or three-year warranty, but the project says five | S3, S4 (router) | nothing |
| EMD guarantee runs from the end of bid validity in the clause, but only 60 days from the bid due date in the form. Bids stay valid far longer, so a guarantee in that form would lapse first | S1 to S8 | nothing |
| The financial form asks for older years than the eligibility clause | S2, S3, S4, S5, S8 | nothing |
| EMD guarantee runs 60 days beyond bid validity; our row says 45 | S1 to S8 | EMD-05 (unverified), if the figure is in the project file |
| First training is due in 45 days from installation in one place and 90 days from contract in another | S1, S2, S5 to S8 | nothing |
| One clause speaks of one engineer for two districts. The staff table has one for each division (S1, S2) or none (S5 to S8) | S1, S2, S5 to S8 | nothing |
| Service centres at division level in the body, at district level in the annexure | S1 to S8 | nothing |
| Bidders attend the financial opening in one clause, and need not attend in another | S1 to S8 | nothing |
| Card readers outnumber what the listed controllers can serve; the file itself notes it | O2 | nothing |
| Two different site counts, with a note that the buyer must confirm | O1 | nothing |
| Operator months cover one year; operations run for five | O1 | nothing |
| Score bands leave gaps (for example between 89 and 90) | O1 | nothing |
| Warranty is one year from handover, or a set time from delivery "whichever is earlier", so it can be shorter than a year | O4 | nothing |

### 3.3 Leftovers, symbols and wording

| Finding | Where | Caught by |
|---|---|---|
| Rupee symbol where the house style is "Rs." | once in each of S1 to S8, about 25 lines in O2 | nothing |
| "or or" | S1, S2, S4 to S8 | R010 |
| "any any" | S1, once | R010 |
| "the the" | S1, S6 | R010 |
| Text in another script inside an order number, partly garbled in S | S1 to S8, O1 (title), O3 | R012 |
| An old year printed inside the EMD and PBG forms | S1 to S8 | nothing |
| Stray bracket at the end of the L1 clause | S1 to S8 | nothing |
| Drafting notes such as "[buyer] to confirm" or "to be filled in before publication" | O1, O2, O4 | nothing. R009 does not know these words |
| Key figures still blank as underscores: value, turnover, experience, site counts | O1, O3 | nothing. R015 only looks for "[insert" |
| Panel wording left in a bid that buys televisions | S7 | nothing |
| Clause names only one OEM although three are asked for | S3 | nothing |
| A list jumps from (ii) to (iv); price schedule numbers skip | S1, S3 | nothing |
| Terms used but not defined ("bid due date", "contract value", CRAC) | O2, O3 | nothing |

The planning chat reported "any any" three times in S1. The file has it once, in the panel OEM experience clause.

### 3.4 Terms to check against the limits

These need the owner. They are pointers, not conclusions.

| Finding | Where | Row |
|---|---|---|
| OEM turnover is about four times the bid value or just above | S5, S6, S7 | R002, R003 |
| OEM turnover is between two and four times the bid value | S3, O2, O4 | R003 |
| Bidder must meet the quantity **and** the value test | S1 to S8 | R013, which misses it (see 3.5) |
| Micro and small enterprises must pay EMD | O2 | ATC-02, MSE-05, EMD-07. All are unverified |
| Paper copy of the power of attorney is asked for | S1 to S8, O2 | ATC-07, if it decides qualification. O2 says a missing copy can lead to rejection |
| Bids may be in Hindi or English | O2 | none. The bid document itself is in English |
| Samples are sent for testing, and the text does not clearly say this is after award | S1 to S8 | ATC-10. O4 states it clearly |
| A named product certification, and a demand that the panel OEM owns the software source code | O3 | ATC-05, to be checked |
| GeM's general terms are placed above the ATC | O1 | none. The spec puts the ATC first |
| Delay damages are 0.1% of the performance security per week, capped at that security, which is very low | S1 to S8 | none. O1 to O3 use 0.5% per week, up to 10% of the contract value |
| Payment depends on money arriving from the department | S1 to S8, O2, O3, O4 | PAY-08 for small enterprises outside GeM |
| The buyer may end the contract "for any reason" | S1 to S8, O2 | none. See TASK-L1 |

No RFP asks for a tender fee. None of the 12 has an integrity pact.

### 3.5 How today's checks did

| Rule | Result |
|---|---|
| R010, R012 | Correct on every hit |
| R013 | **Missed all eight.** The two tests sit on separate lines of one table cell, and the check reads one line at a time. With the lines joined, it fires in all eight |
| R011 | Four hits in each S file, all false. The list goes on, but Word's automatic numbers are not in the text, so the check cannot see it. Two more in O2 |
| R009 | Two hits in each S file, on "Rs. XXX" inside the EMD and PBG forms. These are blanks for the bidder, so they are false alarms |
| R014 | Flags "key personnel" in turnkey bids. O1 and O2 need such staff for operations, and S uses the words for the buyer's staff in training. All are false alarms |

## 4. The four T5 school RFPs compared

S1 and S2 are one pair, S3 and S4 the other.

| What differs | S1, S2 | S3, S4 | Is it a problem? |
|---|---|---|---|
| Items, quantities, bid value, class levels | differ | differ | Project input |
| Bidder turnover and experience | ratio of the value | ratio of the value | Project input. Experience uses 80, 50 and 40% in all four. Turnover is about 40% of the value in S1 and about 50% in the others |
| OEM turnover | S1 below the bid value, S2 about twice | S3 about twice, S4 about twice | Department ratio. S3 uses one round figure for three OEMs, so it does not follow a ratio |
| Time to go-live | about three months | six months | Project input |
| Payment on delivery | 65% | 75% | Project input |
| Recurring services | learning software licence only | the same, plus internet, training and a project unit | Module |
| Site survey, governance, data protection | none | present | Module |
| Price schedule in the RFP | none | present, with an L1 basis | Should be in all T5 bids |
| Split of the order for local suppliers | none | present | Rule-checked, no row yet |
| Warranty | S1 five years; S2 five and three | five, but three for some items | **Inconsistency** |
| PBG validity | ends before the warranty | two months after it | **Inconsistency in S1, S2.** S3 and S4 are right |
| First training | 45 days and 90 days | one time limit | **Inconsistency in S1, S2** |
| Engineer coverage | two figures | one | **Inconsistency in S1, S2** |
| "Assignment", Schedule B, page number, garbled order number | same faults | same faults | **Inherited from the base text** |

S3 and S4 fixed several faults of the base text. They are the better source for a turnkey template.

## 5. Proposed new rules

For the owner to accept or refuse. None is added. N1, N3 and N4 would have caught the most serious faults.

| No. | Check | Would catch | Kind |
|---|---|---|---|
| N1 | Every annexure and schedule is mentioned in the body, and every mention exists | S1 to S8, O1, O3 | Document check |
| N2 | Each figure in the data sheet equals the body (EMD, PBG, validity, warranty, delivery) | none of the 12 as read; a safeguard | Document check |
| N3 | PBG lasts beyond the longest warranty; every item warranty equals the project's | S1 to S8 | Uses PBG-07 |
| N4 | The same event has one time limit everywhere (training, go-live, service centres) | S1, S2, S5 to S8 | Document check |
| N5 | Blanks and drafting notes outside forms: underscores, "to confirm", "to be filled in" | O1, O2, O3, O4 | Extends R009, R015 |
| N6 | Rupee symbol; use "Rs." | S1 to S8, O2 | House style |
| N7 | A year inside a form that is older than the bid, or differs from the eligibility clause | S1 to S8 | Document check |
| N8 | List numbers have no gap, and a cited clause exists | S1, S3 | Document check |
| N9 | An item or OEM in the text that is not in the project | S3, S7 | Document check |
| N10 | Score bands meet with no gap | O1 | Document check |
| N11 | Order of precedence follows GeM: ATC, then STC, then GTC | O1 | Needs a source row |
| N12 | Damages: a stated rate, base and cap | S1 to S8 | Needs a source row |
| N13 | Capitalised terms are defined and used in one form | O2, O3 | Document check |

**Fixes to today's checks**

| No. | Fix |
|---|---|
| F1 | R013 reads a whole table cell, not one line |
| F2 | R009 skips forms, as R015 already does |
| F3 | R011 waits until the Word reader supplies the automatic numbers |
| F4 | R014 allows key personnel in turnkey bids that have the manpower or operations module |

## 6. Decisions for the owner

| No. | Decision | Recommendation |
|---|---|---|
| 1 | Which new checks N1 to N13 to build | N1, N3, N4 and N5 first |
| 2 | Fixes F1 to F4 | Yes. F3 waits for the Word reader |
| 3 | Tiers in the skeleton | Accept as a start, and correct them when templates are built |
| 4 | Sources for N11, N12 and the 17 sections with no row | Let the rules agent propose rows, all unverified |
| 5 | Which [clause candidates](clause-candidates.md) to draft first | CC-01, 04, 06, 08, 12, 15, 17, 18, 28 and 29 |
| 6 | The points in section 3.4 | Read them. They are limits, so the choice is yours |

## Appendix: section trees

Names, ratings and site words are replaced. `[name]` marks a removed name.

### S1 to S8 (shared base)

- PART 1 – BACKGROUND & INSTRUCTIONS TO BIDDERS
  - Background Information
  - Basic Information
  - Background
  - About [name]
  - Instructions to the BIDDERS
  - General
  - Brief Description of the Bidding Process
  - Compliant Tenders / Completeness of Response
  - Code of integrity
  - Pre-Bid Meeting & Clarifications
  - BIDDERs Queries
  - Responses to Pre-Bid Queries and Issue of Corrigendum
  - Key Requirements of the Bid
  - Right to Terminate the Process
  - Tender Fees
  - Subletting, Sub-contracting and Consortium/JV
  - Earnest Money Deposit (EMD)
  - Bid Submission
  - Authentication of Bids
  - Preparation and Submission of Proposal
  - Proposal Preparation Costs
  - Language
  - Venue & Deadline for Submission of proposals
  - Late Bids
  - Evaluation process
  - Tender Validity
  - Tender Opening
  - Tender Evaluation
  - Reverse Auction (RA)
  - Pre-Qualification (PQ) / Eligibility Criteria
  - Commercial Bid Evaluation
  - Appointment of the Service Provider
  - Award Criteria
  - Right to Accept Any Proposal and To Reject Any or All Proposal(s)
  - Notification of Award
  - Signing of Contract
  - Failure to Agree with the Terms and Conditions of the Tender
  - Fraud and Corrupt Practices
  - Conflict of Interest
  - Definition
- PART 2 – SCOPE OF WORK
  - Scope of Work
  - Objective:
  - Project Component
  - Overview/Background
  - Supply of [item set] hardware & software
  - Installation & Configuration Application software for [item set]
  - Device Management Application for IFP, OPS and Desktop
  - Technical Specifications of [item set]
  - Help Desk Support
  - Manpower Deployment
  - Training and Capacity Building
  - Delivery
  - Hardware / Goods Insurance
  - Roles & Responsibilities of Stakeholders
- PART 3 – GENERAL & ADDITIONAL TERMS AND CONDITIONS OF CONTRACT
  - Additional terms (no heading style in the file)
    - Performance bank guarantee
    - Right to vary quantity
    - Warranty and hardware maintenance
    - Software maintenance
  - General conditions
    - Confidential information
    - Change in laws
    - Force majeure
    - Settlement of disputes
    - Arbitration
    - Extensions of time
    - Termination
    - Payment upon termination
    - Assignment
    - Other conditions
    - Risk purchase
  - Special conditions
    - Permits and approvals
    - Pre-delivery inspection
    - Acceptance testing and go-live
    - Audit by third party
    - Insurance cover
    - Test procedure for sample hardware
    - Exit management: transfer of assets, cooperation, information and data, exit plan
    - Note that the ATC overrides
- PART 4 – PAYMENT TERMS
  - Payment Terms
- PART 5 – SERVICE LEVEL REQUIREMENTS & PENALTY
  - Service Level Requirement and Damages
  - LMS with Content & DMS (Operational)
- PART 6 – PROJECT DURATION
  - Project Duration
- PART 7 – SCHEDULE A
  - Technical Specifications for mentioned hardware and software
    - One specification table for each item
- PART 8 – ANNEXURES (FORMS & FORMATS)
  - Annexure 1: Covering Letter
  - Annexure 2: General Information of the BIDDER
  - Annexure 3 – Pre-Bid Query Format
  - Annexure 4 –Format for Bank Guarantee for EMD
  - Annexure 5 – Performance Bank Guarantee Format
  - Annexure 6 – Format for Power of Attorney
  - Annexure 7 – No Deviation Certificate
  - Annexure 8 – Certificate for Blacklisting
  - Annexure 9 - Self-Declaration on BIDDERs registration with the Competent Authority
  - Annexure 10 – Declaration of total responsibility by the BIDDER
  - Annexure 11 – Format of MAF/Authorization Letter to be issued by OEMs
  - Annexure 12 – Declaration for establishing District wise Service Centers by OEM
  - Annexure 13 – Past Experience Format: Criteria for Evaluation and Technical Qualification
  - Annexure 14– Financial Capacity
  - Annexure 15-Self-Declaration on Non-Bankruptcy and Non-Insolvency of BIDDER
  - Annexure 16 - Format for CV of the Resource
  - Annexure 17: Undertaking for Manufacturing Capability

**Only in S3 and S4:** site survey and implementation planning; internet connectivity (scope, specification, service levels); project management unit (scope, service levels, payment part); bidder’s implementation team; reporting, governance and data protection; recurring service levels for training, device management and insurance; price schedule in Part 2; Wi-Fi router specification. S3 also has a demonstration lab, furniture and television specifications.

### O1

- About this Document
- Section 1 – Bid Particulars
  - 1.1 Key details
  - 1.2 Abbreviations
- Section 2 – Introduction and Background
  - 2.1 About the [name]
  - 2.2 Present situation
  - 2.3 Objectives
  - 2.4 Guiding principles
- Section 3 – Integrated Scope of Work
  - 3.1 Overview
  - 3.2 Coverage and sizing
  - 3.3 Component A – Integrated Command and Control Centre
  - 3.4 Component B – site-level integration and upgrade
  - 3.5 Body-worn cameras for on-site staff
  - 3.6 Component C – AI video analytics
  - 3.7 Component D – Video management, streaming and storage
  - 3.8 Component E – event monitoring application
  - 3.9 Component F – Operations and maintenance
  - 3.10 Component G – Training, documentation and exit
  - 3.11 Out of scope
  - 3.12 Bill of Material
    - Part A – Integrated Command and Control Centre at [name] headquarters (one time)
    - Part B – Standard kit for each site (supplied at every site)
    - Part B (optional) – Additional items at site, as required after the approved survey (unit rates)
    - Part C – Software and licences (one time, valid for the contract period)
    - Part D – Hosting and connectivity (recurring)
    - Part E – Operations, maintenance and manpower (recurring)
    - Part F – Training
  - 3.13 Manufacturer’s Authorisation
- Section 4 – Functional and Technical Requirements
  - 4.1 General requirements
  - 4.2 AI video analytics – events to be detected
  - 4.3 Video management system and storage
  - 4.4 event monitoring application
  - 4.5 Hardware – minimum specifications
  - 4.6 Security and data protection
- Section 5 – Implementation Timeline, Deliverables and Acceptance
  - 5.1 Timeline
  - 5.2 Deliverables
  - 5.3 Acceptance
- Section 6 – Roles and Responsibilities
  - 6.1 Responsibility matrix
  - 6.2 Detailed responsibilities
  - 6.3 Project team of the Service Provider
- Section 7 – Operations and Maintenance for the service period
  - 7.1 Period
  - 7.2 Comprehensive warranty
  - 7.3 Software support and updates
  - 7.4 Preventive maintenance
  - 7.5 Helpdesk and field support
  - 7.6 ICCC operations
  - 7.7 Hosting, storage and connectivity
  - 7.8 Reports and reviews
- Section 8 – Service Levels and Penalties
  - 8.1 Definitions
  - 8.2 Service level table
  - 8.3 Penalty rules
- Section 9 – Buyer’s Additional Terms and Conditions (ATC)
  - 9.1 General
  - 9.2 Eligibility criteria
  - 9.3 Documents to be uploaded with the technical bid
  - 9.4 Structure of the technical proposal
  - 9.5 Technical evaluation and Proof of Concept
  - 9.6 Financial evaluation, Reverse Auction and award
  - 9.7 EMD and Performance Security
  - 9.8 Make in India, MSE preference and land border
  - 9.9 Consortium, sub-contracting and OEMs
  - 9.10 Payment terms
  - 9.11 Variation of quantity
  - 9.12 Rejection of bids
  - 9.13 Fraud, corruption and conflict of interest
- Section 10 – General and Special Conditions of Contract
    - 10.1 Contract period
    - 10.2 Order of precedence
    - 10.3 Performance Security
    - 10.4 Liquidated damages for delay
    - 10.5 Inspection and testing
    - 10.6 Ownership and intellectual property
    - 10.7 Data protection and confidentiality
    - 10.8 Insurance
    - 10.9 Force majeure
    - 10.10 Termination for default
    - 10.11 Termination for convenience
    - 10.12 Change control
    - 10.13 Audit
    - 10.14 Exit management
    - 10.15 Limitation of liability
    - 10.16 Indemnity
    - 10.17 Compliance with laws and labour
    - 10.18 Non-assignment
    - 10.19 Dispute resolution
    - 10.20 Governing law and jurisdiction
- Annexures – Forms and Formats
  - Annexure 1 – Undertaking of Acceptance of Terms
  - Annexure 2 – Bidder Profile
  - Annexure 3 – Pre-bid Query Format
  - Annexure 4 – Eligibility Compliance Checklist
  - Annexure 5 – Technical Compliance Statement
  - Annexure 6 – Declaration on Blacklisting and Insolvency
  - Annexure 7 – Declaration under Rule 144(xi) of GFR, 2017
  - Annexure 8 – Manufacturer’s Authorisation Form
  - Annexure 9 – Format for Similar Work Experience
  - Annexure 10 – Format for CV of Key Personnel
  - Annexure 11 – Price Breakup Format (with the financial bid only)
  - Annexure 12 – site Survey Data Format
- Schedule A – Technical Specifications
    - Part A – Integrated Command and Control Centre at [name] headquarters (one time)
    - Part B – Standard kit for each site (supplied at every site)
    - Part B (optional) – Additional items at site, as required after the approved survey (unit rates)
    - Part C – Software and licences (one time, valid for the contract period)
    - Part D – Hosting and connectivity (recurring)
    - Part E – Operations, maintenance and manpower (recurring)
    - Part F – Training
- Schedule B – List of site

### O2

- Data Sheet & Tender Schedule
- 1. Background Information
  - 1.1. Basic Information
  - 1.2. Background
  - 1.3. About [name]
  - 1.4. Role and Responsibilities of [name] as Nodal Agency
- 2. Instructions to the BIDDERS
  - 2.1. General
  - 2.2. Brief Description of the Bidding Process
  - 2.3. Compliant Tenders / Completeness of Response
  - 2.4. Code of Integrity
  - 2.5. Bid Related Queries & Clarifications
    - 2.5.1. BIDDERS Queries
    - 2.5.2. Responses to Pre-Bid Queries and Issue of Corrigendum
  - 2.6. Key Requirements of the Bid
    - 2.6.1. Right to Terminate the Process
    - 2.6.2. Tender Fees
    - 2.6.3. Earnest Money Deposit (EMD)
    - 2.6.4. Subletting and Sub-contracting
- 3. Bid Submission
- 4. Authentication of Bids
- 5. Preparation and Submission of Proposal
  - 5.1. Proposal Preparation Costs
  - 5.2. Language
  - 5.3. Venue & Deadline for Submission of Proposals
  - 5.4. Late Bids
- 6. Evaluation Process
  - 6.1. Tender Validity
  - 6.2. Tender Opening
  - 6.3. Tender Evaluation
- 7. Criteria for Evaluation
  - 7.1. Pre-Qualification (PQ) / Eligibility Criteria
    - 7.1.1. Eligibility criteria to be fulfilled by the BIDDER
    - 7.1.2. Eligibility criteria to be fulfilled by the IP Camera OEM
  - 7.2. Technical Compliance
- 8. Commercial Bid Evaluation
- 9. Appointment of the Implementing Agency
  - 9.1. Award Criteria
  - 9.2. Right to Accept Any Proposal and Reject Any or All Proposals
  - 9.3. Notification of Award
  - 9.4. Signing of Contract
  - 9.5. Failure to Agree with the Terms and Conditions of the Tender
  - 9.6. Fraud and Corrupt Practices
  - 9.7. Conflict of Interest
- 10. Definitions
- 11. Additional Terms & Conditions (ATC)
  - 11.1. EMD Exemption
  - 11.2. Performance Bank Guarantee
  - 11.3. Right to Vary Quantity
  - 11.4. Warranty & Maintenance
- 12. General Conditions of Contract (GCC)
  - 12.1. Confidential Information
  - 12.2. Change in Laws and Regulations
  - 12.3. Force Majeure
  - 12.4. Settlement of Disputes
  - 12.5. Arbitration
  - 12.6. Extensions of Time
  - 12.7. Termination
  - 12.8. Payment upon Termination
  - 12.9. Assignment
  - 12.10. Other Conditions
  - 12.11. Risk Purchase
- 13. Special Conditions of Contract (SCC)
  - 13.1. Permits and Approvals
  - 13.2. Factory Acceptance Test (FAT) and Pre-Delivery Inspection (PDI)
  - 13.3. Insurance Cover
  - 13.4. Working in a Live Premises
  - 13.5. Exit Management
    - 13.5.1. Transfer of Assets
    - 13.5.2. Cooperation and Provision of Information
    - 13.5.3. Exit Management Plan
  - 13.6. Priority of Contract Documents
  - 13.7. Interpretation of Clauses and Schedules
  - 13.8. Precedence of GeM Terms and Conditions
- 14. Scope of Work
  - 14.1. Project Objective
  - 14.2. Project Components
  - 14.3. Overview
  - 14.4. Scope of Work (SOW) – Project Implementation Phases
    - Phase-I: Project Initiation, Site Survey and Planning
    - Phase-II: Design and Engineering
    - Phase-III: Procurement, FAT and Pre-deployment
    - Phase-IV: Building-wise Installation, Testing and Commissioning
    - Phase-V: Integration, Final Go-Live, Training and Handover of Operations
    - Phase-VI: Operation & Maintenance for the service period
  - 14.5. Supply Items and Services
    - 14.5.1. Bill of Material
    - 14.5.2. Items in [name] scope (not to be quoted)
    - 14.5.3. Other considerations
    - 14.5.4. CCTV system architecture
    - 14.5.5. Video management system and video analytics
    - 14.5.6. Access control and gate security
    - 14.5.7. IP public address system (to a named standard)
    - 14.5.8. Network, passive and power infrastructure
    - 14.5.9. Command Control Centre
    - 14.5.10. Communication
    - 14.5.11. Recording and storage
    - 14.5.12. Training
    - 14.5.13. Operation and Maintenance for the service period
    - 14.5.14. CCC operation and minimum manpower
    - 14.5.15. Incident management and helpdesk
    - 14.5.16. Monitoring and reporting
    - 14.5.17. Delivery
    - 14.5.18. Roles and Responsibilities of Stakeholders
    - 14.5.19. Project Duration
    - 14.5.20. Timeline of Execution
- 15. Payment Terms
  - 15.1. Payment milestones for Parts A, B and C (CAPEX)
  - 15.2. Payment for Part D (O&M)
  - 15.3. Basis of Payment and Joint Verification
  - 15.4. Submission of Invoices and Supporting Documents
  - 15.5. Payment Processing Timeline and Mode
  - 15.6. Disputed Claims
  - 15.7. SLA Penalties and Liquidated Damages
  - 15.8. Statutory Taxes and Deductions
  - 15.9. Completeness of Supply
- 16. Service Level Requirement and Damages
  - 16.1. Fault priority and resolution time
  - 16.2. Service level table
  - 16.3. Penalty rules
- 17. Schedule-A: Technical Specifications
  - 17.1. Active components (Part A)
  - 17.2. Passive components (Part B)
  - 17.3. Command Control Centre (CCC) (Part C)
  - 17.4. General requirements
- 18. Schedule B: Building Groups and Phasing
- 19. Data Ownership, API Integration, Security and Privacy
- Annexure 1: Covering Letter
- Annexure 2: General Information about the BIDDER
- Annexure 3: Pre-Bid Query Format
- Annexure 4: Format for Bank Guarantee for Earnest Money Deposit (EMD)
- Annexure 5: Performance Bank Guarantee Format
- Annexure 6: Format for Power of Attorney
- Annexure 7: No Deviation Certificate
- Annexure 8: Certificate for Blacklisting
- Annexure 9: Self-Declaration on BIDDER's Registration with the Competent Authority
- Annexure 10: Declaration of Total Responsibility by the BIDDER
- Annexure 11: Format of Bid-Specific Manufacturer's Authorisation Form (MAF)
- Annexure 12: Past Experience Format
- Annexure 13: Financial Capacity
- Annexure 14: Self-Declaration on Non-Bankruptcy and Non-Insolvency of BIDDER / OEM
- Annexure 15: Undertaking Regarding Subletting and Sub-Contracting
- Annexure 16: Bill of Quantities (BOQ) / Price Schedule

### O3 (no heading styles; read from the numbering)

- 1. Bid data sheet
- 2. Background and scope of work
- 3. Schedule A: bill of quantities
  - Schedule B: quantity and locations
- 4. Eligibility criteria
  - 4.1 Bidder
  - 4.2 OEM
- 5. Evaluation
- 6. Technical specifications (five items and one software block)
- 7. Delivery, installation and acceptance
- 8. Payment terms
- 9. Warranty and support
- 10. Additional terms and conditions
- Annexure 1: Technical compliance sheet
- Annexure 2: Manufacturer authorisation form
- Annexure 3: Declarations by the bidder
- Annexure 4: Price schedule

### O4

- 1. Data Sheet
- 2. Acronyms
- 3. Background
  - 3.1 [name]
  - 3.2 [name]
  - 3.3 Objectives
- 4. Scope of Work
  - 4.1 Supply of Main items
  - 4.2 Pre-configuration and Branding
  - 4.3 IMEI Master List and Warranty Registration
  - 4.4 Mobile Device Management (MDM)
  - 4.5 Support at Distribution and Orientation
  - 4.6 Items not in the Scope of the Supplier
- 5. Roles and Responsibilities
- 6. Warranty, Warranty Access and Service Support
  - 6.1 Comprehensive Warranty
  - 6.2 How a [name] Gets Warranty Service
  - 6.3 Service Centre Network and District Collection Points
  - 6.4 Helpdesk and Escalation
  - 6.5 Repair, Replacement and Standby Pool
  - 6.6 Cases not Covered by Warranty
  - 6.7 Support for Warranty Claims and Reporting
- 7. Project Timelines and Delivery Plan
  - 7.1 Assumptions
  - 7.2 Delivery Schedule
  - 7.3 Delivery Plan
  - 7.4 Delivery at the District
- 8. Sample Approval, Packing and Inspection
  - 8.1 Sample Approval
  - 8.2 Packing
  - 8.3 Pre-Dispatch Inspection (PDI)
  - 8.4 Rejection Criteria at PDI
  - 8.5 Post-Delivery Inspection at the District
- 9. Instructions to Bidders
  - 9.1 General
  - 9.2 Bidding Process
  - 9.3 Pre-Bid Queries and Corrigendum
  - 9.4 Earnest Money Deposit
  - 9.5 Documents to be Uploaded
  - 9.6 Language, Validity and Costs
  - 9.7 Code of Integrity
- 10. Evaluation and Qualification Criteria
  - 10.1 Qualification Criteria for the Bidder
  - 10.2 Qualification Criteria for the OEM of the Smart Phone
  - 10.3 Additional Conditions
  - 10.4 MSEs and Startups
  - 10.5 Bidders from Countries Sharing a Land Border with India
  - 10.6 Make in India
  - 10.7 Financial Evaluation
  - 10.8 Award of Contract
- 11. Service Levels and Liquidated Damages
- 12. Payment Terms
- 13. Schedule A: Technical Specifications
  - 13.1 Main item
  - 13.2 Mobile Device Management (MDM)
- 14. Contract Terms
  - 14.1 Performance Bank Guarantee
  - 14.2 Variation in Quantity
  - 14.3 Warranty Obligations
  - 14.4 Data Protection and Confidentiality
  - 14.5 Insurance
  - 14.6 Fraud and Corrupt Practices
  - 14.7 Conflict of Interest
  - 14.8 Force Majeure
  - 14.9 Extension of Time
  - 14.10 Termination
  - 14.11 Settlement of Disputes and Arbitration
  - 14.12 Applicable Law and Other Conditions
  - 14.13 Exit Management
  - 14.14 Definitions
- 15. Annexures
  - Annexures: covering letter; eligibility checklist; technical compliance sheet; manufacturer authorisation; no blacklisting; land border; local content; PBG format; price schedule; OEM undertaking; pre-dispatch inspection checklist; receipt inspection checklist; asset register; quantities by location; job sheet
