# Seat of arbitration and courts, 30 December 2026 (TASK-L1, part 2)

Outside GeM, Nivid now fills in the city for the seat of arbitration and for the courts. It follows from the office that issues the bid. On GeM, the courts are at the buyer's main place of business, as GeM's terms say.

## For the owner to decide

1. **A State or central office is also asked for the city of its head office.** Without it, Nivid cannot know whether the office is in the capital. Some State offices are not. Recommended: okay.
2. **LEG-15 (seat and courts in different cities) is medium, not high.** No text was found that forbids two cities. Its source, para 9.9.10(2) of the Goods Manual, names the place of the seat but does not say that the courts must be there. The row is still marked as binding, because the manual is. Recommended: okay as medium, and a lawyer names a judgment before you verify it.
3. **The central manual puts the seat where the contract is issued.** Your usual city is the same in most cases, but not in all. Recommended: keep your order. The comment on two cities names the place of issue in its safer wording.
4. **Please look over the list of capitals** in [the verification sheet](../verify/TASK-L1.md), with the new rows LEG-15 and LEG-18. The capitals are general knowledge, not taken from a source.

## Which city

| Office that issues the bid | City | Asked for |
| --- | --- | --- |
| District | The district headquarters | Its town |
| State, with its head office in the capital | The capital | State and city of the head office |
| Central, with its head office in New Delhi | New Delhi | City of the head office |
| State or central, based elsewhere | The city of the head office, **to be confirmed** | The same |
| Any buyer on GeM | The main place of business | That place |

- **The same city goes into both clauses.** Without arbitration, only the courts are filled in.
- **The department can enter another city** for the seat or the courts. If the two then differ, a legal comment says so.
- **Nothing is guessed.** If an answer is missing, both clauses show a mark and the open question is listed.
- **These answers can stand in the department profile** (`issuing_level`, `state`, `district`, `head_office_city`, `principal_place`), so they are given once. If a project is about another office, its own answers are used, and a note says so.
- **On GeM, a department that writes its own clause on disputes** gets its main place as the seat, to be confirmed.

## New legal comments

| Id | Point | Severity | Source |
| --- | --- | --- | --- |
| LEG-15 | The seat and the courts are in different cities | medium | Goods Manual 2024, para 9.9.10(2) |
| LEG-18 | On GeM, the document names other courts than those at the main place of business | medium | GTC 1.29, para 16(c) |

The comments need a sentence on the seat of arbitration, or words such as "have jurisdiction" near the courts. So a court case or a delivery to a court raises nothing. If a text names several cities, one that matches is enough. Cities are compared by name. "Delhi" and "New Delhi" are one city, and so are "Allahabad" and "Prayagraj".

## What changes for existing projects

- **Outside GeM, the main place of business no longer gives the courts.** Such a project now asks for the level of the office.
- **A usual answer on the courts in a profile counts on both routes.** On GeM it is the main place of business. Outside GeM it gives the courts, and a note asks to confirm it if it differs from the usual city.
- **`save-answers` refuses** to save the courts of a bid outside GeM, unless they are at the main place of business. Otherwise a later bid on GeM would name the wrong place.

## Your decisions on part 1 (30.12.2026)

All okay: LEG-03 stays advisory, LEG-16 stays high, and the lawyer is asked for judgments for LEG-04, 05 and 10. No row is marked as verified by this. Still open: who the lawyer is, and the judgment 2024 INSC 857 for LEG-01.

## Changes to `data/`

- `legal_defaults.json`: new. The order of cities, the capitals and the questions.
- `legal_risks.json`: LEG-15 and LEG-18, and the way to compare cities.
- `templates/slots.json`: the seat is no longer a plain question.

## Checks

- **Tests:** all pass on this Mac (785 passed, 0 failed), with tests 17 to 24 of the task. Clippy is clean. Windows and Linux are checked on the pull request.
- **Source:** the para and page of the Goods Manual were read again in the original. LEG-18 was compared only with our own row on the GTC, because the PDF is not held here.
- **Trial run:** the 12 reference RFPs and 6 drafts get no comment from the two new rows. One of the RFPs names a seat and courts, both in the same city.
- **Two independent reviews.** The first found 4 points to fix, the second 3 more, and both had smaller ones. All were fixed, except the limits below. The fixes after the second review were checked by tests only.
- **35 new sentences** were tried after the last change to the patterns. All 13 conflicts were found, and 2 of 22 harmless ones raised a comment. Those two were then fixed.

## Known limits

- **In the Word file, a city that is only a suggestion has no comment yet.** The note "Confirm it" shows in the program's messages and the list of notes. The app should show it beside the text.
- The check finds a city only if it starts with a capital letter and stands in a usual sentence. Unusual words can still be taken for a city.
- A place is not compared with a list of towns, so a spelling mistake is not noticed.
- "Kanpur" and "Kanpur Dehat" are taken as one city.
