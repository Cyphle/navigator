output "registry_endpoint" {
  description = "Address images are pushed to and pulled from, namespace included."
  value       = scaleway_registry_namespace.main.endpoint
}
