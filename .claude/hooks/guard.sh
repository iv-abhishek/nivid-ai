#!/usr/bin/env bash
# Runs before every shell command. Exit 2 blocks the command and tells the agent why.
input="$(cat)"
block() { echo "Blocked by Nivid guard: $1" >&2; exit 2; }

echo "$input" | grep -Eq 'rm[[:space:]]+-[a-zA-Z]*r[a-zA-Z]*f|rm[[:space:]]+-[a-zA-Z]*f[a-zA-Z]*r' && block "recursive delete"
echo "$input" | grep -Eq 'git[[:space:]]+push[^"]*(origin[[:space:]]+main|origin[[:space:]]+HEAD:main|--force|[[:space:]]-f([[:space:]]|"))' && block "push to main or force push. Push a task/ branch and open a PR"
echo "$input" | grep -Eq 'gh[[:space:]]+pr[[:space:]]+merge' && block "only the owner merges"
echo "$input" | grep -Eq '(cat|less|head|tail|grep|source|\.)[[:space:]][^"]*\.env' && block "reading .env. Use environment variables only"
echo "$input" | grep -Eq '(printenv|env)[[:space:]]*($|"|\|)' && block "dumping the environment can leak keys"
echo "$input" | grep -Eiq 'gem\.gov\.in' && block "automated requests to GeM are not allowed (GeM browser check since 30 Nov 2026)"
echo "$input" | grep -Eiq '(insert|update|delete|drop|alter|truncate|create)[[:space:]]+(into|table|from|index|database|schema)?' && echo "$input" | grep -Eq 'psql' && block "database writes. GeM Intelligence is read-only"
echo "$input" | grep -Eq '(b2|aws)[[:space:]]+[^"]*(upload|rm|delete|sync|cp[[:space:]])' && block "writing to B2. B2 is read-only"
echo "$input" | grep -Eq '(projectai|gem-intelligence)/' && echo "$input" | grep -Eq '(>|mv |cp |sed -i|git commit|git push)' && block "changing the Sandarbh or GeM Intelligence repos"
exit 0
