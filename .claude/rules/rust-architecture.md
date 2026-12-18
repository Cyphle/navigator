---
paths:
  - "**/*.rs"
  - "**/Cargo.toml"
---

# Architecture of a Rust chunk

Applies to every chunk written in Rust. A chunk with a business domain (a microservice, for
example) is hexagonal, split into bounded contexts (DDD). A chunk in another technology (Python…)
will get its own rule, written along with it.

**No domain, no hexagon.** The hexagonal architecture serves DDD: a purely technical chunk or module
(the gateway, for example) has no business domain, so it has no bounded contexts, no layers and no
traits for indirection. It is cut into flat modules by technical concern, as simple as possible. The
sections on configuration, code rules and naming still apply.

```
<chunk>/
├── config/                      # YAML configuration
│   ├── config.yml               # default profile: "prod"
│   └── config-<profile>.yml     # overrides config.yml when another profile is active
├── migrations/                  # SQL database migration files
└── src/
    ├── main.rs                  # application entry point
    ├── config/                  # Rust only: actix, database connections, reading config files,
    │                            # security config… May expose functions that provide objects
    │                            # (e.g. the connection pool)
    ├── boundedcontexts/
    │   ├── sharedkernel/        # shared structures and functions, very generic ones only
    │   └── <context>/
    │       ├── domain/          # business structures and functions, traits (ports). No infra import
    │       ├── usecases/        # one file per use case: the domain ↔ infra orchestration
    │       ├── infra/           # side effects: HTTP, messaging, database…
    │       │   ├── repositories/  # database access + stored structures (`…Entity`)
    │       │   └── http/          # endpoints + DTOs (`…View` for what goes to the client)
    │       └── config/          # context-specific config, if needed
    ├── security/                # middlewares (token checker), endpoints (info),
    │                            # helpers (token introspection). Its config is in src/config/
    ├── technical/               # observability, technical endpoints (/liveness, /readiness…).
    │                            # Its config is in src/config/
    └── testing/                 # test helpers: fixtures, test object factories…
```

## Configuration

- Without a profile, we are in **prod**: only `config/config.yml` is read.
- With a profile `<profile>`, `config/config-<profile>.yml` is read **on top of** `config.yml`.
- We load a **configuration**, never "settings": the loaded struct is `Config` (nested ones
  `<Part>Config`), the variable holding it `config`. The `config` crate's own `Config` is imported
  under another name (e.g. `ConfigSource`).

## Bounded contexts

- Each business context has its folder under `src/boundedcontexts/`.
- **Two contexts only communicate through traits**, never by direct import. **The callee exposes its
  contract**: it declares the trait, the caller depends on it.
- The **shared kernel** (`boundedcontexts/sharedkernel/`) only contains very generic things
  (`ulid_parser`, `ulid_generator`). A business concept has no place there.

## The layers of a context

- **`domain/`** — the business structures and the business functions that apply to them. **No
  import from the infrastructure.** When the domain needs a side effect (storage, external call), it
  **declares the trait**; the infra implements it.
- **`infra/`** — everything that has a side effect: HTTP calls and endpoints, messaging, database
  access…
  - **`repositories/`** — database access and stored structures. Struct suffixed **`Entity`**, file
    suffixed **`_entity`** (`CalendarEntity` in `calendar_entity.rs`). The table itself does not take
    the suffix.
  - **`http/`** — the endpoints and their DTOs. What is sent to the client is suffixed **`View`**,
    its file **`_view`** (`CalendarView` in `calendar_view.rs`).
- **`usecases/`** — **one file per use case**. A use case orchestrates the domain and the infra; it
  does **not** carry the business intelligence. This is where mappings from one layer to another are
  called (http ↔ domain ↔ repository). **Very few, if any, data structures of its own in this
  layer.**
  - File name: **verb + explicit object + `_use_case`** — `create_user_account_use_case.rs`.
- **`config/`** — only if the context has a configuration of its own.

## Tests

- `src/testing/` is visible to unit tests **and** to the integration tests in `tests/`: so it is not
  restricted to `#[cfg(test)]`.

## Code rules

- **One `mod` file per folder**, imported where needed: each folder is an exportable package.
- **As functional as possible**, but with **encapsulation**: the visibility of structures and
  functions is set as tight as possible (`pub(crate)`, `pub(super)`, private), so that nothing leaks.
- **More, shorter files**, rather than big files.
- **Very functional naming**: a name says what the thing does or is in the business, not the
  technical layer it belongs to.
