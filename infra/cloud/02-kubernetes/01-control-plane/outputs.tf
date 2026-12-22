output "cluster_name" {
  description = "Name of the cluster. Informative: the node pool leaf reads the cluster by the fixed name `navigator`."
  value       = scaleway_k8s_cluster.main.name
}

output "kubeconfig" {
  description = "Administrator kubeconfig; read by infra/local-to-cloud/kubeconfig.sh."
  value       = scaleway_k8s_cluster.main.kubeconfig[0].config_file
  sensitive   = true
}
