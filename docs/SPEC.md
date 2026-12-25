# Nivid AI – Release 1 Product Spec (RFP Preparation)

Dec 22, 2026 · @Abhishek

## Purpose, users and problem

Release 1 is an offline Windows tool that lets any department official, with basic English, prepare a correct, budget-sized procurement document set without an expert and without sending a confidential draft to a cloud AI.

**Problem.** District and department officials often lack procurement knowledge. They cannot write a concept note, a proposal or an RFP, and they do not know the right route for small purchases. Expert help is costly, and public AI tools put unpublished bid data on outside servers.

**Users.**

- Primary: district and department officials with basic English and no procurement training.
- Secondary: procurement cells, nodal agencies and consultants who prepare many bids.
- Reviewers: tender committee members who need to see the basis of each clause.

**Outcome.** The official answers plain questions; the tool picks the route, prepares the documents in order, explains every important clause in a comment, and produces a clean publish copy for GeM. The department makes every final decision.

## Release scope

Release 1 covers everything up to the bid being published; everything after publication is Release 2.

| Stage | Release 1 (pre-publication) | Release 2 (post-publication) |
| --- | --- | --- |
| Need and route | Plain-language questions, procurement type, GeM category, route decision | — |
| Approval documents | Concept note, proposal or approval note for sanction | — |
| Bid content | BoQ, BoM, specifications, PQ/TQ criteria, scope, payment terms, SLAs | — |
| Bid documents | RFP, short bid document, RFQ, EoI, rate contract, by budget tier | — |
| Review | Reference comments, rule checker, summary sheet, publish copy | — |
| After publication | — | Pre-bid query replies, corrigendum, extensions, MoMs |
| Evaluation | — | Bid opening, OCR, PQ/TQ sheets, clarifications, committee web pages |
| Award | — | Financial opening, RA record, LoA, LoI, contract, agreement |

Release 2 needs the Tier 2 Evaluation Workstation; Release 1 runs on the Tier 1 RFP Machine.

## Product rules

These rules are fixed; agents must not build anything that breaks them.

1. **Advise, never decide.** The tool prepares and explains. It never fixes or changes a department’s text on its own; suggestions come as Word comments the user can accept or delete.
2. **English-only documents.** Bid documents are always in English, to keep competition open across states. There is no document-language setting. Non-English text in a clause is flagged and blocks the publish copy.
3. **Multilingual interface.** Menus, questions, help and in-app explanations can be in any of the 22 scheduled languages.
4. **Verified clauses only.** GFR, GeM GTC, MII, MSE and DoE clauses come word for word from the curated clause library, each with source and date. The model never writes a rule citation; if none applies, the comment says “Advisory – no specific rule”.
5. **Confidential by default.** Projects, drafts and budgets never leave the machine. Internet is used only through the controlled gateway, with cleaned generic queries and a visible log.
6. **Clean publish copy.** The publish copy carries no comments and no personal or machine metadata.
7. **Budget-sized documents.** Document length follows the budget and complexity tier; a small purchase never gets a full RFP.
8. **Buyer side only.** All documents are produced in the department’s name. The product is not used for bidder work.

## User journey

An official goes from “I need to buy something” to a GeM-ready bid in nine steps, each saved in one project record.

1. **Set up once.** Department profile: name, logo, header and footer, watermark, officers, signature blocks, RFP title format.
2. **Describe the need.** Plain questions in the interface language: what, how many, approximate budget, one-time or repeated, sanctioned or not.
3. **Pick type and category.** The tool suggests the procurement type and GeM category; the user confirms.
4. **Get the route.** The tool decides and explains the route (direct purchase, L1, bid, bid with RA, rate contract, EoI, outside GeM) and lists the documents needed, in order.
5. **Concept note and proposal.** Drafted from the answers, for sanction.
6. **BoQ and specifications.** Items from the spec library, refreshed through the gateway; single-OEM and discontinued items flagged.
7. **Criteria and clauses.** The formula engine fills PQ, EMD, PBG and payment terms; clauses are pre-ticked by type and can be dragged in or out.
8. **Generate.** The combined Word file, sized to the budget tier, with reference comments.
9. **Review and publish.** Rule-checker comments and summary sheet; then the file copy is kept and the clean publish copy is made for GeM.

