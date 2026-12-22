variable "kubernetes_version" {
  description = "Kubernetes version of the cluster, as `major.minor`; see the auto_upgrade comment in main.tf."
  type        = string
  default     = "1.37"
}
