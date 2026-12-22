# Workflow

The human only talks to the **main agent**, which orchestrates the subagents and reports back.
Workflows define a way to work together, not a procedure; they **evolve** when a real need appears.

| Workflow | What | Skill |
| --- | --- | --- |
| discovery | discover a domain, a topic, an epic or a ticket sent back: behaviors, user flows, spec, epics and tickets, Todo | `discovery` |
| implementation | take a ticket in Todo, challenge it, develop it up to a PR | `implementation` |

A ticket that needs to be cut, made precise or discovered further goes back from implementation to
discovery. Some sessions stay outside the workflows (a system design, for example): no formal
process.

| Role | Agent | Acts in |
| --- | --- | --- |
| domain expert (PM/PO) | `product-owner` | implementation: challenge |
| technical expert (tech lead) | `tech-lead` | discovery: technical challenge; implementation: challenge |
| code, one chunk per instance | `developer` | implementation: challenge, development |
| review, never the author | `code-reviewer` | implementation |
| fixing, never the reviewer | `fixer` | implementation |

- Every task starts by syncing with the remote: `git fetch --prune`, then compare the current
  branch with its upstream and with `origin/main`. Any divergence (behind, unpushed commits,
  upstream gone) is reported to the human before working. At session start, the hook
  `.claude/hooks/sync-check.sh` does it and fast-forwards local `main` to `origin/main`; if it
  cannot, it says so and changes nothing. A later task or a subagent syncs itself.
- Ticket flow: Todo → In Progress → To Review (PR open) → To Test (merged, the human validates) →
  Done. An agent never merges and never moves a ticket to Done.
- Each change to the harness (`.claude/`, `CLAUDE.md`) gets its own commit, separate
  from code and from other harness changes.