## Procurement types, GeM categories and document tiers

The procurement type is chosen first and decides the clause set, evaluation method and PQ formulas.

| Type | Examples | Typical method | Type-specific clauses |
| --- | --- | --- | --- |
| Goods – hardware and equipment | Desktops, IFPs, CCTV, furniture, vehicles | L1, RA | Warranty, BIS/standards, MII class, OEM criteria, MAF |
| Turnkey / system integration | ICT labs, smart classes, ICCC | L1 after technical evaluation | SLAs, O&M, manpower, recurring cost, milestones |
| Software, licences, cloud | LMS, DMS, VC software, SaaS | L1 or QCBS | IP, source escrow, data localisation, MeitY cloud, licence tenure |
| Facility management and manpower | Housekeeping, security, data entry | L1 on service charge | Minimum wages, EPF/ESIC, labour laws, penalty matrix |
| Other services | Vehicle hiring, catering, printing | L1 | Service levels, unit rates |
| Consultancy / PMU | DPR, PMU, inspection | QCBS / LCS | Key personnel, technical scoring |
| Rate contract / empanelment / EoI | Supply of consumables, vendor panels | Two-cover, rate-based | Validity, call-off orders, multiple vendors |

**GeM categories.** GeM lists over 10,660 product and 350 service categories (PIB, August 2026). The category master holds, per category: name and code, product or service, specification parameters, standards, category ATC notes and procurement type. It is built in stages: the categories the first departments buy, then categories parsed from published bid PDFs, with a person confirming anything new on the GeM portal. GeM offers no open API.

**Document tiers.** Budget sets the baseline length in six slabs; the cut-offs are editable rules. Page counts are indicative for a plain supply bid. They cover the body with its schedules; the bidder forms are counted apart.

| Tier | Budget | Baseline output |
| --- | --- | --- |
| T0 | Direct or L1 purchase (within GFR limits) | One-page requirement note, specification, GeM ATC |
| T1 | Up to Rs. 1 Cr | Short bid document, about 3–6 pages |
| T2 | Rs. 1–3 Cr | Compact bid document, about 6–10 pages |
| T3 | Rs. 3–5 Cr | Compact RFP, about 8–15 pages |
| T4 | Rs. 5–10 Cr | Standard RFP, about 10–20 pages |
| T5 | Above Rs. 10 Cr | Full RFP with all annexures |

**Detail modules, independent of budget.** Some projects are detailed but small in value, so detail is chosen separately from the tier. The user ticks what the project needs, and only those sections are added, at the depth the tier allows:

- Installation and commissioning, site survey
- O&M or AMC, with SLAs and penalties
- Manpower deployment
- Software, licences, LMS/content, cloud hosting
- Multi-location delivery (district or school lists)
- Training
- Warranty beyond the standard period, service centres
- Recurring cost and payment schedule

**User choice by menus.** Every condition, ATC clause and option comes from menus built on the clause library and rule table. The tool pre-selects what fits the type, tier and modules; the user can add, remove or pick alternatives, and every choice is explained in a reference comment.

## Core modules and data model

Release 1 has eight modules; all but the AI layer work without a model.

| Module | What it does | Needs AI |
| --- | --- | --- |
| Department profile | Name, logo, header/footer, watermark, officers, signature blocks | No |
| Guided intake | Plain questions → type, category, route, document list | Light (understanding free text) |
| Clause library | Verified clauses with source, date, version, type and category tags | No |
| Template engine | Assembles the documents per tier with numbering, cross-references and annexures | No |
| BoQ and spec builder | Items, quantities, specs from the spec library and category master | Light (spec refresh) |
| Formula engine | PQ, EMD, PBG, payment and RA values from budget and quantity | No |
| Rule checker and comments | Fixed checks, reference comments, summary sheet, publish copy | No |
| AI layer | Concept notes, proposals, scope text, plain-language explanations | Yes |

