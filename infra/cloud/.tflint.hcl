# tflint config for every leaf: the bundled terraform ruleset only (no plugin download, no
# `tflint --init`). Used by `mise run infra:cloud:check`.
plugin "terraform" {
  enabled = true
  preset  = "recommended"
}
