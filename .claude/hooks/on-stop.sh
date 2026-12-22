#!/usr/bin/env bash
# Runs when the agent wants to stop. If tests fail, it must keep working (once).
input="$(cat)"
notify() { command -v osascript >/dev/null && osascript -e "display notification \"$1\" with title \"Nivid AI\" sound name \"Glass\"" >/dev/null 2>&1; }

# Avoid loops: if this stop already came from this hook, let it stop.
if echo "$input" | grep -Eq '"stop_hook_active"[[:space:]]*:[[:space:]]*true'; then
  notify "Agent stopped. Tests still failing. Check the report."
  exit 0
fi

cd "$CLAUDE_PROJECT_DIR/engine" 2>/dev/null || exit 0
if git -C "$CLAUDE_PROJECT_DIR" diff --quiet HEAD -- engine data 2>/dev/null && git -C "$CLAUDE_PROJECT_DIR" diff --quiet --cached -- engine data 2>/dev/null; then
  notify "Agent finished. Waiting for you."
  exit 0
fi
out="$(cargo test --quiet 2>&1)"
if [ $? -ne 0 ]; then
  echo "Tests fail. Fix them before stopping:" >&2
  echo "$out" | tail -40 >&2
  exit 2
fi
notify "Agent finished. Tests pass. Waiting for you."
exit 0