**Data model (main entities).**

- **Department**: profile, officers, logo, document defaults, PQ ratio settings.
- **Project**: department, title, procurement type, categories, budget, quantity, tier, route, status.
- **Item**: project, category, specification values, quantity, unit, estimated rate.
- **Clause**: text, source document, para or rule number, source date, version, types, categories, mandatory or optional.
- **Rule**: check id, condition, severity, message, reference clause, effective date.
- **Formula**: name, expression (for example bidder turnover = 50% of bid value), limits that trigger a warning.
- **Template**: document type, tier, section order, clause slots.
- **Comment record**: project, anchor, type (reference, decision, warning), kept or deleted — the feedback signal for improving checks and the model.

## Formula engine and rule checker

Every threshold is calculated from the budget and quantity using editable department ratios, and every result is checked against fixed rules.

**Default ratios (editable per department).** Taken from the December 2026 Madhyamik ICT and Smart Class bids.

| Criterion | Default formula |
| --- | --- |
| Bidder average annual turnover | 50% of bid value |
| Bidder experience – quantity | 1 / 2 / 3 work orders of 80% / 50% / 40% of bid quantity, or cumulative 80% |
| Bidder experience – value | 1 / 2 / 3 work orders of 80% / 50% / 40% of bid value, or cumulative 80% |
| OEM average annual turnover | 2× or 4× bid value (department’s choice, with a recorded reason) |
| OEM supply experience | Cumulative 80% of bid quantity, last 5 years |
| EMD, PBG, payment, RA | From the rule table, as selected by the department |

**Rule checks (first set).**

- Turnover above a set multiple of bid value → warning.
- Cumulative and work-order figures that do not agree → warning.
- “and” or “or” between quantity and value tests → decision comment.
- Annexure numbers and clause cross-references that do not exist → warning.
- Leftover working notes (“Should be removed”, “TBD”, brackets) and hanging words after a deletion → warning.
- Clauses from the wrong type (EPF/ESIC in goods, MAF in services) → warning.
- Specs naming a single OEM or a discontinued model → warning.
- MII class allowed and the supporting document named → reference or warning.
- Non-English text in the document → blocks the publish copy. The number or short title of an official order may stay as it is; it only gets an advisory comment.
- EMD, PBG, payment terms and RA rules outside the rule table → warning.

Thresholds, purchase limits and GTC versions are dated data in the rule table, updated by licensed updates, never hard-coded.

**Which rule decides.** Every rule has a level, highest first:

| Level | What it holds |
| --- | --- |
| 0 | Law: Acts and court orders |
| 1 | GeM contract terms, on GeM only: ATC over STC over GTC |
| 2 | GFR 2017 and central policy orders |
| 3 | Central procurement manuals and CVC guidelines |
| 4 | State rules, manuals and orders |
| 5 | Advisory: obsolete or guidance documents |

- Central buyer: levels 0, 1, 2, 3, then 5. State rules are ignored.
- State buyer: levels 0, 1, then that state's own rules (4), then 2 and 3 if the state has adopted them. If not, 2 and 3 only suggest. Then 5.
- A lower level may tighten a higher one, never loosen or contradict it. A rule that does is not applied and is listed as a conflict.
- At one level, the latest rule in force on the bid date wins. If two still conflict, both are shown and the tool does not choose.
- The ATC may not break items GeM protects, such as EMD from exempt sellers or a tender fee. The checker warns if a draft does.
- Every warning or suggestion from these rules shows its level and source.
- The levels, states and documents are data, never named in code.

## Reference comments and output files

Every generated document carries Word comments that explain each important clause; nothing in the department’s text is changed by the tool.

| Comment type | Use | Example |
| --- | --- | --- |
| Reference | Source and basis of a clause | EMD Rs. 64 lakh = 2% of Rs. 32 Cr; GFR 2017 Rule 170; options 2–5% (outside GeM). On GeM: 0.5% to 5% |
| Decision | The department must choose | L1 or QCBS? Allow Class-II MII? |
| Warning | Likely complaint or non-compliance | OEM turnover 4× bid value; single-OEM spec; missing annexure |

