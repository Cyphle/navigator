# ADR-1 — Identifiers are ULIDs

> How every item is identified, in every chunk. Read it before creating a table, an entity or an
> API resource.

**Status**: accepted

## Context

- Items must be sortable by creation without an extra column.
- An identifier must not depend on one database: services own their data, and items may move or be
  created before they are stored.

## Decision

- **Every item's identifier is a ULID**: sortable by creation time, unique without coordination.
- **The application generates it**, before the insert. The database never does.
- **Never a database auto-increment** (`serial`, `identity`, sequence) as an identifier.
- **Storage: the database's native 128-bit type** (`uuid` in PostgreSQL), the most efficient: 16
  bytes, compact index. Never `text`.
- **Outside the database** (API, messages, logs): the canonical 26-character ULID string.

## Consequences

- Each chunk converts between the ULID string and the 128-bit storage type at its repository layer.
- Inserts arrive in near time order: the primary key index stays compact.
- A ULID reveals its creation time: acceptable for Navigator's items.
