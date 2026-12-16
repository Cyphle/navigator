#!/usr/bin/env bash
# Local smoke test of the infra chunk (needs Docker). Starts the infra, checks it, stops it.
set -euo pipefail
cd "$(dirname "$0")"

pg_port="${NAVIGATOR_POSTGRES_PORT:-5432}"
kc_port="${NAVIGATOR_KEYCLOAK_PORT:-8180}"
passed=0
# Fallback on failure only: drop the marker table best-effort, then stop the infra.
cleanup() {
  [ "$passed" = "1" ] && return 0
  psql_q 'drop table if exists smoke_marker' >/dev/null 2>&1 || true
  mise run infra:down >/dev/null 2>&1 || true
}
trap cleanup EXIT

fail() { echo "FAIL: $*" >&2; exit 1; }

psql_q() { docker compose exec -T postgres psql -U navigator -d navigator -tAc "$1"; }

# Tasks must work from the repo root, from infra/ and from infra/local/ (this script runs from
# infra/local/); each later run also proves idempotence: a second up succeeds.
(cd ../.. && mise run infra:up)
(cd .. && mise run infra:up)
mise run infra:up

out=$(psql_q 'select 1' || true)
[ "$out" = "1" ] || fail "postgres select 1 returned '$out'"
echo "ok: postgres answers select 1 inside the container"
(exec 3<>"/dev/tcp/127.0.0.1/${pg_port}") 2>/dev/null || fail "postgres does not accept TCP on 127.0.0.1:${pg_port}"
echo "ok: postgres accepts TCP on host 127.0.0.1:${pg_port}"

code=$(curl -s -o /dev/null -w '%{http_code}' "http://127.0.0.1:${kc_port}/realms/master" || true)
[ "$code" = "200" ] || fail "keycloak /realms/master returned $code"
echo "ok: keycloak answers 200 on host 127.0.0.1:${kc_port}/realms/master"

tasks=$(mise tasks)
for t in infra:up infra:down infra:reset infra:test; do
  grep -Eq "^$t +[^ ]" <<<"$tasks" || fail "mise tasks does not list $t with a description"
done
echo "ok: mise tasks lists infra:up, infra:down, infra:reset, infra:test with descriptions"

marker="marker-$$-$(date +%s)"
psql_q 'create table if not exists smoke_marker(v text)' >/dev/null
psql_q "insert into smoke_marker values ('$marker')" >/dev/null

mise run infra:down
left=$(docker ps -q --filter label=com.docker.compose.project=navigator)
[ -z "$left" ] || fail "containers of project navigator still running"
docker volume ls -q --filter name=navigator_postgres-data | grep -qx navigator_postgres-data \
  || fail "data volume was not kept by infra:down"
echo "ok: down leaves no running container and keeps the volume"

mise run infra:up
back=$(psql_q "select v from smoke_marker where v = '$marker'")
[ "$back" = "$marker" ] || fail "data written before down is missing after up"
echo "ok: data written before down is still there after up"
psql_q 'drop table smoke_marker' >/dev/null
mise run infra:down # a failure here fails the test
passed=1
echo "PASS"
