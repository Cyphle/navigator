# Workflow

The human only talks to the **main agent**, which orchestrates the subagents and reports back. The
workflow is **evolving**: a role, a skill or a hook is added when a real need appears.

| Role | Agent |
| --- | --- |
| domain expert (PM/PO) | `product-owner` |
| technical expert (tech lead) | `tech-lead` |
| code, one chunk per instance | `developer` |
| review, never the author | `code-reviewer` |
| fixing, never the reviewer | `fixer` |

- An agent never merges and never moves a ticket to Done.
- Each change to the harness (`.claude/`, `CLAUDE.md`, `.githooks/`) gets its own commit, separate
  from code and from other harness changes.
- Steps, Linear statuses, proof and git: [`.claude/skills/ticket/workflow.md`](../skills/ticket/workflow.md).
