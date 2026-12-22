output "pool_id" {
  description = "Id of the node pool."
  value       = scaleway_k8s_pool.default.id
}
