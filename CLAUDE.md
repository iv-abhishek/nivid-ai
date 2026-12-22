# Nivid AI — rules for coding agents

Read `docs/SPEC.md` and `docs/REUSE.md` before every task. The spec wins over anything else.

## Product rules (never break)

1. **Advise, never decide.** The tool never changes a department's text on its own. Suggestions are Word comments the user can keep or delete.
2. **English-only documents.** No document-language setting exists. Non-English text in a bid document is flagged and blocks the publish copy. The interface is multilingual.
3. **Verified clauses only.** Rule text and citations come from the clause library and the Sandarbh knowledge base, with document, para or page, and version date. The model never writes a citation. If no rule applies, the comment says "Advisory – no specific rule".
4. **Confidential by default.** Projects, drafts and budgets never leave the machine. Internet only through the gateway, with cleaned generic queries, logged.
5. **Clean publish copy.** No comments, no personal or machine metadata.
6. **Budget-sized documents.** Tiers T0–T5 plus detail modules (see spec).
7. **Buyer side only.**
8. **No hard-coded thresholds.** Limits, percentages and ratios live in dated rule and formula tables.

## How we work

- One module per task. Write code and tests. Stop for the owner's review before moving on.
- Golden tests check behaviour and rules, not past figures typed by hand. Never add bid-specific values to code or data; anything that varies by project is an input.
- Obsolete or guidance documents are advisory only. They may suggest, never warn or block, and a binding rule always wins.
- Rule precedence: law, then GeM terms (ATC over STC over GTC, except items GeM protects), then GFR and central orders, then central manuals, then state rules, then advisory. For state buyers, the state's in-force rules rank after GeM, and GFR is guidance unless the state adopted it. A lower level may tighten, never loosen or contradict.
- Clause library entries are proposed by agents and verified by the owner. Never mark a clause verified yourself.
- Never copy secret values (B2 keys, API keys) into this repo, logs or messages. Read them from the environment only.
- Do not download from GeM through anything that defeats its browser check. Direct links that open normally may be fetched slowly; anything blocked is left for manual download.
- Training data from cloud model outputs: check the provider's terms first. Prefer open models whose licences allow it.
- Windows is the target. Every build must be tested on Windows.
- Plain, short sentences in all user-facing text. Use "Rs." not the rupee symbol in documents.

## Stack (Release 1)

Tauri 2 (Rust core) · React + TypeScript · SQLite (encrypted) · Word output in the Rust engine · llama.cpp for local models · Sandarbh retrieval components (Qwen3-Embedding-0.6B, sandarbh-reranker-v1) · own gateway in front of OpenRouter.
