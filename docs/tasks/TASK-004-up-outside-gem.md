# TASK-004: UP purchases outside GeM (Phase 1)

**Status:** draft for the owner's review. Nothing is built yet. It was cut down on 23 December 2026, after the owner decided that the UP Procurement Manual (Goods) 2016 is obsolete.

**Already done in TASK-003:** the manual's EMD, PBG, payment and RA points are loaded as suggestions. They never warn or block.

**Goal:** add the UP orders that are still in force for purchases outside GeM, if the owner confirms them.

**Not in this task:** services, consultancy and works; clause wording; liquidated damages; new calculations from the 2016 manual.

## Orders to confirm

Page means the PDF page. All rows start as **not verified**.

| Point | What it says | Source |
|---|---|---|
| Buying outside GeM | Only when unavoidable, after consulting the MSME department or GeM, with approval at the proper level | UP GeM order 57/18-2-2024-97(L.U.)/2016, 26 November 2024, para 13, p. 5. The Hindi text was badly extracted |
| Micro and small enterprises: deposit | Exempt from paying "agrim dhan"; tender papers are free | [UP Micro and Small Enterprises Purchase Policy 2020](https://msme.up.gov.in/doc/Policies/PurchasePolicy2020.pdf), order 7/2020/151/18-2-2020-63(LU)/2012, 19 March 2020, para 4.2, p. 3 |
| Micro and small enterprises: price matching | If quoted within 15% of L1, they may match L1 and supply up to 25% of the tender value | Same policy, para 4.1.1, p. 3 |
| Micro and small enterprises: yearly target | At least 25% of a department's yearly purchase | Same policy, para 2.1, p. 1 |

## Not loaded, and why

- **Startup scheme 2026.** [News reports](https://startupfeed.in/up-startup-procurement-scheme-rs-50-lakh-orders/) say the UP cabinet approved direct purchase from registered startups up to Rs. 50 lakh on 9 October 2026. No government order was found.
- **The UP order of 31 May 2021** on relief for small enterprises and startups. It is written around GeM.
- **Services outside GeM.** A web search found no UP manual for services. That does not prove there is none.

## Steps

Tests come first in each step. Commit and push after each.

1. Add the rows the owner confirms, with their strength.
2. Add a check that buying outside GeM has a recorded approval.
3. Report, then stop for review.

## Decisions for the owner

1. **Is the 2020 policy still in force, and is it binding?** It refers to the 2016 manual for rate contracts, but it is a separate order.
2. **Does "agrim dhan" there mean EMD?** Suggested: yes.
3. **Which document governs UP purchases outside GeM now?** With the manual obsolete, the engine has no binding EMD or PBG rule for them. GFR shows as a suggestion, because the UP order that adopts it covers GeM purchases only.