**Comment format.** Severity (High, Medium, Advisory, Suggestion) · clause name · observation · reference (from the clause library only, with document and date) · suggestion. The author label is “Nivid – Rule”, “Nivid – Legal”, “Nivid – Suggestion” or “Nivid – Missing”, so that users can filter comments in Word. It is never a person’s name.

**Suggestion** is only for points from obsolete or guidance documents, including rules that are only guidance for this buyer. It carries a label that names the document and says it is not a binding rule. It never warns or blocks the publish copy, and it is hidden where a binding rule disagrees.

**Two modes, same output.**

- Prepare: the tool generates the RFP with reference comments built in.
- Review: an RFP made elsewhere is loaded and comments are added; its text is not changed.

**Output files.**

1. **File copy**: the document with all comments, kept as the record of why each clause was chosen.
2. **Publish copy**: one click removes all comments and personal or machine metadata, ready for GeM.
3. **Summary sheet**: every comment with page number, clause, type, severity and reference, for the tender committee.

## AI layer, internet gateway and confidentiality

The model drafts and explains; templates, the clause library and formulas carry the legal content.

**Models.**

- Tier 1 RFP Machine: a small model, about 4–12B (Gemma 4 12B or a small Qwen), quantised, run with llama.cpp.
- Tier 2 and the department server: Qwen 3.6 35B-A3B (Apache 2.0, 256K context), with Gemma 4 31B tested as the alternative for Hindi explanations.
- Licences: Apache 2.0 or MIT models only, so the product can be sold commercially.
- Fine-tuning: none at first; answers are grounded in the clause library and past bids. After six months of use, a LoRA add-on is trained centrally on rented GPUs and shipped as an encrypted update.

**Controlled internet gateway (OpenRouter).**

- Only cleaned, generic questions leave the machine (for example “current Intel Core i5 generation for desktops”); never the department name, budget, quantity or draft text.
- Only providers that keep no data are allowed.
- Every outgoing query is logged and visible to the admin; internet can be switched off completely.

**Confidentiality.** Projects and clause library are stored encrypted on the machine. No telemetry leaves the machine except licence checks and update downloads.

## Languages

The interface is multilingual; documents are English only, always.

| Part | Language |
| --- | --- |
| Bid documents (RFP, ATC, PQ, BoQ, specifications) | English only; no setting to change it |
| Menus, questions, buttons, help | Any of the 22 scheduled languages, chosen at setup |
| In-app explanations of clauses | The interface language |
| Reference comments in the Word file | English |

- Fixed interface text is translated once and shipped with the software.
- Explanations generated at run time are written in English and shown through an offline Indian translation model (AI4Bharat IndicTrans2).
- A fixed glossary keeps procurement terms (earnest money, bid security, performance guarantee) consistent in every language.
- Every RFP carries a standard clause that the bid document and all submissions shall be in English.

## Hardware tiers and licensing

Release 1 targets the Tier 1 RFP Machine, a Windows 11 Pro desktop of about Rs. 2.5–3 lakh; Tier 2 is specified now for Release 2.

| Item | Tier 1 – RFP Machine (Release 1) | Tier 2 – Evaluation Workstation (Release 2) |
| --- | --- | --- |
| OS | Windows 11 Pro | Windows 11 Pro for Workstations |
| Processor | Recent Core i7 / Ryzen 7 | Core i9 / Ryzen 9 or Threadripper |
| RAM | 32 GB | 128 GB |
| Graphics | NVIDIA, 8 GB (RTX 4060/5060 class) | NVIDIA RTX 5090 32 GB, or RTX PRO 6000 96 GB |
| Storage | 1 TB NVMe | 2 TB NVMe + 4 TB archive |
| Model | 4–12B, quantised | Qwen 3.6 35B-A3B + LoRA, local OCR |
| Indicative hardware cost | Rs. 2.5–3 lakh | Rs. 10–12 lakh |
| Indicative software licence | Rs. 1.5–2.5 lakh a year | Rs. 6–7 lakh a year |

