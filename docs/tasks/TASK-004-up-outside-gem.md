# TASK-004: UP purchases outside GeM (Phase 1)

**Status:** draft for the owner's review. Nothing is built yet. It was cut down on 23 December 2026, after the owner decided that the UP Procurement Manual (Goods) 2016 is obsolete.

**Already done in TASK-003:** the manual's EMD, PBG, payment and RA points are loaded as suggestions. They never warn or block.

**Goal:** add the points below for UP purchases outside GeM. The 2020 policy only suggests; the 2024 GeM order is binding.

**Not in this task:** services, consultancy and works; clause wording; liquidated damages; new calculations from the 2016 manual.

## Points to add

The owner decided on 23 December 2026 to treat the 2020 policy as advisory. Its rows are level 5: they suggest, and never warn or block. The 2024 GeM order is a state order, level 4.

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

1. Add the three 2020 policy points as advisory rows. Show one suggestion, not two, where the 2016 manual already says the same about EMD.
2. Add the 2024 order's rule as a binding row, with a check that buying outside GeM has a recorded approval. If none is recorded, it warns.
3. Report, then stop for review.

## Tests

- A small enterprise point from the 2020 policy shows as a suggestion, never a warning, and never blocks the publish copy.
- It does not show for central buyers or on GeM.
- The EMD exemption shows once, not twice.
- UP buyer, outside GeM, no approval recorded: warning. Approval recorded: no warning.
- Central buyer outside GeM: this UP rule does not apply.

## Decisions for the owner

1. **Approve this task?** Approving it accepts the points below.
2. **"Agrim dhan"** in the 2020 policy is read as EMD.
3. **Status of the 2020 policy.** Nothing found says it was withdrawn, so its rows are marked in force but advisory. Its label will not say "obsolete".

Not needed to start: whether another UP order adopts GFR outside GeM. Until one is named, GFR only suggests there, and the engine has no binding EMD or PBG rule for these purchases.
