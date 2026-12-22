# How the agents work

Everything runs on the owner's Mac. The owner approves on the Mac only.

## Flow for every step

1. The owner approves a task file in docs/tasks/.
2. `/next-task` runs: test-writer, then rules-curator and source-checker (if rule values are needed), then builder, then reviewer, then report-writer.
3. The work goes to a `task/<number>-<name>` branch and a pull request to main.
4. GitHub Actions tests it on Windows, Mac and Linux.
5. A Mac notification says it is waiting.
6. The owner reads the PR on the Mac and merges it, or writes what to change.

## Agents (.claude/agents/)

| Agent | Job | Edits code? |
|---|---|---|
| test-writer | Failing tests from the task table | Tests only |
| builder | Code until tests and clippy pass | Engine only |
| rules-curator | Rule rows with level, source, para, page | data/ (asks first) |
| source-checker | Confirms para and page in the source | No |
| reviewer | Independent check against "Done when" | No |
| windows-checker | Fixes Windows-only CI failures | Yes |
| report-writer | Report and docs/STATUS.md | Docs only |

## Commands (.claude/commands/)

- `/next-task` builds the next step end to end and stops.
- `/review` runs the independent review only.
- `/report` writes the report, pushes and opens the PR.
- `/status` shows every task, PR and CI result, and the owner's pending decisions.

## Guard rails

- Only the owner merges to main. Agents cannot push to main or force-push (settings deny list, guard hook, branch protection).
- No reading .env. Keys come from the environment only.
- GeM Intelligence database and B2 are read-only. No requests to gem.gov.in.
- Sandarbh and GeM Intelligence repos are never changed from here.
- Changes to data/, CLAUDE.md, the spec, .claude/ and .github/ ask the owner first.
- When the agent stops, the hook runs the tests. If they fail, it must keep working once more, then it stops and notifies.
- Only the owner sets `verified: true` on a rule row.

## Night run (optional)

`scripts/night-run.sh` runs `/next-task` headless at 01:17, only if the owner created the file `.nivid-go` in the repo that evening (`touch .nivid-go`). It never merges.

Turn on:
`cp scripts/com.kennisor.nivid.nightrun.plist ~/Library/LaunchAgents/ && launchctl load ~/Library/LaunchAgents/com.kennisor.nivid.nightrun.plist`

Turn off:
`launchctl unload ~/Library/LaunchAgents/com.kennisor.nivid.nightrun.plist`