Costs are indicative and must be re-checked before any quote. The tool can generate the GeM specification for its own machine.

**Licensing and copy protection.**

- Licence file signed with Kennisor’s private key and bound to the machine’s hardware ID; checked at start.
- Online activation once, then periodic check-in with an offline grace of about 30 days.
- Clause library, templates and LoRA add-on stored encrypted; unlocked in memory only with a valid licence.
- Core written in compiled Rust.
- Tier 1 licence unlocks preparation only; Tier 2 unlocks evaluation only on hardware that passes a GPU and RAM check.
- The real protection is updates (rule changes, clauses, templates, model) delivered only to licensed machines.

## Technology stack and agentic build workflow

The product is built by coding agents working from this spec, one module at a time, with tests and a human review before each merge.

| Part | Choice |
| --- | --- |
| App shell | Tauri 2: Rust core, web interface, small Windows installer, engine runs in the background |
| Interface | React + TypeScript, multilingual from day one |
| Storage | SQLite, encrypted |
| Word output | In the Rust engine: numbering, header/footer, comments, metadata cleaning, publish copy |
| Local AI | llama.cpp with CUDA on NVIDIA cards |
| Internet | Own small gateway in front of OpenRouter, with the outgoing log |
| Code | Private GitHub repo; automatic Windows builds on every merge |

**Workflow rules.**

1. Spec documents live in the repo (this spec, data model, procurement types, tiers, formulas, comment format, language rule); agents read them before every task.
2. One module per task; the agent writes code and tests; the owner reviews before merge.
3. **Golden tests** check behaviour and rules, not past figures typed by hand: each formula gives ratio x base, rounding follows the formula table, the right tier, clauses and comments are chosen, and rules fire at their limits. Real bids (such as CSAUAT smart class, Madhyamik ICT and Smart Class, Basic Education ICT and Smart Class) are example inputs only; any difference from the figures used in them is reported as a note, not a failure. Bid-specific values never go into code or data; anything that varies by project is an input. Every change must still pass these tests.
4. Agents may extract clauses from past RFPs and suggest tags; the owner verifies each clause and its source before it enters the library.
5. Every Windows build is tested on a real Windows laptop before release.
6. Vibe coding is used only for throwaway interface experiments, never for code that ships.

## Phases, milestones and acceptance tests

Release 1 is built in five phases; the owner starts using it for real bids at the end of Phase 1, and that six months of use feeds the later phases.

| Phase | Output | Exit test |
| --- | --- | --- |
| 0 – Foundation (2–3 weeks) | Repo, spec documents, data model, first 150–200 verified clauses, golden test inputs | Owner signs off the clause set and test inputs |
| 1 – Document engine | Department profile, intake, type and route, templates by tier, Word output with reference comments, publish copy | CSAUAT smart class RFP regenerated from its inputs within its tier’s page range, with correct references |
| 2 – Formula engine and rule checker | PQ/EMD/PBG calculations, review mode on any RFP, summary sheet | Catches every issue found manually in the Madhyamik and Basic Education bids of December 2026 |
| 3 – AI layer and gateway | Local model for concept notes, proposals and explanations; controlled internet for specs | Concept note and proposal accepted by the owner with minor edits; no confidential text in the gateway log |
| 4 – Product hardening | Licensing, installer, update channel, multilingual interface, Tier 1 hardware check | Clean install and licence activation on a fresh Tier 1 Windows machine; copied install refuses to run |

Release 2 (corrigendum, pre-bid replies, evaluation, MoMs, award and contract documents) starts after Phase 4.

## Procurement Q&A assistant

Release 1 includes an offline assistant that answers questions on GeM, GFR and the procurement manuals, quoting the exact rule, clause or para behind every answer.

**Knowledge base (about 15–20 core documents).** Taken from the Sandarbh B2 store and official portals, each kept with its version date:

