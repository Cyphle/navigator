---
name: ticket
description: Steps 6 and 7 of the workflow. Develop a Linear ticket in Todo up to a PR ready for human review. Developers per chunk, then a review (code-reviewer) / fix (fixer) loop. Use when the human launches a ticket (e.g. "launch NAV-42").
---

# Ticket

One ticket at a time. Steps, proof and git: [`workflow.md`](workflow.md), next to this file.

## 1 · Start

1. Read the ticket, its sub-tickets and its parent in Linear.
2. Check that it is in **Todo** and that no other ticket is In Progress. Otherwise, say so and stop.
3. Create the branch `nav-<n>-<slug>` from `main` in a dedicated worktree (`git worktree add`), then
   `mise run <chunk>:install` for each chunk (the pre-push hook tests every chunk). Move the ticket
   to **In Progress**.

## 2 · Develop

One `developer` per touched chunk, in this worktree, with: the ticket, its chunk, the expected proof.
Chunks with no dependency between them are done in parallel; otherwise in dependency order (e.g.
microservice, then orchestrator, then front).

When a developer is done, commit their part: one commit per chunk, prefixed `NAV-<n>`.

A blocked developer (impossible proof…): escalate to the human, who decides.

## 3 · Review and fixes

Loop, until a review with no blocking remark:

1. A `code-reviewer` reviews `git diff main...<branch>`.
2. If there are blocking remarks: a `fixer` (never that reviewer) fixes them; commit the fix.
3. A **new** `code-reviewer` instance reviews the result.

Beyond 3 rounds, stop and escalate the disagreement to the human.

## 4 · PR

1. Check the proof and the touched chunks' checks yourself; if an API changed, that its callers
   followed.
2. Push the branch. The pre-push hook runs all the tests; if it blocks, a `fixer` fixes, then a new
   review of the fix. If it blocks for lack of a test task or because `mise` fails, escalate to the
   human.
3. Open the PR to `main`: title `NAV-<n> <title>`, body = objective, what changes, the proof, the
   points to look at.
4. Move the ticket to **To Review**, link the PR to it. Report to the human.

Never merge, never move to Done: that is the human's job. After their merge, delete the worktree.
