---
description: Build the next step of the current task with the full agent pipeline
---
Read CLAUDE.md, docs/STATUS.md and the task file $ARGUMENTS (or the first task in docs/STATUS.md marked "planned" or "building").

For the next unfinished step:
1. Create or switch to branch task/<task number>-<short name> from the latest main.
2. Use the test-writer agent to write failing tests.
3. If rule values are needed, use the rules-curator agent, then the source-checker agent.
4. Use the builder agent until all tests and clippy pass.
5. Use the reviewer agent. Fix everything it fails, then review again.
6. Use the report-writer agent.
7. Commit, push the task/ branch and open or update a PR to main with the report as the description.
8. Stop. Do not start the next step until the owner says okay.
