# navigator

> The application core (Rust, actix-web), stateless. Read it to run or check the chunk. Architecture:
> ADR-2 (`docs/adr/`); layout: `.claude/rules/rust-architecture.md`.

## Prerequisites

[mise](https://mise.jdx.dev): `mise trust` at the repo root and in `navigator/`, then
`mise run navigator:install` (pins Rust in `mise.toml`).

## Tasks

From the repo root (or any folder inside it).

| Task | What |
| --- | --- |
| `mise run navigator:install` | install the pinned toolchain |
| `mise run navigator:check` | `cargo fmt --check` and `cargo clippy --all-targets -- -D warnings` |
| `mise run navigator:test` | `cargo test` |
| `mise run navigator:run` | start the server with profile `local` on `127.0.0.1:8081` |

## Configuration

- Profile: env var `APP_PROFILE`. Unset = prod: only `config/config.yml` is read.
- `APP_PROFILE=local`: `config/config-local.yml` on top of `config.yml` (binds `127.0.0.1`).
- `config/config.yml` is minimal: the prod values come with the deployment.
- The binary reads `config/` from the working directory: it starts from `navigator/` (the `run` task does it). A runtime config path comes with the deployment.

## Endpoints

| Endpoint | Answer |
| --- | --- |
| `GET /hello` | 200, JSON `{"message": "..."}` (`src/technical/`) |
