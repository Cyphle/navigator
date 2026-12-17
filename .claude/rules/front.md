---
paths:
  - "front/**"
---

# Front code style

Applies to the `front` chunk (TypeScript, React). ESLint (`front/eslint.config.js`) enforces these
rules: `mise run front:check` fails on a violation.

## Functions

- **Arrow functions** wherever possible, never `function`: components, helpers, callbacks.
  `export const HomePage = () => { … }`.

## Tests

- **Every test is inside a `describe`**, never at the top level of the file.
- **A blank line between tests.**
- **A test body is a `{ }` block**, never an expression-bodied arrow:
  `it("…", () => { expect(…); })`.

Test levels and doses: `.claude/rules/testing.md`.
