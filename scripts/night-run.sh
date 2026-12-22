#!/usr/bin/env bash
# Overnight build on the owner's Mac. Runs the next approved step headless, then stops.
# It never merges and never pushes to main (guarded by .claude/settings.json and hooks).
set -u
REPO="$HOME/Downloads/nivid-ai"
LOG_DIR="$REPO/.nivid-logs"
mkdir -p "$LOG_DIR"
LOG="$LOG_DIR/night-$(date +%Y-%m-%d).log"
cd "$REPO" || exit 1

# Only run if the owner left a go-ahead file, so nothing starts by surprise.
if [ ! -f "$REPO/.nivid-go" ]; then
  echo "$(date) no .nivid-go file, skipping" >> "$LOG"
  exit 0
fi
rm -f "$REPO/.nivid-go"

git fetch -q origin
claude -p "/next-task" \
  --permission-mode acceptEdits \
  --max-turns 200 \
  --output-format text >> "$LOG" 2>&1

osascript -e 'display notification "Night run finished. Open docs/STATUS.md or run /status." with title "Nivid AI" sound name "Glass"' >/dev/null 2>&1
