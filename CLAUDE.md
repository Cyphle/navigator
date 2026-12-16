# Navigator

**The assistant that helps you navigate your life.** Navigator helps manage your calendar, your
groceries, your todo lists and much more, for yourself as well as for your family or families.

## The chunks

The repo is a **collection of independent chunks**: each has its own dependencies, config and
tooling, and **no code is shared** between them. A chunk must be able to move to a separate repo by
a simple copy-paste.

The architecture is not settled yet (an architecture ticket will decide it). The broad strokes:

| Building block | Role |
|---|---|
| web front | web application |
| website | marketing site |
| gateway | the only public entry point; sessions and authentication |
| Keycloak | identity provider |
| microservices | the back end, split into services that expose APIs / MCP to the orchestrator |
| orchestrator | the core of Navigator: calls the microservices' functions |
| infra | the shared infrastructure |

Tech: Rust for part of the services, other technologies where they fit best (Python for a RAG, for
example).

## Steering

- **Language**: English everywhere — conversations, docs, code, commits, tickets.
- **Commands**: `mise run <chunk>:<action>` (`mise tasks` for the list). No task spans two chunks,
  except `infra:*`, which starts the local infra shared by all.
- **Tickets**: in Linear, Navigator team (`NAV`), Navigator project. No file in the repo cites a
  ticket.
- **Workflow**: a topic → skill `framing`; a theme, an epic or a framed topic → tickets with `theme`;
  one ticket → `ticket`.
  Roles and prohibitions: `.claude/rules/workflow.md`.
- **Docs**: [`docs/README.md`](docs/README.md), the index of the docs.
- **Detailed rules**: `.claude/rules/`.
