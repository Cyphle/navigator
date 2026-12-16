---
name: implementation
description: The implementation workflow. Take a Linear ticket in Todo, have it challenged (features, feasibility, size), then develop it up to a PR ready for human review, with developers per chunk and a review (code-reviewer) / fix (fixer) loop. A ticket that needs to be cut, made precise or discovered further goes back to discovery. Use when the human launches a ticket (e.g. "launch NAV-42").
---

# Implementation

One ticket at a time. Proof and git: [`proof-and-git.md`](proof-and-git.md), next to this file.
Ticket format: [`ticketing.md`](../discovery/ticketing.md).

## 1 · Start

1. Read the ticket, its sub-issues and its parent in Linear.
2. Check that it is in **Todo** and that no other ticket is In Progress. Otherwise, say so and stop.
3. Move the ticket to **In Progress**.

## 2 · Challenge 🛑

In parallel, read only:

| Agent | Angle |
| --- | --- |
| `product-owner` | the feature: one business rule, edge cases apart, testable, consistent vocabulary |
| `tech-lead` | feasibility, security, size, tasks per chunk and layer, ADR needed or not |
| `developer`, one per touched chunk | feasibility and size in its chunk |

Present their remarks to the human, with yours. The human decides:

- **go**: write the missing tasks (sub-issues), then step 3;
- **back to discovery**: the ticket must be cut, made precise or discovered further. Move it back to
  **Backlog** with a comment saying why, and stop: it re-enters the skill `discovery`.

## 3 · Develop

1. Create the branch `nav-<n>-<slug>` from `main` in a dedicated worktree (`git worktree add`), then
   `mise run <chunk>:install` for each touched chunk that defines it.
2. One `developer` per touched chunk, in this worktree, with: the ticket, its chunk, the expected
   proof. Chunks with no dependency between them in parallel; otherwise in dependency order (e.g.
   service, then navigator, then front).
3. When a developer is done, commit their part: one commit per chunk, prefixed `NAV-<n>`.

A blocked developer (impossible proof…): escalate to the human, who decides.

## 4 · Review and fixes

Loop, until a review with no blocking remark:

1. A `code-reviewer` reviews `git diff main...<branch>`.
2. If there are blocking remarks: a `fixer` (never that reviewer) fixes them; commit the fix.
3. A **new** `code-reviewer` instance reviews the result.

Beyond 3 rounds, stop and escalate the disagreement to the human.

## 5 · PR

1. Check the proof and the touched chunks' checks yourself; if an API changed, that its callers
   followed.
2. Run the touched chunks' tests (`mise run <chunk>:test*`, when the chunk has some); if one
   fails, a `fixer` fixes, then a new review of the fix. Push the branch.
3. Open the PR to `main`: title `NAV-<n> <title>`, body = objective, what changes, the proof, the
   points to look at.
4. Move the ticket to **To Review**, link the PR to it. Report to the human.

Never merge, never move to Done: that is the human's job. After their merge, delete the worktree.
