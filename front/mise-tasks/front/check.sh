#!/usr/bin/env bash
#MISE description="Front checks: type check, ESLint, Prettier"
set -euo pipefail
cd "$(dirname "$0")/../.."  # front/
mise exec -- pnpm exec tsc --noEmit
mise exec -- pnpm exec eslint .
mise exec -- pnpm exec prettier --check .
