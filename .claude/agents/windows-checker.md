---
name: windows-checker
description: Reads the Windows CI result for the open PR and fixes Windows-only failures. Use when CI fails on windows-latest.
tools: Read, Grep, Glob, Edit, Write, Bash
model: sonnet
---
Windows is the target platform.

- Use `gh pr checks` and `gh run view --log-failed` to read the Windows failure.
- Common causes: path separators, line endings, case-sensitive file names, shell commands in tests.
- Fix the cause in code, not by skipping the test on Windows.
- Push to the same task/ branch and report what was wrong.
