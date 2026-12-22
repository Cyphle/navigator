---
name: implementation
description: The implementation workflow. Take a Linear ticket in Todo, have it challenged (features, feasibility, size), then develop its tasks, one PR each, up to review by the human, with developers per chunk and a review (code-reviewer) / fix (fixer) loop. A ticket that needs to be cut, made precise or discovered further goes back to discovery. Use when the human launches a ticket (e.g. "launch NAV-42").
---

# Implementation

One ticket at a time. Each task (sub-issue) gets its own branch and PR. At most **2 tasks in
implementation at the same time** (In Progress). Proof and git: [`proof-and-git.md`](proof-and-git.md), next to this file.
Ticket format: [`ticketing.md`](../discovery/ticketing.md).

## 1 · Start

1. Read the ticket, its sub-issues and its parent in Linear.
2. Check that it is in **Todo** and that no other ticket is In Progress. Otherwise, say so and stop.
   Tickets in To Review or To Test do not block.
3. Move the ticket to **In Progress**.

## 2 · Challenge 🛑

In parallel, read only:

| Agent | Angle |
| --- | --- |
| `product-owner` | the feature: one business rule, edge cases apart, testable, consistent vocabulary |
| `tech-lead` | feasibility, security, size, tasks per chunk and layer, ADR needed or not |
| `developer`, one per touched chunk | feasibility and size in its chunk |

Present their remarks to the human, with yours. The human decides:

- **go**: write the missing tasks (sub-issues), announce them to the human (ID, title), list them by
  ID in the ticket's Tasks section, then step 3;
- **back to discovery**: the ticket must be cut, made precise or discovered further. Move it back to
  **Backlog** with a comment saying why, and stop: it re-enters the skill `discovery`.

## 3 · Develop

Steps 3 to 5 run per task. Take the next tasks in build order, up to 2 In Progress at a time, only
those whose dependencies are merged; move each to **In Progress**.

1. Create the branch `nav-<n>-<slug>` (`<n>`: the task's number) from `main` in a dedicated worktree
   (`git worktree add`), then `mise run <chunk>:install` for each touched chunk that defines it.
2. One `developer` per touched chunk, in this worktree, with: the task, its parent ticket, its chunk,
   the expected proof.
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
4. Move the task to **To Review**, link the PR to it. Report to the human.

After a merge, move the task to **To Test** (the human validates it there) and delete its worktree.
When a merge frees a slot, take the next task. When every task is merged, move the ticket to **To
Test**. Never merge, never move to Done: the human moves a validated ticket to Done.
