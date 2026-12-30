# The Windows app, part 1, 30 December 2026 (TASK-017)

An officer can now use Nivid without typing a command: from the first start to a Word draft. Every page says "Test version. Do not enter real projects."

## What it does

| Page | In the app |
| --- | --- |
| First start | Shows the recovery code once, in eight groups. The officer writes it down or prints it, and types two groups to confirm |
| Projects | New, open, and delete after a second question |
| Department | Name, rules, place, officers, texts on each page, logo and usual answers |
| 1. Questions | Only what is still needed for this purchase. Each answer is saved at once |
| 2. Route | Every route with its reason and rules, the type, the parts and the documents |
| 3. Items | From the library or the officer's own, with a tick for "checked" |
| 4. Answers | What the draft still needs, and what Nivid filled in, each with where it comes from |
| 5. Figures | Size, EMD, PBG and the limits for bidders. Each ratio can be changed |
| 6. Draft | The points that Nivid found, and the button for the Word file |
| About | Version, dates of the rule tables, and the licences of all 251 libraries |

## How it is built

- **One engine.** The app and the command line use the same code. The shared steps moved from the command line into the library.
- **Four functions.** The page can call only `ask`, `save_word`, `choose_logo` and `close`. It never names a file. Windows asks for the place.
- **One file of texts.** All page texts are in `app/src/text/en.json`. A test fails if a text stands anywhere else.
- **Nothing is lost quietly.** A refused answer stays in its field with the message. Leaving or closing with something that is not saved asks first.
- **Storage:** `%LOCALAPPDATA%\Nivid storage`.

## Change in the data

`data/intake.json`: three answers to "What else is needed with the goods?" now name the part of the document they bring: installation, upkeep and training. No rule changed and nothing was marked verified.

## How it was checked

- **Engine:** 846 tests pass on the Mac, 22 of them for this app. Clippy is clean.
- **Pages:** 8 tests pass.
- **Packaged app on the Mac:** it opens, a second start ends by itself, and the window closes.

The page tests use the real engine. They go the whole way from the first start to the Word file, and check each page for labels, contrast and text that is cut off, also with text of 200 % and in a window 480 wide.

On GitHub, a Windows computer builds the installer, installs it, closes the internet for the app, and goes the same way in the installed app. It then looks for typed words in the app's folders, and reads the firewall's log for any try to reach the internet.

**On Windows:** see the check "App (Windows)" on the pull request.

Not fully covered: the test computer has more on it than a clean one, only the first start is tested with the keyboard alone, and no test looks at the question of Windows before a file is replaced.

## Reviews

1. **Independent review, first round: fail.** Three serious faults: a half-typed date removed the saved one, a department filled in later could lock a project, and "Leave without saving" could lose a form. There were ten smaller points.
2. **Security review: pass, no high finding.** Four medium points: the browser part could keep typed text, crash reports, a weak internet test, and an uninstaller that can delete the projects. All are changed. The crash reports stay a known limit until tried on Windows.
3. **Independent review, second round: pass.** All points are fixed. Its new small points are fixed too, with tests where possible, but were not reviewed again.

## Known limits

- **WebView2 is needed.** The app shows its pages with a part of Windows called WebView2. Windows 11 has it. A Windows 10 computer without it cannot open the app, and the installer does not say so.
- **Crash reports.** If the page part crashes, Windows can keep a copy of its memory. Two switches should turn that off, but a crash was not tried on Windows. This must be settled before real projects.
- **Windows warns** about an unknown publisher, because the installer is not signed.
- **English only.** The questions and messages from the rule tables and the engine are English and need the same step as the pages.
- **A table of places** cannot be entered in the app yet. Some blanks can be filled only in Word. The page says so.
- **One department** is used, the one that was changed last. Its own usual ratios are not on the page.
- **All groups of questions** stand on one page. The task first said one group at a time.
- **No backup page** yet. It is in part 2.

## For the owner

1. Install the app on a Windows computer and make one draft with made-up data. The installer is under "Artifacts" of the check "App (Windows)" on the pull request.
2. The line "Test version" stays until you say that it can go.
