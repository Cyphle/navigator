#!/usr/bin/env bash
# Local smoke test of the infra chunk (needs Docker). Starts the infra, checks it, stops it.
set -euo pipefail
cd "$(dirname "$0")"

pg_port="${NAVIGATOR_POSTGRES_PORT:-5432}"
kc_port="${NAVIGATOR_KEYCLOAK_PORT:-8180}"
trap 'mise run infra:down >/dev/null 2>&1 || true' EXIT

fail() { echo "FAIL: $*" >&2; exit 1; }

mise run infra:up
mise run infra:up # idempotent: a second run succeeds

out=$(docker compose exec -T postgres psql -U navigator -d navigator -tAc 'select 1')
[ "$out" = "1" ] || fail "postgres select 1 returned '$out'"
echo "ok: postgres answers select 1 (port $pg_port)"

code=$(curl -s -o /dev/null -w '%{http_code}' "http://127.0.0.1:${kc_port}/realms/master")
[ "$code" = "200" ] || fail "keycloak /realms/master returned $code"
echo "ok: keycloak answers 200 on /realms/master (port $kc_port)"

tasks=$(mise tasks)
for t in infra:up infra:down infra:reset; do
  echo "$tasks" | grep -q "^$t " || fail "mise tasks does not list $t"
done
echo "ok: mise tasks lists infra:up, infra:down, infra:reset"

mise run infra:down
left=$(docker ps -q --filter label=com.docker.compose.project=navigator)
[ -z "$left" ] || fail "containers of project navigator still running"
docker volume ls -q --filter label=com.docker.compose.project=navigator | grep -q . \
  || fail "data volume was not kept by infra:down"
echo "ok: down leaves no running container and keeps the volume"
echo "PASS"
