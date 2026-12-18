# gateway

> The gateway chunk: read it to run or configure the gateway.

The only public entry point of Navigator: it reaches navigator only (see ADR-2 and ADR-3 in
`docs/adr/`). Rust (actix-web). It answers the Kubernetes probes `GET /liveness` and
`GET /readiness` itself (200, empty body, whatever navigator's state: readiness checks no
dependency for now); any other request is forwarded to navigator unchanged (method, path, query,
body; status and body of the answer), with `awc`.

## Forwarding

- Target URL = `navigator.url` + path + query, never built from `Host`.
- To navigator, dropped: hop-by-hop headers (plus `Host` and `Content-Length`, set by the
  gateway's HTTP client, and `Expect`, since the body is buffered), any header named in the
  request's `Connection` value, `Cookie`, `Authorization`, `Forwarded`, `X-Forwarded-*`.
- Redirects: navigator's 3xx are passed through to the client, never followed.
- To the client, dropped: hop-by-hop headers (same set) and `Set-Cookie`.
- Bodies cross as raw bytes, never encoded or decoded (`Content-Encoding` included); the gateway
  adds no `Accept-Encoding`.
- Navigator unreachable: 502; timeout: 504; generic body. The timeout covers connecting and the
  wait for navigator's response headers; once they arrive, the streamed body is not bounded.
- Answers are streamed, so they are sent chunked: navigator's `Content-Length` is not re-emitted.

## Run

- Port **8080**.
- Toolchain pinned in `mise.toml`; once, from `gateway/`: `mise trust`.
- Tasks, from anywhere in the repo:

| Task | What |
| --- | --- |
| `mise run gateway:install` | fetch the toolchain and the dependencies |
| `mise run gateway:check` | `cargo fmt --check` and `cargo clippy --all-targets -- -D warnings` |
| `mise run gateway:test` | run the tests; the integration tests start a WireMock container as navigator's stub, so Docker must be running |
| `mise run gateway:run` | start the gateway with the `local` profile on `127.0.0.1:8080` |

## Configuration

- The binary reads `config/` from the working directory: it starts from `gateway/` (the `run` task
  does it).
- `config/config.yml`: prod profile, read when `APP_PROFILE` is unset. It has no
  `navigator.url`, so prod does not start without it; how prod gets it is decided with the
  deployment.
- `config/config-<profile>.yml`: read on top of `config.yml` when `APP_PROFILE=<profile>`.
  `config-local.yml` binds `127.0.0.1` and targets navigator at `http://127.0.0.1:8081`.

| Key | Meaning |
| --- | --- |
| `server.host`, `server.port` | bind address |
| `server.body_limit_bytes` | maximum request body size |
| `navigator.url` | base URL of navigator |
| `navigator.upstream_timeout_seconds` | timeout of a call to navigator |

The body limit applies to request bodies, as sent on the wire (413 above it). The timeout applies
to connecting to navigator and to its response headers, not to the streamed body.
