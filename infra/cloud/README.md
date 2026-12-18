# infra/cloud

> The Scaleway side of the infra: Terraform leaves, plus the manual scripts in `../local-to-cloud/`.
> Read it before the first cloud command: prerequisites, credentials, state bucket, layout.
> Architecture: ADR-2 (`docs/adr/`).

## Prerequisites

- mise, then in `infra/cloud` (and `infra/local-to-cloud`): `mise trust` and `mise install`. They pin
  `terraform`, `tflint`, `shellcheck`, `kubectl`, `helm`, `kustomize` to exact versions. The two
  `mise.toml` files carry the same pins: change both together. The local tasks (`infra:up`...)
  do not get these tools.
- A Scaleway **project**, created by hand.
- A Scaleway **API key** with IAM rights on that project: set an expiry, and never type it on a
  command line (shell history): edit the file instead.

## Credentials

One gitignored file, `infra/.env`, shared by `infra/cloud` and `infra/local-to-cloud` (one key, one
place). Each folder's `mise.toml` loads `../.env` (`redact = true`, not required: a fresh clone
without it works). The root and `infra/local` do not load it, so the local tasks never see it.

```
cp infra/.env.example infra/.env && chmod 600 infra/.env   # then fill it in
```

- `SCW_*`: the Scaleway provider, the CLI and `docker login` for manual pushes.
- `AWS_*`: the same key, for the Terraform S3 state backend only.
- Run cloud commands from inside `infra/cloud` or `infra/local-to-cloud`, never from a task started
  there for a local purpose: the env follows the current folder.
- `mise env` prints values in clear (meant for `eval`): do not paste its output.

## State bucket

Created by hand, once, in the Scaleway console: Object Storage, region `fr-par`, **private**,
**versioning on**. Its name goes in each leaf's backend config (`bucket`, endpoint
`https://s3.fr-par.scw.cloud`, region `fr-par`). One state file per leaf, keyed by the leaf name.

## Layout

One folder per layer, applied in order, one Terraform state each (like CloudBuster's `infra/cloud`):
`01-vpc/`, `02-kubernetes/`... (added by their tickets). Each leaf commits its
`.terraform.lock.hcl`. Never committed (`infra/.gitignore`): `*.tfstate*`, `.terraform/`, the
kubeconfig file. Every `terraform apply` is run and confirmed by a human.