- General Financial Rules 2017, with amendments
- Ministry of Finance procurement manuals: Goods, Works, Consultancy and Non-consultancy Services
- GeM General Terms and Conditions (GTC), as published on the GeM portal, current version
- GeM business rules, buyer guides and standard ATC guidance
- Public Procurement (Preference to Make in India) Order and related DPIIT/MeitY orders
- Public Procurement Policy for MSEs
- CVC guidelines on procurement
- Relevant DoE office memoranda (bid security, performance security, turnover and experience criteria)
- State procurement rules for the state where the tool is deployed (UP first)

**How it works.**

- Retrieval, not memory: the question is matched to the relevant paras, and the model answers only from them, quoting the document, para and version date.
- If no para covers the question, it says so instead of guessing.
- Fine-tuning teaches procurement language and answer style; the facts always come from the documents, so a rule change needs only a document update.
- Questions can be typed in the interface language; answers quote the English rule text with an explanation in that language.
- The same knowledge base supplies the reference comments in generated documents.

**Reused from Sandarbh (already built).** The assistant is Sandarbh’s procurement layer packaged for offline Windows, not a new build:

| Sandarbh component | Use in the engine |
| --- | --- |
| Core-rules catalogue: 95 documents (GFR 2017 to 31.01.2026, DFPR 2024, the four procurement manuals, GeM GTC 4.0 v1.26, every Make in India revision and ministry notification, MSE, UP GeM GOs, CVC), with superseded editions marked | Knowledge base, as is |
| Page-bounded chunks, hybrid retrieval (lexical + vector), Qwen3-Embedding-0.6B and the fine-tuned sandarbh-reranker-v1 | Retrieval engine; small enough for the Tier 1 machine |
| Citation contract and answer safety gate: draft checked for valid citations and safe numbers before it is shown, one repair pass | Every assistant answer and every reference comment |
| Procurement playbooks (bid security/EMD, bidder turnover, bidder experience, performance security, payment terms, limited and single tender, startup/MSE relaxations, GeM procurement) | Seed for the formula engine, rule checker and comment texts |
| Procurement guide design (value + type + GeM availability + central/UP → mode, approver, securities, MII/MSE) and Make in India check | Guided intake and route decision |
| Applicability (UP vs central). Its authority order is replaced by the levels under “Formula engine and rule checker” | Which rule a comment cites when sources differ |
| Procurement eval set and the 300-question RAG eval | Part of the golden tests |
| Archive of original PDFs in B2 with checksums | Source of the offline document pack shipped with licensed updates |

The engine ships a read-only, encrypted snapshot of this knowledge base; updates come from the Sandarbh archive through licensed updates.

**Limits shown to users.** The assistant explains rules and process; it does not replace the GeM helpdesk for account, portal or payment problems, and it does not give the department’s final decision.

## Training corpus from GeM Intelligence

The GeM Intelligence corpus of published GeM bids, stored in Backblaze B2, is the main training and reference source; GeM-published bids show what departments actually ask for at each budget and category.

**What GeM Intelligence already has (from its project docs).**

- About 21,000 bids and 16,000 documents at the October 2026 database move; the owner estimates about 25,000 bids in B2 now.
- A source taxonomy per bid: GeM metadata, primary bid PDF, Buyer ATC (uploaded file or text clauses), buyer PDFs, XLS/CSV and BoQ, corrigenda, external links.
- An ATC source model that records whether each bid’s ATC is a file, text clauses or both, with retrieval status; files only linked are marked “linked, not retrieved”.
- A procurement taxonomy (qualification, experience, financial capacity, technical requirements), section-learning examples with embeddings, extracted requirements with evidence, GeM categories, departments and organisations.
- Since 30 November 2026, GeM answers automated requests with a browser check. GeM Intelligence detects this and does not bypass it; the engine follows the same rule.

**How the corpus is used.**

| Use | Output | Safeguard |
| --- | --- | --- |
| Category master | Categories, specification parameters and typical items from real bids | Owner confirms new categories |
| Data-driven defaults | Typical turnover, experience, EMD, PBG, delivery and warranty by category and budget slab, replacing hard-coded values | Shown as “common practice” ranges, never as rules |
| Clause candidates | Recurring ATC clauses, grouped and de-duplicated | Owner verifies each clause before it enters the library |
| Retrieval corpus | Similar past bids and clauses shown while drafting, with their bid numbers | Read-only reference; nothing is copied without review |
| Fine-tuning set | Pairs of project inputs → sections and clauses, from good-quality bids | Restrictive or poor clauses filtered out first |
| Rule-checker training | Patterns of restrictive or inconsistent clauses (high turnover multiples, single-OEM specs, mismatched figures) | Labelled examples reviewed by the owner |

