# Navigator

**The assistant that helps you navigate your life.** Navigator helps manage your calendar, your
groceries, your todo lists and much more, for yourself as well as for your family or families.

## The chunks

The repo is a **collection of independent chunks**: each has its own dependencies, config and
tooling, and **no code is shared** between them. A chunk must be able to move to a separate repo by
a simple copy-paste.

Architecture: [ADR-2](docs/adr/adr-2-system-architecture.md) (chunks, flow, data, technologies);
authorization: [ADR-3](docs/adr/adr-3-authorization.md). The broad strokes:

| Building block | Role |
|---|---|
| web front | web application (TypeScript, React) |
| website | marketing site |
| gateway | the only public entry point; sessions and authentication; reaches navigator only |
| Keycloak | identity provider |
| navigator | the application core (orchestrator), stateless: every feature goes through it |
| services | the back end, split by bounded context; each exposes one HTTP API to navigator |
| family | the service of families, persons and sharing: answers who can see which item |
| infra | the shared infrastructure |

Tech: Rust (actix-web) for the gateway, navigator and services; documents is decided by a technical
study.

## Steering

- **Language**: English everywhere — conversations, docs, code, commits, tickets.
- **Commands**: `mise run <chunk>:<action>` (`mise tasks` for the list). No task spans two chunks,
  except `infra:*`, which starts the local infra shared by all.
- **Tickets**: in Linear, Navigator team (`NAV`), Navigator project. No file in the repo cites a
  ticket.
- **Workflows**: discover a domain, a topic or an epic → skill `discovery`; implement a ticket →
  skill `implementation`. Roles and prohibitions: `.claude/rules/workflow.md`.
- **Docs**: [`docs/README.md`](docs/README.md), the index of the docs.
- **Detailed rules**: `.claude/rules/`.
