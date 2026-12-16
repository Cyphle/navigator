# The workflow in detail

## The steps

| Step | Who | Linear status | Tool |
| --- | --- | --- | --- |
| 1 · Framing | human + agent, `product-owner`, `tech-lead` | — | skill `framing` |
| 2 · Breakdown validated in the terminal, tickets written in Linear | agent | Backlog | skill `breakdown` |
| 3–4 · Review, challenge, fixes | human, `product-owner`, `tech-lead` | Backlog | skill `breakdown` |
| 5 · Ready, on explicit agreement | agent | Todo | skill `breakdown` |
| 6 · Development, one ticket at a time | `developer` × chunk | In Progress | skill `ticket` |
| 7 · Review and fixes, in a loop, then PR ready | `code-reviewer`, `fixer` | To Review | skill `ticket` |
| 8 · Human review and merge | **human** | Done | — |
| 9 · Deployment | human | — | — |

## The proof before To Review

A ticket only moves to To Review if an automated test, run locally, proves it is done.

| The ticket touches | Proof |
| --- | --- |
| the web front | unit tests |
| a single service | if needed, an end-to-end test from the API down to the database |

A heavy test (Playwright, e2e) is only written if a scenario makes sense: it is discussed with the
human, never by default.

## Git: trunk based, through PRs

- `main` is the trunk. One **short-lived** branch per ticket (`nav-42-<slug>`), one PR to `main`.
- Before each push, the git hook `.githooks/pre-push` (enabled by `git config core.hooksPath
  .githooks`) runs every test of every chunk (tasks `<chunk>:test*`). If it blocks the push, a
  `fixer` fixes what breaks, then we push again.
