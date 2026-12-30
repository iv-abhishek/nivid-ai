# The Windows app, part 2, 30 December 2026 (TASK-017)

An officer can now finish the whole way in the app: from the Word draft that comes back to the public copy. Projects can be saved in a backup and moved to another computer. Every page still says "Test version. Do not enter real projects."

## What is new

| Page | In the app |
| --- | --- |
| Word files | Open a file from Word. Nivid shows what is still open, what was decided, and the reason in the officer's own words. It never changes the file that was opened |
| | Four files can follow from it: the next file copy, the final draft, the decision summary and the public copy |
| | The public copy is made only when nothing stops it. The page lists what does. The officer's own open comments are left out only after a question |
| | A document from somebody else can be checked too, alone or with one of the projects |
| Earlier versions | The answers as they were at each draft, at each backup and each time the project was opened. Going back makes a new version, so nothing is lost |
| Backup | Everything or one project, in one encrypted file. Nivid makes the password, or the officer types one twice |
| | Restore adds what the backup holds. Nothing that is here is lost, and the department in use stays the same |
| First start | Says what to do when Nivid was used on another computer before |

The recovery code already opens a storage that was copied from another Windows account. That was part 1.

## How it is built

- **One engine.** The names of the new files moved from the command line into the library. A test compares the final draft and the summary of the app with those of the command line.
- **Files stay with Windows.** The page never sends the place of a file. It can only ask for the window in which the officer chooses one.
- **The file is read again for each step,** because the officer works on it in Word at the same time.
- **A file and its record belong together.** If the record cannot be kept, the new file is taken away and the old one comes back.
- **A new version after each backup.** So a restore finds the same version again, and does not double the project.

No rule and no data table changed. Nothing was marked verified.

## How it was checked

- All engine tests: 860 passed, 0 failed. Clippy is clean for the engine and for the window.
- Page tests: 9 of 9, with the real engine behind the pages. They include large text, a small window, the keyboard, and a computer check of accessibility.
- The app was packaged on a Mac without an error. It was not started from that package.
- **Windows, part 1:** the check had failed after the merge of #37. The app was fine. The test could not reach its page, because WebView2 on the check computer took the setting for it only from the part of the registry that an administrator writes. With that, the whole test of part 1 passed with the real installer: first start, a project, the Word file through the window of Windows, a second start, closing and starting again. The separate look at the firewall's log was not part of that short run.
- **Windows, part 2:** the same test now also opens a Word file, makes the final draft, goes back to a version, and makes and restores a backup. Its first run in this pull request failed. The app was waiting correctly, but the test typed the name of the file while Windows still put in its own, and letters were lost. The test now fills in the box of that window directly. After that it passed eight times out of eight, with the installer that the first run had built. The look at the firewall's log, which proves that no call leaves the computer, runs only in the full check of this pull request.
- Once, four tests failed with "The storage gave an error" while the computer was busy with a second build. It did not come back in 21 more runs of these tests or in the full run. The cause is not known. The message now has the number of the error, so that a next time says more.

## Reviews

An independent review, with a look at security, failed the first version. It found two serious faults:

- A changed EMD or other term was shown as "The same answers as now", with no way back.
- Notes about the public copy, for example about a link to a folder, were not shown.

It also found that a wrong clock on another computer could change the department in use, that comments could be left out which the question did not name, and five smaller points. All were fixed, each with a test where a test can show it. The second review passed the code. Its seven small points were fixed after that, and those last fixes had no third review.

## Known limits

- **Same limits as in part 1:** WebView2 is needed, the installer is not signed, crash reports are not tried, and the engine's messages are in English.
- **The decision itself is made in Word,** by a reply, a change or a deleted comment. The page only shows it.
- **Word files are not in a backup.** Only the projects, the department and the decisions on the files are.
- **After a move,** a final draft whose name or folder and words both changed is not recognised. The file copy is, because it carries its own number.
- **The same file by two network names** may not be seen as the file that is open. Windows still asks before it is replaced.

## For the owner

1. Try the way on Windows with made-up data: draft, change it in Word, open it under "Word files", final draft, public copy, backup, restore.
2. Say okay or not okay to the wording on the new pages. All of it is in `app/src/text/en.json`.
3. Merge when the checks are green.
