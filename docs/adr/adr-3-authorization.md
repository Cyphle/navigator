# ADR-3 — Authorization: authorized ids from the sharing context, filtered in SQL

> How every service answers "can person P see item I?" and lists only what P can see. Read it
> before writing a read, a write or a search on any item.

**Status**: accepted

## Context

- An item has one creator, at least one admin, and is visible only to its admins, its family's
  members and its shares ([Families & sharing](../specs/families-and-sharing.md), B1–B14).
- Every service, the RAG included, must return only what P can see, with paging and sorting done by
  SQL, never by filtering in memory.
- The rule must be written once: chunks share no code.

## Decision

### Where the rule lives

- **Our own authorization engine**, in the `sharing` bounded context of the **family** service. No
  external engine (OpenFGA, SpiceDB…).
- The family service holds two bounded contexts, separate in the source code
  ([Rust architecture](../../.claude/rules/rust-architecture.md)):

| Context | Owns |
| --- | --- |
| `families` | families, persons, memberships |
| `sharing` | admins, shares, exclusions, the engine |

- `sharing` reads memberships through a trait that `families` exposes: no network call, no copy.
- A family is an item like any other: its admins live in `sharing`, automatically shared with its
  members.

### The rule

```
visible(P, I) =  P ∈ admins(I)
               ∨ ∃ S ∈ shares(I) : P ∈ guests(S)
                                 ∨ (P ∈ members(family(S)) ∧ P ∉ excluded(S))
manage(P, I)  =  P ∈ admins(I)
```

A share is a record of its own: an exclusion cuts only its own share. A member excluded from the
share with the in-laws still sees the item if it is also shared with their household.

### The API of the family service

| Call | Answers | Used for |
| --- | --- | --- |
| `authorized_ids(P, view, type)` | ids of every item of that type P can see | every list, the RAG |
| `check(P, view\|manage, ids)` | yes / no per item | opening one item, every write |
| `register(id, type, creator)` | the creator becomes admin | creating an item |
| `unregister(id)` | — | deleting an item |

### In each service

```sql
SELECT l.id, l.name
FROM list l
WHERE l.id = ANY($1)          -- authorized_ids(P, view, list)
ORDER BY l.updated_at DESC
LIMIT 20;
```

- **Read**: ask `authorized_ids`, then filter on them in the query.
- **Write**: `check` first, with the permission the action needs (`manage` to change admins or
  shares).
- **Create**: generate the id, `register` it, then write the content. Registration is idempotent by
  id; a registration whose content write failed is removed by a periodic sweep.
- **Delete**: delete the content, then `unregister`.
- **Deny by default**: if the family service is down or too slow, answer nothing.
- **No cache**: removing a share or leaving a family (B13, B14) applies on the next request.

## Alternatives rejected

| Alternative | Why not now |
| --- | --- |
| Rule rewritten in each service | six copies of B1–B14 with no shared code: they drift |
| Hybrid: grants copied into each service through a message bus, read with a join | too complex for now: bus, outboxes, versions, eventual consistency |
| Filtering after reading | paging breaks, data leaks into memory |

## Consequences

- The family service is on every request: health and latency watched from day one; it is stateless
  and scales horizontally.
- The id list grows with what P can see: hundreds of ids at family scale, cheap for Postgres. Photos
  stay small because the shared item is the album.
- If one item type grows past a few thousand ids per person, that type alone may move to the hybrid
  design; `authorized_ids` stays the same for the others.
- Every service needs a behavior test showing that a stranger gets a 404.
