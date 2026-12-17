#!/usr/bin/env bash
#MISE description="Start the front dev server on http://localhost:5173 (proxy /api to the gateway)"
set -euo pipefail
cd "$(dirname "$0")/../.."  # front/
mise exec -- pnpm exec vite
