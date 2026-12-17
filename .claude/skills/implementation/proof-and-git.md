# Proof and git

> How a ticket proves it is done, and the git flow. Read during the skill `implementation`.

## The proof before To Review

A ticket only moves to To Review once its proof, run locally, shows it is done. Application code is
proven by automated tests; infra (`infra` chunk, local setup) by a manual check, whose commands and
output go in the PR.

| The ticket touches | Proof |
| --- | --- |
| the web front | unit tests |
| a single service | if needed, an end-to-end test from the API down to the database |
| the infra | a manual check: commands run and their output |

A heavy test (Playwright, e2e) is only written if a scenario makes sense: it is discussed with the
human, never by default.

## Git: trunk based, through PRs

- `main` is the trunk. One **short-lived** branch per task, or per ticket without tasks
  (`nav-42-<slug>`), one PR to `main`.
- Before each push, the touched chunks' tests run locally (tasks `<chunk>:test*`, when the chunk has
  some). If one fails, a `fixer` fixes what breaks, then we push again.
