#!/usr/bin/env bash
#MISE description="Run the front unit tests (Vitest)"
set -euo pipefail
cd "$(dirname "$0")/../.."  # front/
mise exec -- pnpm exec vitest run
