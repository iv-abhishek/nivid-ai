# What Nivid AI reuses

Nivid AI is built on two existing Kennisor projects. Reuse first. Rebuild only where the spec needs something different, such as offline Windows packaging.

## From Sandarbh (`~/Downloads/projectai/shasanadesh`)

| Component | Where | Nivid AI use |
|---|---|---|
| Core-rules catalogue, 95 documents (GFR 2017 to 31.01.2026, DFPR 2024, four procurement manuals, GeM GTC 4.0 v1.26, all Make in India revisions and ministry notifications, MSE, UP GeM GOs, CVC). Superseded editions are marked. | `datasets/core-rules/catalogue.json`, `datasets/core-rules/incoming/` | Q&A knowledge base and the reference-comment sources |
| Page-bounded corpus, hybrid retrieval, Qwen3-Embedding-0.6B, fine-tuned reranker | `docs/ARCHITECTURE.md`, `docs/RAG_SERVICE.md`, `models/sandarbh-reranker-v1` | Retrieval engine, shipped offline |
| Citation contract `[S1 p.9]` and answer safety gate (citation and numeric validation, one repair pass) | `docs/RAG_SERVICE.md` | Every answer and every reference comment |
| Procurement design: authority order (replaced by the levels in `docs/SPEC.md`), applicability (UP vs central), facts-table approach, procurement guide, Make in India check | `docs/PROCUREMENT.md`, `docs/KNOWLEDGE_SOURCES.md` | Route decision, formula engine, comment citations |
| Playbooks: bid security/EMD, bidder turnover, bidder experience, performance security, payment terms, limited tender, single tender, startup/MSE relaxations, GeM procurement | `datasets/playbooks/` | Seed rules for the formula engine and rule checker |
| Official terms glossary | `datasets/glossary/official-terms.json` | Interface translation glossary |
| Eval sets (procurement 50, RAG 300) | `eval/` | Part of Nivid AI's golden tests |
| B2 archive of original PDFs with checksums | `docs/ARCHITECTURE.md` (Capture) | Source of Nivid AI's offline document pack |

## From GeM Intelligence (`~/Downloads/projects/gem-intelligence`)

| Component | Where | Nivid AI use |
|---|---|---|
| Bid corpus: about 21,000 bids and 16,000 documents at the October 2026 move (about 25,000 bids now), originals in B2 | Postgres `gem-postgres` (Docker, port 5433), B2 | Training corpus, category master, data-driven defaults |
| Source taxonomy per bid (bid PDF, Buyer ATC file or text, buyer PDFs, XLS/CSV/BoQ, corrigenda) | `docs/GEM_DOCUMENT_SOURCE_TAXONOMY.md` | Corpus inventory and parsing |
| ATC source model (FILE / TEXT / MIXED, retrieval status, "linked, not retrieved") | `docs/ATC_SOURCE_MODEL.md` | List of ATC files still to download |
| Procurement taxonomy, section-learning examples, extracted requirements with evidence | `src/db/schema/procurementTaxonomy.ts`, `gemSectionLearningExample.ts`, `procurementRequirement.ts` | Clause tagging and fine-tuning data |
| GeM categories, departments, organisations | `src/db/schema/category.ts`, `gemDepartment.ts`, `gemOrganisation.ts` | Category master |
| Document resolver plan and resolver case store | `docs/GEM_DOCUMENT_RESOLVER_AND_ML_PLAN.md` | Pattern for human-verified training examples |

GeM has answered automated requests with a browser check since 30 November 2026 (GeM Intelligence ADR-052). Nivid AI follows the same rule: no bypass.
