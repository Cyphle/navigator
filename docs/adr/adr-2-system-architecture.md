# ADR-2 — System architecture

> The chunks of Navigator, who calls whom, who owns which data, and in which technology. Read it
> before creating a chunk, an API or a table, or before calling another chunk.

**Status**: accepted

## Context

- Navigator helps a family run its life: families and sharing, lists, documents, budget, calendar,
  photos, and an assistant over all of them.
- Chunks share no code and deploy independently.
- The application core must scale horizontally without a distributed cache.
- Costs stay low: no infrastructure that the current scale does not need.

## Decision

### Flow

```
web front ──cookie──▶ gateway ──P's token──▶ navigator ──P's token──▶ services
                         │                                              │
                     Keycloak                              family (sharing context): authorized ids
```

- **The gateway is the only public entry and only reaches navigator.** No route from the gateway to
  any other service.
- **Navigator is the application core** (the orchestrator): every feature goes through it, screens
  and assistant alike.
- **Navigator is stateless**: any instance serves any request. Sessions live in the gateway, which
  is why it exists.
- **Every call carries P's access token** (from Keycloak). Navigator never calls a service without
  it and holds no rights of its own on user data.

### Chunks

| Chunk | Technology | Role | Owns |
| --- | --- | --- | --- |
| web front | TypeScript, React, Vite, Vitest, Tailwind, shadcn/ui, TanStack Router, TanStack Query | screens and conversation | nothing |
| website | — | marketing site | — |
| gateway | Rust, actix-web | login with Keycloak, cookie session ↔ tokens, forwards to navigator | sessions |
| Keycloak | Keycloak | accounts and login | accounts |
| navigator | Rust, actix-web | the application: its API, features that span services, the assistant | conversations |
| family | Rust, actix-web | bounded contexts `families` and `sharing` (see [ADR-3](adr-3-authorization.md)) | families, persons, memberships, admins, shares |
| lists, budget, calendar, photos | Rust, actix-web | theme content | their content |
| documents | decided by a technical study | files, categories, extracted data, questions (RAG) | metadata, chunks, embeddings |
| infra | — | shared local and cloud infrastructure | — |

- **Services are split by bounded context, never by technology.** Documents is one service: storage
  and questions together.
- **Persons are not accounts.** A person has a first name, last name, email and username, and may
  have no account. The family service links a person to a Keycloak account.
- **Finding a person**: exact username or email only. No search by name across Navigator.

### APIs

- **Each service exposes one HTTP API.** Navigator calls it for screens and declares the same
  operations as the assistant's tools. Services expose no MCP.
- The assistant and a screen go through the same use case and the same checks: the assistant can
  never see more than the user it acts for.
- The LLM provider is not chosen. In Rust, the assistant calls the provider's HTTP API directly
  (Anthropic, for example, has no official Rust SDK).

### Data

- **One Postgres server, one schema and one database role per module.** A role has rights on its
  own schema only: the database refuses a read of another module's data.
- **No foreign key and no join across schemas.** Data crosses modules only through APIs; ids from
  another module are plain values ([ADR-1](adr-1-ulid-identifiers.md)).
- Files (documents, photos): one S3-compatible bucket, one prefix per module, credentials limited
  to that prefix.
- A message bus, when one is needed: an external managed service, lightweight and cheap. Not needed
  yet.

## Consequences

- Navigator composes; business rules stay in the services. It must not grow into a monolith.
- The gateway holds state (sessions): it scales with sessions in its own schema, or sticky sessions.
- A module that outgrows the shared Postgres server moves to its own database with a dump of its
  schema and a new connection string.
- A denied or unknown item answers 404, never 403: nobody learns that it exists.
