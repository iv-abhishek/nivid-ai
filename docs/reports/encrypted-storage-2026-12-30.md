# Encrypted storage, 30 December 2026 (TASK-016)

Nivid can now keep projects, department profiles and review records in one encrypted file on the computer. A copied file tells nobody anything without the Windows account, the recovery code or, for a backup, its password.

## For the owner to decide

1. **Try it on a Windows computer.** Real projects start only after you have seen it work there. The Windows build and tests run on GitHub, but nobody has used it by hand on Windows yet.
2. **Weak points that stay** are under "Known limits". Recommended: okay for Release 1.

## What it does

- **Opening:** the Windows account opens the storage. There is no extra password.
- **Recovery code:** shown once, when the storage is made. It also opens the storage on a new computer. Without the account and the code, nobody can open the projects.
- **Backup:** one encrypted file with a password. Nivid makes a strong password, or refuses one that is easy to guess. One project can be sent to another officer in the same way.
- **Restore never overwrites.** If a project was changed in both places, both are kept.
- **Review records** go into the storage when it is used. Each Word file finds its own record, also under another name.
- **Word files are not encrypted**, because others must be able to open them. Nivid says so when it writes one.
- **Without the storage, everything works as before**, with plain files.

The software is SQLCipher, community edition, with OpenSSL. Their licence texts are in `licences/`, for the "About" page.

## What the reviews found

An independent review and a security review each looked twice. The serious points were:

| Found | Now |
| --- | --- |
| A backup left out projects that looked alike | Every project is copied |
| Two Word files with the same text shared one record | Each has its own |
| A moved final draft lost its decisions without a word | It is found by its content, or Nivid says that it has no record |
| Opening the storage removed the user's own files if their names began with "restore-" | Only files with the exact names that Nivid gives are removed |
| Two final drafts that changed places got each other's decisions | The exact file counts first, then the place, with a note |
| Another document at an old place got the old record | The record is not used if most of its paragraphs are missing |
| A backup made by an attacker could write a file with a name of their choice | The logo gets a name from Nivid, and only PNG and JPEG are taken |
| A backup made by an attacker could hold tables of its own, or a project that cannot be deleted | Refused |
| The id in a Word file could confirm a guess about its folder | The id is random when the storage is used |

The security review ended with "pass": nothing critical or high, and one medium point, the file name in the table above. That point and the low ones in the code were fixed **after** the second reviews. They have tests, but no reviewer has looked at these last fixes.

## Tests

- 824 tests pass on the Mac, and the code check is clean. 39 of the tests are for the storage.
- The version before the last fixes passed on Windows, Mac and Linux on GitHub. The result for the last version is on the pull request.
- The tests cover the table in the task file, with one gap in row 5, below.

**Not tested**

- The key with a real second Windows account. The test uses a stand-in for another account.
- A real power cut and a really full disk. The tests imitate both.

## Known limits

- Whoever is signed in to the Windows account can open the storage.
- Somebody who can write in the folder can put back an older storage file. Nivid does not notice.
- In a folder that several people share, others may be able to delete the storage. The Windows app will use the officer's private folder.
- A final draft that is moved and also changed does not find its record. Nivid says so. After a restore, this also holds for one that was only changed.
- Another tender made from the same clauses, at the place of an old final draft, can still look like the old one. Nivid then says that the file was changed.
- The check for easy passwords is simple. The password that Nivid makes is safer.
- On Mac and Linux, the recovery code is asked for each time.

## Changes to rule data

None.
