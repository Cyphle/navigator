# Owned by 01-control-plane, read by its fixed name: do not rename it there.
data "scaleway_k8s_cluster" "main" {
  name = "navigator"
}
