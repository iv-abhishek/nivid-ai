# TASK-001 — Corpus inventory (Phase 0)

**Goal:** know exactly what training and reference material Nivid AI has before anything is built.

**Run on:** the owner's Mac, with GeM Intelligence's database running (`gem-postgres`, port 5433) and B2 credentials taken from the environment. Never print or copy key values.

## Steps

1. **Read first:** `CLAUDE.md`, `docs/SPEC.md` (sections "Training corpus from GeM Intelligence" and "Procurement Q&A assistant") and `docs/REUSE.md`.
2. **GeM bid inventory**, read-only queries on the GeM Intelligence database:
   - total bids; bids by year and month
   - bids by GeM category (top 100) and by procurement type (goods / services / mixed, if known)
   - bids by estimated value slab, using Nivid AI tiers: T1 up to Rs. 1 Cr, T2 Rs. 1–3 Cr, T3 Rs. 3–5 Cr, T4 Rs. 5–10 Cr, T5 above Rs. 10 Cr, plus value unknown
   - Buyer ATC outcome per bid: FILE / TEXT / MIXED / none / REVIEW
   - ATC files: retrieved, linked but not retrieved, failed
   - other buyer documents by type (PDF, XLS/XLSX, CSV, BoQ), retrieved vs not
3. **Download test (no bulk download yet):** for 20 "linked, not retrieved" ATC links, try a single normal request each, 5 seconds apart. Record: opened directly / browser check / error. Stop at the first browser check and report.
4. **Sandarbh knowledge base check:** list the catalogue entries tagged procurement (GFR, DFPR, manuals, GeM GTC, MII, MSE, CVC, UP GeM GOs) with their version date and status (current / superseded). Flag anything older than its latest official amendment.
5. **Write the report** to `docs/reports/corpus-inventory-YYYY-MM-DD.md`: tables only, plus a short list of gaps. Examples of gaps: categories with too few bids, value slabs with too few bids, missing ATCs.

## Done when

- The report exists, with every number taken from a query (show the query under each table).
- No data was written to the GeM Intelligence database or to B2.
- The owner has reviewed the report and chosen the first 10 GeM categories for the category master and the clause-library starter set (TASK-002).
