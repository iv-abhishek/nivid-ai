# TASK-017 — Basic Windows app

**Status: draft with a small trial, 30.12.2026. No screen is built. It waits for the owner's decisions.**

**Goal:** an officer can install Nivid on a Windows computer, answer plain questions, and get a Word file, without typing a command.

**Read first:** `docs/SPEC.md`, "User journey", "Languages" and "Technology stack"; `CLAUDE.md`, all product rules; [TASK-016](TASK-016-encrypted-storage.md), "Known limits".

## Decisions for the owner

1. **What comes first?** Recommended: two parts, one pull request each. Part 1 goes from the first start to a Word draft. Part 2 is for Word files after that: review, final draft, decision summary, public copy and backup.
2. **Which languages?** Recommended: every text of the screens is in one file for each language from the first day, and the first version is in English. Hindi comes next, when the screens no longer change, and the owner checks its words. The questions and messages in the rule tables are in English today and need the same step.
3. **Who can install it?** Recommended: each officer, for the own Windows account, without an administrator. This fits the storage, which also belongs to one account.
4. **Is the installer signed?** Without a paid certificate, Windows shows a warning about an unknown publisher. Recommended: unsigned while only the owner tests it. A certificate is bought before any department gets it. Nothing is bought now.
5. **Real projects?** Recommended: the app shows "Test version. Do not enter real projects." at the top of every page. The line is taken out when the owner has tried the app and the storage on a Windows computer and says so.

## Part 1: from the first start to a Word draft

| Page | What the officer does there |
| --- | --- |
| First start | Reads what Nivid does. Sees the recovery code once, prints it or writes it down, and types a part of it to show that it is kept |
| Projects | Sees all projects, opens one, starts a new one, or deletes one after a second question |
| Department | Fills in name, address, officers, logo and usual answers. Nivid shows what is missing |
| Questions | Answers the questions of the intake, one group at a time. Only questions that are still needed are shown |
| Route | Sees the suggested type, route and documents, each with its reason, and chooses |
| Items and blanks | Picks items and specifications, and fills the blanks that the draft still needs |
| Figures | Sees EMD, PBG, turnover and the other figures, with the source or "Not verified yet" |
| Draft | Reads the points that Nivid found, and saves the Word file where the officer wants |
| About | Version, date of the rules, and the licence texts of others |

## Part 2: after the Word draft

Review of a Word file, final draft, decision summary, public copy, earlier versions of a project, backup, restore, and the recovery code on a new computer.

## How it is built

- **The engine decides, the page only shows.** No rule, limit, figure or document name is in the page. A change in `data/` needs no change in the page.
- The steps that the command line does today around the engine, such as writing a Word file together with its record, move from `engine/src/main.rs` into the library. The app and the command line then use the same code.
- The page can call only the functions that this app names. It has no access to files, programs or the internet. A page from the internet cannot be opened in it.
- Files are chosen in the normal Windows window for opening and saving.
- The storage is in `%LOCALAPPDATA%`, in the officer's private folder.
- Each answer is saved when the officer leaves the field or the page. A closed window loses nothing that was saved.
- Long work runs in the background, and the window stays usable.
- Text can be made larger. Every page works with the keyboard alone, and colour is never the only sign.

## Trial, 30.12.2026

The folder `app/` holds one page. It reads the rules that came with the app, makes an encrypted storage, saves a made-up project and reads it back. On GitHub, a Windows computer makes the installer, installs it, starts the app and reads the answer of the page.

- **On a Mac:** it works in a packaged app of about 19 MB. All 31 rules were read, and the project came back unchanged.
- **On Windows:** the check "App (Windows)" on the pull request shows the result.
- **Found on the way:** the app finds its rules only when it is packaged in the normal way. Every test of the app must therefore use the installed app, not only the program file.

## Steps

1. The trial above, and the owner's decisions.
2. Failing tests for the table below.
3. The shared steps move into the library. All earlier tests still pass.
4. The functions that the page can call, then the pages.
5. Pictures of every page for the owner. Security review, independent review, report and pull request. Stop.

## Tests that must pass for part 1

| # | Case | Expected |
| --- | --- | --- |
| 1 | Install and start on a clean Windows computer without internet | The first page opens |
| 2 | First start | The recovery code is shown once, and is in no log and no file |
| 3 | Close the window before the code is confirmed | At the next start Nivid says so, and the officer can start again. No project can exist yet |
| 4 | The same project through the app and through the command line | The same questions, figures, findings and Word text |
| 5 | Close the window in the middle of the questions | Every saved answer is there again |
| 6 | An answer that is not allowed, such as a wrong date | A plain message at the field. The rest is kept |
| 7 | A rule that the owner has not verified | "Not verified yet" is shown, never a citation |
| 8 | The Word file is open in Word, or the folder is read-only | A clear message. Nothing is lost |
| 9 | A file with the chosen name is there | Nivid never writes over it without a question |
| 10 | The app is started twice | The first window comes to the front |
| 11 | The storage is damaged or from a newer version | A clear message, and nothing is overwritten |
| 12 | A search for internet calls while every page is used | None |
| 13 | Text in a project that looks like a web page or a program | Shown as text, never run |
| 14 | Every page with the keyboard alone, and with text at 200% | Usable |
| 15 | Every text of a page | It is in the language file, not in the code |
| 16 | A folder with a space or Hindi letters | Works |

## Not in this task

- The AI part, the internet gateway, the licence check and updates.
- The other languages, after decision 2.
- A shared server for several officers.

## Done when

- Every test above passes on Windows in CI, and all earlier tests still pass.
- The security review has no open point of high severity.
- The list of licences of all libraries is on the About page.
- The trial page, its command and the `trial` switch are taken out.
- The owner has tried it by hand on a Windows computer.
