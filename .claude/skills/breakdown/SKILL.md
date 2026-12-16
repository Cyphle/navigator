---
name: breakdown
description: Steps 2 to 5 of the workflow. Break a framed topic down into Linear tickets (and decide whether an ADR is needed), have them reviewed, fix them, then move them to Todo on agreement. Use after framing, when the human wants to move on to tickets.
---

# Breakdown

Tickets follow [`ticketing.md`](ticketing.md), next to this file. Linear: team **NAV** (Navigator), project **Navigator**.

## 1 · Propose the breakdown (terminal)

- **ADR?** Only if a lasting architecture decision is made (`tech-lead`'s opinion). No ADR for its
  own sake: say why one is needed, or why not.
- **The breakdown** as a table: title, objective (one sentence), functional or technical, parent,
  labels, proposed priority.
- One edge case = one ticket. Technical sub-tickets (front, microservice, orchestrator…) are Linear
  sub-issues of the functional ticket.
- An API (HTTP, MCP) created or changed is so in the same ticket, in the service that exposes it and
  in its callers.

The human validates or corrects. **Nothing is created in Linear before their validation.**

## 2 · Write the tickets (Linear, Backlog)

Once the breakdown is validated, create each ticket in **Backlog** with its full content: context,
objective, remarks if needed, acceptance criteria (2 max), examples (3 max), and its labels
(`ticketing.md`).

## 3 · Review

Launch `product-owner` (functional angle) and `tech-lead` (technical angle) in parallel on the
created tickets, then present their remarks to the human along with yours. Fix the tickets according
to their decisions. Loop as long as they ask.

## 4 · Todo

Move to **Todo** only the tickets the human declares ready.
