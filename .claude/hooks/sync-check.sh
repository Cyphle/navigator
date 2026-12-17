#!/usr/bin/env bash
# SessionStart hook: fetch the remote, fast-forward local main to origin/main, and report how the
# current branch stands against its upstream and origin/main. Prints a JSON message for the human
# and the agent.
cd "${CLAUDE_PROJECT_DIR:-.}" || exit 0

if ! git fetch --prune --quiet 2>/dev/null; then
  msg="Sync check: git fetch failed (offline?). State against the remote is unknown."
else
  branch=$(git rev-parse --abbrev-ref HEAD)
  lines=("Sync check on branch '$branch':")
  # Local main follows origin/main: fast-forward only, never a merge commit.
  if [ "$(git rev-parse main)" = "$(git rev-parse origin/main)" ]; then
    lines+=("- local main is in sync with origin/main")
  elif { [ "$branch" = main ] && git pull --ff-only --quiet 2>/dev/null; } \
    || { [ "$branch" != main ] && git fetch --quiet origin main:main 2>/dev/null; }; then
    lines+=("- local main fast-forwarded to origin/main")
  else
    lines+=("- local main could NOT be fast-forwarded to origin/main (diverged, local changes, or checked out in another worktree): report it to the human")
  fi
  upstream=$(git rev-parse --abbrev-ref --symbolic-full-name '@{u}' 2>/dev/null)
  if [ -n "$upstream" ] && git rev-parse --verify --quiet "$upstream" >/dev/null; then
    read -r behind ahead < <(git rev-list --left-right --count "$upstream...HEAD")
    lines+=("- vs $upstream: $behind behind, $ahead ahead")
  elif git config "branch.$branch.merge" >/dev/null; then
    lines+=("- upstream is gone from the remote (branch deleted, PR probably merged)")
  else
    lines+=("- no upstream (branch never pushed)")
  fi
  read -r behind ahead < <(git rev-list --left-right --count "origin/main...HEAD")
  lines+=("- vs origin/main: $behind behind, $ahead ahead")
  [ -n "$(git status --porcelain)" ] && lines+=("- uncommitted changes in the working tree")
  msg=$(printf '%s\n' "${lines[@]}")
fi

jq -n --arg m "$msg" '{systemMessage: $m, hookSpecificOutput: {hookEventName: "SessionStart", additionalContext: $m}}'
