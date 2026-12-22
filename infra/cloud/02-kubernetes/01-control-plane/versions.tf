terraform {
  required_version = "= 1.17.3"

  required_providers {
    scaleway = {
      source  = "scaleway/scaleway"
      version = "= 2.95.0"
    }
  }

  # State in the bucket created by hand (see ../../README.md). No locking: one developer, never
  # two applies at once.
  backend "s3" {
    bucket = "navigator-tf-state"
    key    = "02-kubernetes/01-control-plane.tfstate"
    region = "fr-par"

    endpoints = {
      s3 = "https://s3.fr-par.scw.cloud"
    }

    use_path_style              = true
    skip_credentials_validation = true
    skip_region_validation      = true
    skip_requesting_account_id  = true
    skip_s3_checksum            = true
  }
}
