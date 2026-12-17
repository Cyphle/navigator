# gateway

The only public entry point of Navigator: it reaches navigator only (see ADR-2 and ADR-3 in
`docs/adr/`). Rust (actix-web). This chunk is the skeleton: configuration and tasks; the forwarding
comes next.

## Run

- Port **8080**.
- Toolchain pinned in `mise.toml`; once, from `gateway/`: `mise trust`.
- Tasks, from anywhere in the repo:

| Task | What |
| --- | --- |
| `mise run gateway:install` | fetch the toolchain and the dependencies |
| `mise run gateway:check` | `cargo fmt --check` and `cargo clippy --all-targets -- -D warnings` |
| `mise run gateway:test` | run the tests |
| `mise run gateway:run` | start the gateway with the `local` profile on `127.0.0.1:8080` |

## Configuration

- The binary reads `config/` from the working directory: it starts from `gateway/` (the `run` task
  does it).
- `config/config.yml`: prod profile, read when `APP_PROFILE` is unset. Minimal: the prod values
  (navigator URL, bind address) come with the deployment, so prod does not start without
  `navigator.url`. How prod gets `navigator.url` is decided with the deployment.
- `config/config-<profile>.yml`: read on top of `config.yml` when `APP_PROFILE=<profile>`.
  `config-local.yml` binds `127.0.0.1` and targets navigator at `http://127.0.0.1:8081`.

| Key | Meaning |
| --- | --- |
| `server.host`, `server.port` | bind address |
| `server.body_limit_bytes` | maximum request body size |
| `navigator.url` | base URL of navigator |
| `navigator.upstream_timeout_seconds` | timeout of a call to navigator |

The body limit and the timeout are loaded but not used yet.
