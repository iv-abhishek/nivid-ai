# Intake, type and route, 23 December 2026 (TASK-006)

From a few plain answers, the engine now suggests the procurement type, shows the purchase routes with reasons, and lists the documents needed. It advises only: the user can pick any route, and the engine says if the rules are against it. All 233 tests pass on the Mac, and clippy is clean. CI runs the same checks on Windows, Mac and Linux; check it on the pull request before merging.

## What was done

- **Questions:** in `data/intake.json`. A question is asked only while its answer is needed, so a small purchase sees fewer.
- **Routes:** direct purchase, L1, Push Button Procurement and bid on GeM; no quotation, purchase committee, limited and advertised tender outside it; single source if only one make will do.
- **Limits:** 19 new rows in `data/terms.json`, ROUTE-02 to ROUTE-19 and RA-06. None is verified, so no para or page is shown to users.
- **Must the buyer use GeM?** Yes for UP, from its order of 26.11.2024. Yes for central buyers bound by GFR, for what is available on GeM. For any other buyer the engine says it is not known.
- **UP local bodies** are now treated like the other UP bodies. The source is recorded as your decision of 23.12.2026, not as the order's own text.
- **Tier T0** follows from the route, not from a yes/no field.
- **Command:** `nivid-engine intake <file>`, with `--profile <file>` and `--json`.

## How it behaves

| Buyer and need | Suggested |
| --- | --- |
| Goods of Rs. 2 lakh, on GeM | L1 purchase, with a bid as the more competitive option |
| The same, but only one make will do | A bid. L1 needs at least three makes under GFR |
| Goods of Rs. 2 lakh, not on GeM, central department | Purchase committee |
| The same, any UP buyer | A custom or BoQ bid on GeM. Routes outside GeM are exceptions that need approval |
| Services or consultancy, not on GeM | "Advisory - no specific rule" |

## Checks

- A separate agent compared every row with its source. No limit, para, page or date was wrong. Three wordings were corrected. The page for Push Button Procurement in the task draft was wrong (49) and is now 52.
- An independent review ran 5,376 combinations without a crash or a forbidden suggestion. It found a false and a missed splitting warning, guidance worded as a ban, a silent assumption that the buyer is a department, and that a misspelt limit was ignored. All are fixed, with tests.
- It also planted 21 mistakes, and the tests missed 10. Tests were added, and all 10 are now caught.
- `compute`, `terms` and `profile check` gave the same results as before in 11,520 comparisons made before the fixes, except where intended: UP local bodies, and UP bids on GeM dated 26.11.2024 to 10.03.2025, which now get the first version of the RA rule (RA-06).

## Changed older tests

Four tests in `profile.rs` said that UP's order does not cover local bodies. Your decision changed that. One in `terms.rs` expected every GTC row to start on the date of version 1.29; Push Button Procurement starts on the date of the order it names.

## Open points

- **ROUTE-19** (custom or BoQ bid) comes from para 13 of UP's order. It was not in the agreed list. It is what puts GeM first for an item that is not listed there.
- **L1 comparison:** UP's order allows three sellers or manufacturers. GTC 1.29 para 4(viii) asks for three different makes, and the GTC ranks higher. There is no GTC row for this yet.
- **One make on GeM:** GTC 1.29 para 4(ix) asks for bidding above Rs. 50,000. There is no row for this yet either.
- **Bodies not bound by GFR**, such as a central society: the GeM limits show as suggestions, because they come from GFR rows. GTC 1.29 para 4 repeats those limits, so GTC rows would make them binding on GeM.
- **No rows yet** for services and consultancy outside GeM (GFR Rules 183 to 206), software outside GeM, rate contracts and EoI.
- **Higher limits for scientific bodies** in GFR are left out, and the rows say so.
- **RA-02:** the order of 11.03.2025 gives no start date of its own. Its date of issue is used.

## Owner decisions

1. May the next rule task add GTC 1.29 para 4 as rows: the GeM limits, three makes for L1, and buying one make? Recommended: okay.
2. Keep ROUTE-19? Recommended: okay.
3. Fill in [docs/verify/TASK-006.md](../verify/TASK-006.md).
