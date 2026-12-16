# Proof and git

> How a ticket proves it is done, and the git flow. Read during the skill `implementation`.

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
- Before each push, the touched chunks' tests run locally (tasks `<chunk>:test*`). If one fails, a
  `fixer` fixes what breaks, then we push again.
