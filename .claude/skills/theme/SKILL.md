---
name: theme
description: Steps 2 to 5 of the workflow. Take a theme (docs/specs/), an epic or a framed topic; specify just enough of it, split the next slice into ordered Linear tickets, spikes and epics, have them reviewed, then move them to Todo on agreement. Use when the human wants to work on a theme or an epic, or to move a framed topic to tickets.
---

# Theme

Specify and build **at the same time**, iteratively: no V cycle. A run details **only the next
slice**; the rest stays in epics, split later. Tickets follow [`ticketing.md`](ticketing.md), next
to this file. Linear: team **NAV** (Navigator), project **Navigator**.

## Input

| Input | First run or later |
| --- | --- |
| a theme (`docs/specs/<theme>.md`) | first run: a walking skeleton (thinnest demonstrable slice) and epics |
| an epic (Linear ticket labeled `epic`) | later run: when the ready tickets are nearly done, the top epic |
| a framed topic (skill `framing`) | a slice and, if needed, epics |

## 1 · Read

- The spec of the theme, and [`families-and-sharing.md`](../../../docs/specs/families-and-sharing.md),
  which every theme relies on.
- The open tickets and epics of the Navigator project, and the Done ones of the theme.
- What is already built, in the code: each slice teaches something that the next one uses.

## 2 · Specify just enough 🛑

With the human (two questions at a time at most, `communication.md` rule) and `product-owner`:

1. **The behaviors of the domain first**: what it can do and its rules, with no screens and no user
   flows. A user flow means nothing until the domain's possibilities are understood.
2. **Then the next slice only**, picked from these behaviors: its business rules, edge cases and
   examples.

Write them into `docs/specs/<theme>.md`. Open questions that do not block the slice stay open.

## 3 · Split 🛑

`tech-lead`: chunks touched, risks, unknowns, tasks, and whether an **ADR** is needed (only for a
lasting architecture decision: say why one is needed, or why not).

Propose a table: title, kind (ticket, spike, epic, task), objective (one sentence), parent, labels.

- **Tickets**: the next slice, 1 to 3 tickets.
- **Spikes**: one per unknown that blocks a ticket.
- **Epics**: the rest of the theme or epic, at a high level.
- **Tasks**: the implementation steps of each ticket.

## 4 · Order 🛑

Place the new items in the existing order. Criteria, in order:

1. dependencies: spikes and prerequisites first;
2. the walking skeleton, demonstrable end to end;
3. value for the user against risk;
4. an edge case after its happy path.

Dependencies become `blockedBy` relations. The Linear API cannot set the manual order: give the
human the final order, they rank the tickets in Linear.

**Nothing is created in Linear before the human validates steps 2 to 4.**

## 5 · Write (Linear, Backlog)

Create each item in **Backlog** with its full content and labels ([`ticketing.md`](ticketing.md)),
its parent and its `blockedBy` relations. Commit the spec update (`docs/specs/`).

## 6 · Review

Launch `product-owner` (functional angle) and `tech-lead` (technical angle) in parallel on the
created items, then present their remarks to the human along with yours. Fix the items according to
their decisions. Loop as long as they ask.

## 7 · Todo

Move to **Todo** only the tickets the human declares ready. Epics stay in Backlog.
