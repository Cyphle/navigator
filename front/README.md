# front

The web front of Navigator: React, TypeScript, Vite, Tailwind v4, shadcn/ui, TanStack Router and
Query, Vitest, ESLint, Prettier. Package manager: pnpm. Node and pnpm are pinned in `mise.toml`
(and `packageManager` in `package.json`).

## Setup

```
mise trust front/mise.toml   # once
mise run front:install
```

## Tasks

Run from anywhere in the repo.

| Task            | What                                   |
| --------------- | -------------------------------------- |
| `front:install` | install dependencies (frozen lockfile) |
| `front:run`     | dev server on http://127.0.0.1:5173    |
| `front:check`   | `tsc --noEmit`, ESLint, Prettier check |
| `front:test`    | Vitest (jsdom, Testing Library)        |

Scripts live in `mise-tasks/front/`.

## Dev proxy

The front only calls `/api/...`. In dev, Vite proxies `/api` to the gateway and strips the prefix
(`/api/hello` reaches the gateway as `/hello`), so there is no CORS in dev.

| Env var       | Default                 | Role                      |
| ------------- | ----------------------- | ------------------------- |
| `GATEWAY_URL` | `http://127.0.0.1:8080` | gateway the proxy targets |

## Notes

- `@/` is the alias of `src/`. shadcn components go to `src/components/ui/` (`components.json`)
  and follow the same lint rules as the rest (style: `.claude/rules/front.md`).
- TypeScript is pinned to 6.x: typescript-eslint does not support TypeScript 7 yet.
- pnpm is pinned to 11.x through the mise `npm:` backend: pnpm 12 via aqua fails its sigstore check in this environment.
