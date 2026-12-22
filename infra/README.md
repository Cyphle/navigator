# infra

> The shared infrastructure: local (Postgres and Keycloak in containers, below) and cloud
> (Scaleway, see [cloud/README.md](cloud/README.md)). Read it to start the local infra or to find
> its ports, credentials and URLs. Architecture: ADR-2 (`docs/adr/`).

## Prerequisites

- [mise](https://mise.jdx.dev): on a fresh clone run `mise trust` at the repo root first (then
  `mise install` in each chunk folder that pins tools: the root pins no toolchain and does not
  load chunk configs).
- Docker with the Compose plugin, daemon running (Docker Desktop, OrbStack, colima...).

## Tasks

Run from the repo root or from inside `infra/` or `infra/local/`, same names. The local infra
lives in `infra/local/`. Do not run them from `infra/cloud` or `infra/local-to-cloud`: they would
inherit the cloud key. Exception: `infra:cloud:check` runs from anywhere, it drops the credentials
itself.

`mise tasks` lists them.

| Task | Does |
| --- | --- |
| `mise run infra:up` | starts Postgres and Keycloak, returns once both are healthy; safe to rerun |
| `mise run infra:down` | stops and removes the containers, keeps the data volumes |
| `mise run infra:reset` | same as down, and removes the data volumes |
| `mise run infra:cloud:check` | static checks of the cloud Terraform leaves (see [cloud/README.md](cloud/README.md)) |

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
- Tasks are mise file tasks: the scripts in `local/mise-tasks/infra/` (`up.sh`, `down.sh`,
  `reset.sh`; the cloud check is in `cloud/mise-tasks/`), described by their `#MISE description=`
  header; the folder gives the `infra:` prefix and mise drops the `.sh`. The root `mise.toml`
  points at `local/mise-tasks` and `cloud/mise-tasks` (`task_config.includes`), so the tasks are
  found from any folder of the repo. The local scripts move to `local/` themselves to find
  `docker-compose.yml`; the cloud check moves to `cloud/`. A chunk moved to its own repo needs its own `mise.toml`.
- Convention for every chunk: task scripts live in `<chunk>/mise-tasks/<chunk>/` (so the `<chunk>:`
  prefix works, like `infra/local/mise-tasks/infra/`). A task started from the root does not get
  the chunk's pinned tools: the script cds into its chunk and runs tools with
  `mise exec -- <tool>`. (The cloud check uses `mise which <tool>` and runs the binary instead, and
  unsets every `SCW_*`/`AWS_*` variable, so that the `.env` credentials never reach it.)
