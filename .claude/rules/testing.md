---
paths:
  - "**/*.rs"
  - "**/*.{ts,tsx,js,jsx,vue,svelte}"
  - "**/*.py"
---

# Tests — four levels

Each level has its role and its dose. We do not re-test at one level what another already covers.

## Unit tests

- **One test per function.**
- Exception: a **piece of complex algorithm** (a calculation, for example) may have several tests.
- **No unit test** for mappers, getters and setters.

## Integration tests

- They test the **connections to side effects**: for example the database access functions that
  contain SQL.
- They are slow tests, so we do not cover every case: **2 tests max per function**.
- **Prefer a testcontainer** for the side effect: the database, the cloud services (localstack).
  If it is not possible, discuss it with the human before writing anything else.
- Only the gateway stubs another service (navigator), with a **WireMock** container.

## Domain tests

- They go through **a business use case as a black box**.
- They are the **acceptance tests**: they cover **all business cases and business edge cases**.

## Behavior tests

- They go through **the whole stack**: the API layer, and the database in a testcontainer
  (localstack for cloud services).
- **Few of them**: only the **happy path**.
- They are slow tests. For now, they run locally with all the others; the integration pipeline is
  yet to be defined.

## Front

- In the web front, tests are **mostly unit tests**.
- An **integration test** may play a journey in a real browser (Playwright). It is only written if
  the scenario makes sense, after discussion with the human.

## Location in a Rust chunk

- **Unit**: in the tested file, in `#[cfg(test)] mod tests`.
- **Integration**: `tests/integration/`.
- **Domain**: `tests/domain/`.
- **Behavior**: `tests/behavior/`.
