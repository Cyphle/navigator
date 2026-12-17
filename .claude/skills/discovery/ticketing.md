# Tickets

Tickets live in Linear. The goal: build the software **step by step, in small PRs**, with an
**organic and evolving** solution. The order of the tickets is their priority: **few open tickets**,
so that the order stays easy to manage.

## The kinds

| Kind | What | Label | Parent |
| --- | --- | --- | --- |
| Ticket | a functional, testable and demonstrable change | — | an epic, if any |
| Spike | a time-boxed investigation of one unknown | `spike` | an epic, if any |
| Epic | a high-level feature, to analyze and split later | `epic` | an epic, if any |
| Task | an implementation step of a ticket | — | its ticket |

## The title

A ticket that only adds a Playwright test is prefixed: `[Playwright] <title>`.

## The content

### Ticket

Short and readable: a human scans it in a minute.

| Section | Constraint |
| --- | --- |
| Context | a few lines |
| Objective | **one sentence** |
| Tasks | what to build, as a list |
| Acceptance scenarios | **2 max** |
| Other sections | only those the ticket needs |

- **One subject per section.** No catch-all section ("Remarks", "Notes"): a task goes in Tasks, an
  exclusion in Out of scope, a risk in Warnings.
- **Other sections fit the ticket**, for example: Out of scope, Warnings, Decisions, Examples (concrete
  values of a business rule). None is mandatory.
- **An acceptance scenario is a test a human runs**: steps, then the expected result, meaningful as a
  whole ("start the infra, stop it: no container is left"). A point that means nothing alone (one
  command, "runs twice", "works from any folder") is not a scenario: it is a detail of a task or of
  the proof.

Beyond these limits, the ticket is probably too big: split it.

### Spike

| Section | Constraint |
| --- | --- |
| Context | the ticket(s) it unblocks |
| Question | **one** |
| Time-box | in days |
| Output | a decision: an ADR if it is a lasting architecture decision, otherwise in `docs/specs/` |

### Epic

| Section | Constraint |
| --- | --- |
| Context | — |
| Objective | **one sentence** |
| Scope | what it covers, as a list |
| Open questions | if any |

An epic is split by a later discovery (skill `discovery`): its tickets, spikes and sub-epics become its
sub-issues.

### Task

One sentence: the step, in its chunk and layer. Tasks follow the build order, for example:

1. `<service>`: implement the domain;
2. `<service>`: the API;
3. `navigator`: call the new function;
4. `front`: the screen.

- A ticket's tasks are its sub-issues. The ticket's Tasks section lists them **by ID**, in build
  order: opening the ticket shows where its implementation is done.
- Every ticket or task created is announced to the human: ID and title.

## The scope

- **One ticket = one business rule or one technical requirement.** If there are more, split.
- **One edge case = one ticket.**
- **Functional first**: tickets are functional; front and back are not split into separate tickets.
  The technical split is in the tasks.
- An API created or changed is so in the same ticket, in the service that exposes it and
  in its callers.

## The order

- The manual order in Linear is the priority. The Linear API cannot set it: the human ranks.
- A real dependency is a `blockedBy` relation.
- The priority field is not used.

## The labels

- **`Context`**: one label per bounded context, created as we go;
- **`Technical`, if needed**: `security`, `infra`…;
- **`epic`**, **`spike`**: the kind.

A label (or a group) is created **in the NAV team**, never at workspace level: a workspace label
shows up in every team.

## The challenge

A ticket is challenged: **functionally, technically, and on its place in the order**.
