variable "kubernetes_version" {
  description = "Kubernetes minor version of the cluster (`major.minor`); patch and, later, minor upgrades are automatic."
  type        = string
  default     = "1.37"
}
