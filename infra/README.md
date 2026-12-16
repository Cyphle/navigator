# infra

> The shared local infrastructure: Postgres and Keycloak in containers. Read it to start the
> infra or to find its ports, credentials and URLs. Architecture: ADR-2 (`docs/adr/`).

## Prerequisites

- [mise](https://mise.jdx.dev): on a fresh clone run `mise trust` at the repo root first (then
  `mise install` if a chunk pins tools; the root pins no toolchain).
- Docker with the Compose plugin, daemon running (Docker Desktop, OrbStack, colima...).

## Tasks

Run from the repo root or from inside `infra/` or `infra/local/`, same names. The local infra
lives in `infra/local/`.

| Task | Does |
| --- | --- |
| `mise run infra:up` | starts Postgres and Keycloak, returns once both are healthy; safe to rerun |
| `mise run infra:down` | stops and removes the containers, keeps the data volumes |
| `mise run infra:reset` | same as down, and removes the data volumes |
| `mise run infra:test` | local smoke test (needs Docker): up, checks, data kept across down/up; **always ends with the infra stopped** (`infra:down`), even if it was running before |

## Services

Ports are bound to `127.0.0.1` only. Images are pinned to exact tags in `local/docker-compose.yml`.

| Service | Image | Default port | Env override | URL |
| --- | --- | --- | --- | --- |
| Postgres | `postgres` 17 | 5432 | `NAVIGATOR_POSTGRES_PORT` | `postgresql://navigator:navigator@127.0.0.1:5432/navigator` |
| Keycloak | `keycloak` 26 | 8180 | `NAVIGATOR_KEYCLOAK_PORT` | http://127.0.0.1:8180 (`/realms/master`) |

## Credentials

**Local development only**: throwaway values, never to be used elsewhere.

| Service | User | Password |
| --- | --- | --- |
| Postgres | `navigator` | `navigator` |
| Keycloak admin console | `admin` | `admin` |

## Notes

- Compose project name: `navigator`; Postgres data lives in the named volume `postgres-data`.
- Keycloak runs `start-dev` on its embedded H2 database: its data is lost when the container is
  removed. No realm is imported yet.
- Tasks are declared in `local/tasks.toml` and run the `local/*.sh` scripts; the root `mise.toml`
  loads that file. Task paths in it are relative to the repo root, because mise runs included
  tasks from the folder of the root `mise.toml`. A chunk moved to its own repo needs its own `mise.toml`.
