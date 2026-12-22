#!/usr/bin/env bash
#MISE description="Static checks of every Terraform leaf under infra/cloud (no credentials)"
set -euo pipefail
cd "$(dirname "$0")/../../.."  # infra/cloud
cloud=$PWD
infra=$(cd .. && pwd)

# mise gives a task the environment of the folder it was started from (it may load ../.env):
# drop every credential variable, so none reaches the tools wherever the task is started.
while IFS= read -r var; do unset "$var"; done < <(compgen -e | grep -E '^(SCW_|AWS_)' || true)

# Pinned tools of infra/cloud/mise.toml. Resolved to their paths, then run directly: the tools
# never get the environment mise would load from ../.env, so no credential reaches them.
which_tool() {
  mise which "$1" 2>/dev/null || {
    echo "FAIL: $1 is not installed: run 'mise install' in infra/cloud, then retry." >&2
    exit 1
  }
}
terraform=$(which_tool terraform)
tflint=$(which_tool tflint)
shellcheck=$(which_tool shellcheck)

data_dir=$(mktemp -d)  # parent of the per-leaf TF_DATA_DIR: nothing is written in the tree
trap 'rm -rf "$data_dir"' EXIT
export TF_IN_AUTOMATION=1

failures=0
fail() { echo "FAIL: $*" >&2; failures=$((failures + 1)); }

# Leaves: folders holding *.tf, .terraform/ excluded.
leaves=()
while IFS= read -r dir; do leaves+=("${dir#./}"); done < <(
  find . -name .terraform -prune -o -name '*.tf' -print | sed 's|/[^/]*$||' | sort -u
)
if [ "${#leaves[@]}" -eq 0 ]; then
  echo "FAIL: no Terraform leaf found under infra/cloud: a check that checks nothing is not green." >&2
  exit 1
fi

pinned='"=? ?[0-9]+\.[0-9]+\.[0-9]+"'  # exact version, optionally with a leading "="

for leaf in "${leaves[@]}"; do
  echo "== $leaf"
  tf=("$leaf"/*.tf)
  export TF_DATA_DIR="$data_dir/$leaf"  # one data dir per leaf

  "$terraform" -chdir="$leaf" fmt -check -diff || fail "$leaf: terraform fmt"
  if "$terraform" -chdir="$leaf" init -backend=false -lockfile=readonly -input=false -no-color >/dev/null; then
    "$terraform" -chdir="$leaf" validate -no-color || fail "$leaf: terraform validate"
  else
    fail "$leaf: terraform init -backend=false"
  fi
  "$tflint" --config="$cloud/.tflint.hcl" --chdir="$leaf" || fail "$leaf: tflint"

  # Pins: terraform and every provider, exact.
  grep -Eq '^[[:space:]]*required_version[[:space:]]*=' "${tf[@]}" || fail "$leaf: no required_version"
  # Versions in required_providers blocks (a resource attribute named version is not a pin).
  versions=$(awk '
    /required_providers[[:space:]]*\{/ { inrp = 1; depth = 0 }
    inrp { print; n = gsub(/\{/, "{"); m = gsub(/\}/, "}"); depth += n - m; if (depth <= 0) inrp = 0 }
  ' "${tf[@]}" | grep -E '^[[:space:]]*version[[:space:]]*=' || true)
  [ -n "$versions" ] || fail "$leaf: no provider version"
  while IFS= read -r line; do
    [[ $line =~ =[[:space:]]*$pinned ]] || fail "$leaf: version not pinned exactly: $line"
  done < <({ grep -hE '^[[:space:]]*required_version[[:space:]]*=' "${tf[@]}" || true; echo "$versions"; })

  # Backend: bucket and key (the leaf path plus .tfstate), read in the backend "s3" block only.
  backend=$(awk '
    /backend[[:space:]]+"s3"[[:space:]]*\{/ { inb = 1; depth = 0 }
    inb { print; depth += gsub(/\{/, "{") - gsub(/\}/, "}"); if (depth <= 0) inb = 0 }
  ' "${tf[@]}")
  attr() { sed -nE "s/^[[:space:]]*$1[[:space:]]*=[[:space:]]*\"([^\"]*)\".*/\1/p" <<<"$backend"; }
  [ "$(attr bucket)" = "navigator-tf-state" ] || fail "$leaf: backend bucket is not navigator-tf-state"
  [ "$(attr key)" = "$leaf.tfstate" ] || fail "$leaf: backend key is not $leaf.tfstate"

  # Lock file: present and tracked.
  if [ ! -f "$leaf/.terraform.lock.hcl" ]; then
    fail "$leaf: no .terraform.lock.hcl"
  else
    git ls-files --error-unmatch "$leaf/.terraform.lock.hcl" >/dev/null 2>&1 \
      || fail "$leaf: .terraform.lock.hcl not tracked by git"
  fi
done

# Repo-wide, under infra/ only.
echo "== infra/"
sh_files=()
while IFS= read -r f; do sh_files+=("$f"); done < <(find "$infra" -name '*.sh' -not -path '*/.terraform/*')
if [ "${#sh_files[@]}" -gt 0 ]; then
  "$shellcheck" "${sh_files[@]}" || fail "shellcheck"
fi

bad=$(git ls-files -- "$infra" | grep -E '(^|/)(\.env|[^/]*\.tfstate[^/]*|\.terraform)(/|$)' || true)
[ -z "$bad" ] || fail "tracked file that must not be: $bad"

if domain=$(grep -rnE '^[[:space:]]*resource[[:space:]]+"scaleway_domain_' --include='*.tf' --exclude-dir=.terraform "$infra" | grep -v '"scaleway_domain_record"'); then
  fail "only scaleway_domain_record may be managed (not the zone or the registration): $domain"
fi

if [ "$failures" -gt 0 ]; then
  echo "infra:cloud:check: $failures failure(s)" >&2
  exit 1
fi
echo "infra:cloud:check: OK (${#leaves[@]} leaves)"
