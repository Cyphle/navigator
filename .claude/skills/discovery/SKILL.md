---
name: discovery
description: The discovery workflow. Discover a domain, a topic, an epic or a ticket sent back by implementation, with the human; define its behaviors, first user flows, the spec, then the epics and tickets in Linear, and move the ready tickets to Todo. Use when the human opens a domain, a theme, a topic or an epic, or when a ticket needs to be cut, made precise or discovered further.
---

# Discovery

A way to work together, not a procedure: the parts below are done in the order the discussion needs.
Specify and build **at the same time**, iteratively: a discovery details **only the next slice**;
the rest stays in epics. Tickets follow [`ticketing.md`](ticketing.md), next to this file. Linear:
team **NAV**, project **Navigator**.

## Who

The human and the main agent. `tech-lead` is consulted for a **technical challenge** when the topic
calls for it: feasibility, security issues, other technical issues that may occur, and whether an
ADR is needed. Two questions at a time at most (`communication.md`).

## Input

| Input | Output |
| --- | --- |
| a theme (`docs/specs/<theme>.md`), first time | behaviors, a walking skeleton (thinnest demonstrable slice), epics |
| a topic, a problem, an idea | the need understood, then a slice and, if needed, epics |
| an epic | its next slice |
| a ticket sent back by implementation | the ticket cut, made precise or discovered further |

## Parts

- **Read**: the theme's spec and [`families-and-sharing.md`](../../../docs/specs/families-and-sharing.md),
  which every theme relies on; the open Linear items; what is already built.
- **Understand the need** (topic): what, for whom, what for, the objective in one sentence.
  Challenge usefulness and simpler alternatives.
- **Behaviors first**: what the domain can do and its rules, with no screens and no user flows. A
  user flow means nothing until the domain's possibilities are understood.
- **User flows and the next slice**, picked from the behaviors: business rules, edge cases, examples.
  Open questions that do not block the slice stay open.
- **Write the spec** into `docs/specs/<theme>.md` and commit it.
- **Tickets**: propose a table (title, kind, objective, parent, labels) and an order: dependencies
  and spikes first, the walking skeleton, value against risk, an edge case after its happy path.
  Dependencies become `blockedBy` relations; the human ranks in Linear (the API cannot).
- **Write in Linear**, once the human validates: each item in **Backlog**, with its content, labels,
  parent and relations.
- **Todo**: move the tickets the human declares ready. Epics stay in Backlog.

Nothing is created in Linear before the human validates it.
