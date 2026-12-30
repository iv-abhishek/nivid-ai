# TASK-016 — Encrypted storage

**Status: merged, 30.12.2026. The owner accepted the known limits. Not yet tried by hand on Windows.** See the [report](../reports/encrypted-storage-2026-12-30.md).

**Goal:** real projects can be saved on the computer, and a copied or stolen file tells nobody anything. TASK-005 and TASK-006 put this before any real project.

**Read first:** `docs/SPEC.md`, "Confidentiality", "Core modules and data model" and "Hardware tiers and licensing"; `CLAUDE.md`, product rule 4.

## The owner's decisions, 30.12.2026: all five as recommended

1. **How is the storage opened?** Recommended: with the officer's Windows account, so there is no extra password. Anyone who is signed in to that account can then open it. An extra password can be added later as a choice.
2. **What if the computer or the Windows account is lost?** Recommended: Nivid shows a recovery code once, at the first start. The office prints it and locks it away. Without the account and without the code, nobody can open the projects, and neither can we.
3. **Can several officers on one computer share the projects?** Recommended: not in Release 1. Each Windows account has its own storage. A project moves to another officer as an encrypted file with a password.
4. **Where does the record of a review go?** Today it is a plain file beside the Word file, and it holds the project's figures. Recommended: into the encrypted storage. The Word file then stands alone. If its record is not found, Nivid says so, as it does now.
5. **Which encryption software?** Recommended: SQLCipher, community edition. It is free, open source, and works with SQLite as the spec asks. Nivid must show its licence text on the "About" page. Its licence is BSD-style and does not forbid use in a paid product, but its pages do not say so in those words.

## What is stored

| Kept in the encrypted storage | Not kept there |
| --- | --- |
| Projects, with all answers and the budget | The rules and clauses that come with Nivid. The licence task protects them |
| Department profiles, usual answers and the logo | Word files that the officer saves. They are the officer's own, in the officer's folder |
| Records of reviews and decisions | Logs. An error message never holds a value from a project |
| Earlier versions of a project | |

**Word files are not encrypted.** Other people must be able to open them. Nivid says this once, when the first file is saved. For the whole disk, an office can turn on BitLocker in Windows.

## How it works

- One file for each Windows account, encrypted as a whole.
- The key is random and made on the computer. It is never derived from a name, a date or the hardware.
- Windows protects the key (DPAPI, for the current user only, not for the whole computer). The recovery code protects a second copy of it.
- The key and the code are never printed, logged or put in an error message. The only exception is the recovery code, which is shown once.
- Each save is complete or does not happen. A power cut leaves the last saved state.
- Each project has a version of its layout. A newer Nivid updates an older file, and keeps a copy until that has worked. An older Nivid refuses a newer file, with a clear message.
- Deleted projects are overwritten in the file. Copies that Windows or a backup made cannot be reached, and Nivid says so.
- **Backup:** one encrypted file, protected by a password. Nivid makes a good one, or the officer types one. Easy ones are refused. It can be opened on another computer.
- Nothing is sent anywhere.

## Command line

The commands of today keep working with plain files, for tests. New ones:

- `store new`, `store list`, `store save <project file>`, `store open <id>`, `store delete <id>`
- `store backup <file>`, `store restore <file>`, `store recover`

Passwords and codes are typed when asked. They are never an argument, because other programs can see those.

## Steps

1. Failing tests for the table below.
2. A small trial that builds SQLCipher on Windows, Mac and Linux in CI. Stop and tell the owner if it does not build on Windows without extra software for the user.
3. Storage, key and versions of the layout.
4. Recovery code, backup and restore.
5. Review records in the storage.
6. Security review, independent review, report and pull request. Stop.

## Tests that must pass

| # | Case | Expected |
| --- | --- | --- |
| 1 | Save a project and open it again | The same project, with every field |
| 2 | Search the storage file and all files beside it, while open and after closing, for the title, budget, department and an officer's name | Nothing is found |
| 3 | Open the file with a normal SQLite program | Refused |
| 4 | Another key, or one byte of the file changed | Refused with a clear message. Nothing is overwritten |
| 5 | The key of another Windows account | Refused (tested with a stand-in for the account; a real second Windows account is not tested) |
| 6 | The right recovery code | Opens, and the key is protected for the new account |
| 7 | A wrong recovery code | Refused. The message does not say how close it was |
| 8 | The program stops in the middle of a save | The state before it is there |
| 9 | The disk is full | A clear message, and the state before it is there |
| 10 | A file of an older layout | Updated, with a copy kept until it worked |
| 11 | A file of a newer layout | Refused, and not changed |
| 12 | Backup, then restore on a clean computer | All projects, profiles and records |
| 13 | A backup with a wrong password, or cut short | Refused. The present storage is not touched |
| 14 | Delete a project, then search the file | Nothing of it is found |
| 15 | Nivid is started twice | The second one says that the storage is in use, or both work without loss |
| 16 | Every error in this table | Its message holds no value, password, code or key |
| 17 | A review of a Word file, with its record in the storage | The same comments and decisions as today |
| 18 | A Word file whose record is in another storage | Nivid says that the record is missing |
| 19 | A folder with a space, Hindi letters or a long path | Works (tested on Windows) |
| 20 | 500 projects | The list opens in under one second on the computers in CI |

## Known limits

- Somebody who can write in the folder can put back an older storage file. Nivid does not notice.
- Whoever is signed in to the Windows account can open the storage. That is decision 1.
- A final draft carries no mark of Nivid. If it is moved and also changed, its record is not found, and Nivid says so. After a restore, the same holds for one that was only changed, because backups do not hold places.
- Keys and texts are in the memory of the computer while Nivid runs. BitLocker protects what Windows writes from there to the disk.
- In a folder that several people share, others may be able to delete the storage. The Windows app must use the officer's private folder (`%LOCALAPPDATA%`).
- Another tender made from the same clauses, at the place of an old final draft, can still look like the old one. Nivid then says that the file was changed.
- On Mac and Linux, no account protects the key. The recovery code is asked for each time.

## Not in this task

- The Windows app. This is the storage that it will use.
- The licence, and the encryption of clauses and templates.
- A shared server for several offices.
- Real projects. They start only when the owner has seen this task work on a Windows computer.

## Done when

- Every test above passes, and all earlier tests still pass, on Windows, Mac and Linux in CI.
- The security review has no open point of high severity.
- The report is in `docs/reports/`, and the pull request is open.

## What was checked, and what was not

- **Read on 30.12.2026:** the licence page and project page of SQLCipher, Microsoft's page on `CryptProtectData`, and the project pages of `rusqlite` and SQLite3 Multiple Ciphers.
- Microsoft says that normally only the same user, on the same computer, can open what DPAPI protects. A user whose profile moves between computers can also open it on another one.
- **Settled by the build:** SQLCipher encrypts its helper files (tests 2 and 8), and it builds on Windows in CI without anything extra for the user.
- **Second choice:** SQLite3 Multiple Ciphers (MIT licence), if SQLCipher does not build cleanly on Windows.
