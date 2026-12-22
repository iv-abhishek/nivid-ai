#!/usr/bin/env bash
# Runs after every file edit. Formats Rust code. Never blocks.
input="$(cat)"
if echo "$input" | grep -q '\.rs"'; then
  cd "$CLAUDE_PROJECT_DIR/engine" 2>/dev/null && cargo fmt >/dev/null 2>&1
fi
exit 0
