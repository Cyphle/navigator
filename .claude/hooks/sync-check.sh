#!/usr/bin/env bash
# SessionStart hook: fetch the remote, fast-forward local main to origin/main (git pull --ff-only
# origin main where main is checked out, else git fetch origin main:main), and report how the
# current branch stands against its upstream and origin/main. Prints a JSON message for the human
# and the agent.
cd "${CLAUDE_PROJECT_DIR:-.}" || exit 0

if ! git fetch --prune --quiet 2>/dev/null; then
  msg="Sync check: git fetch failed (offline?). State against the remote is unknown."
else
  branch=$(git rev-parse --abbrev-ref HEAD)
  lines=("Sync check on branch '$branch':")
  # Local main follows origin/main: fast-forward only (never a merge commit, never lost work).
  before=$(git rev-parse --verify --quiet refs/heads/main)
  target=$(git rev-parse --verify --quiet refs/remotes/origin/main)
  if [ -z "$target" ]; then
    lines+=("- origin/main not found: report it to the human")
  elif [ "$before" = "$target" ]; then
    lines+=("- local main is in sync with origin/main")
  elif [ -n "$before" ] && ! git merge-base --is-ancestor "$before" "$target"; then
    if git merge-base --is-ancestor "$target" "$before"; then why="main is ahead of origin/main, unpushed commits"; else why="main has diverged from origin/main"; fi
    lines+=("- local main could NOT be fast-forwarded to origin/main ($why): report it to the human")
  else
    # main is behind (or missing): update it where it is checked out, else through a fetch.
    wt=$(git worktree list --porcelain | awk '/^worktree /{p=substr($0,10)} $0=="branch refs/heads/main"{print p; exit}')
    if [ -n "$wt" ]; then
      git -C "$wt" pull --ff-only --no-rebase --no-autostash --quiet origin main >/dev/null 2>&1
    else
      git fetch --quiet origin main:main >/dev/null 2>&1
    fi
    after=$(git rev-parse --verify --quiet refs/heads/main)
    if [ -n "$after" ] && [ "$after" != "$before" ] && git merge-base --is-ancestor "$target" "$after"; then
      if [ -z "$before" ]; then lines+=("- local main created from origin/main"); else lines+=("- local main fast-forwarded to origin/main"); fi
    else
      lines+=("- local main could NOT be fast-forwarded to origin/main (local changes in the way, or pull failed): report it to the human")
    fi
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
