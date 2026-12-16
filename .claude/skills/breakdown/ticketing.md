# Tickets

Tickets live in Linear. The goal: build the software **step by step, in small PRs**, with an
**organic and evolving** solution.

## The title

A ticket that only adds a Playwright test is prefixed: `[Playwright] <title>`.

## The content of a ticket

Short and clear:

| Section | Constraint |
| --- | --- |
| Context | — |
| Objective | **one sentence** |
| Remarks | if needed |
| Acceptance criteria | **2 max** |
| Examples | **3 max** |

Beyond these limits, the ticket is probably too big: split it.

## The scope

- **One ticket = one business rule or one technical requirement.** If there are more, split.
- **One edge case = one ticket.** A functional requirement with edge cases gives one ticket per edge
  case.
- **Functional first**: we maximize testable and demonstrable tickets. Front and back are not split
  into separate tickets.
- **Technical sub-tickets**: a functional ticket may be split into technical sub-tickets (front,
  microservice, orchestrator…). They are **Linear sub-issues** of the parent functional ticket.

## The labels

Each ticket carries Linear labels that say what it is about:

- **`Context`, first**: one label per bounded context, created as we go;
- **`Technical`, if needed**: `security`, `infra`…;
- **`Epic`**: one label per group of tickets (create the group and the label if they do not exist).

A label (or a group) is created **in the NAV team**, never at workspace level: a workspace label
shows up in every team.

## The challenge

A ticket is challenged: **functionally, technically, and on its priority**.