**Data pipeline.**

1. Inventory the B2 corpus: bids, ATC outcome (file, text, mixed), retrieval status, category, value.
2. Download ATC and buyer files that are linked but not yet retrieved, through their direct links (most still open directly), at a slow rate. Any link behind a browser check is left for manual download or GeM permission, never bypassed.
3. Extract text (OCR for scans), split into sections and clauses, tag by taxonomy, remove duplicates.
4. Score quality: drop clauses that are restrictive, contradictory or copied from unrelated bids.
5. Build the outputs in the table above; keep bid number and page as provenance for every item.

**Model help in building the data.** Labels and synthetic training pairs are generated with open models whose licences allow training on their outputs (for example DeepSeek V4, MIT). Before using any cloud model’s outputs as training data, check its provider’s terms: some, including Anthropic’s commercial terms, restrict using outputs to train competing models. Cloud models are used freely for design, code and review. Public cloud models cannot be relied on to have memorised GeM ATCs; the value is in the corpus itself.

## Benchmarks and design lessons

No existing tool combines offline use, Indian GeM and GFR rules, budget-sized documents and reference comments; the engine borrows proven patterns from the systems below.

| Benchmark | What it does | Lesson for this engine |
| --- | --- | --- |
| [World Bank Standard Procurement Documents](https://www.worldbank.org/en/programs/project-procurement/framework) | One standard document set per method (Request for Bids, Request for Proposals, EoI), with fixed Instructions to Bidders and a project-specific data sheet | Keep fixed standard sections in the clause library and generate only a project data sheet (budget, dates, quantities, criteria) from the user’s inputs |
| [docassemble](https://docassemble.org/docs) (open source, MIT) | Guided interviews that decide which question to ask next from what is still needed, then fill DOCX templates | Model the intake engine the same way: questions are triggered only by missing information, so a small purchase sees few questions |
| [EU European Single Procurement Document (ESPD)](https://docs.ted.europa.eu/ESPD-EDM/latest) | Buyers state selection criteria and exclusion grounds as structured data with pre-defined codes | Store every PQ and TQ criterion as structured data, not only text, so Release 2 can evaluate bids against it automatically |
| [ProZorro / OpenProcurement](https://openprocurement.io/en/cases/prozorro) (open source, Apache 2.0) | Ukraine’s public e-procurement system, with data structured to the Open Contracting Data Standard | Keep the project record compatible with the Open Contracting Data Standard, for future analytics and exchange |
| AI tender drafting tools in the US and UK (for example [Xyner](https://www.xyner.ai/ai-for-government-rfps/)) | Turn a needs statement into an RFP draft from current templates, clause libraries and prior RFPs, with consistency checks across sections | Confirms the approach: draft from a governed clause library, cite sources, run cross-section consistency checks; the difference here is offline use and Indian rules |

**Quality target.** The engine is judged by golden tests, with real bids as example inputs: correct route, figures that follow the formula and rule tables, correct clauses and references, document length within the tier range, and every issue a senior procurement expert would flag caught as a comment.

## Open decisions

- [ ] Product name.
- [ ] Confirm slab cut-offs T0–T5 and the baseline page range for each.
- [ ] Tier 1 model: Gemma 4 12B or a small Qwen, after a Hindi-explanation test on real notes.
- [ ] Which departments’ categories go into the first category master.
- [ ] Department server option (one strong machine serving districts over the department network) in Release 1 or later.
- [ ] Licensing: own implementation or a service such as Cryptlex or Keygen.
- [ ] Sales route (SI or OEM partner, GeM catalogue listing) after leaving the current advisory role.

Final legal and compliance sign-off on all clause text in the library rests with the owner.
