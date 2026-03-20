terraform {
  required_version = ">= 1.5"

  required_providers {
    kubernetes = {
      source  = "hashicorp/kubernetes"
      version = "~> 2.0"
    }
    helm = {
      source  = "hashicorp/helm"
      version = "~> 2.0"
    }
  }
}

provider "kubernetes" {
  config_path    = "~/.kube/config"
  config_context = "minikube"
}

provider "helm" {
  kubernetes {
    config_path    = "~/.kube/config"
    config_context = "minikube"
  }
}

resource "kubernetes_namespace" "sdd_navigator" {
  metadata {
    name = var.app_namespace
    labels = {
      app         = "sdd-navigator"
      environment = var.environment
    }
  }
}

resource "kubernetes_namespace" "monitoring" {
  metadata {
    name = var.monitoring_namespace
    labels = {
      app = "monitoring"
    }
  }
}

resource "helm_release" "sdd_navigator" {
  name      = "sdd-navigator"
  chart     = "${path.module}/../helm/sdd-navigator"
  namespace = kubernetes_namespace.sdd_navigator.metadata[0].name

  set {
    name  = "api.replicas"
    value = var.api_replicas
  }

  set {
    name  = "postgres.storage"
    value = var.postgres_storage
  }

  depends_on = [kubernetes_namespace.sdd_navigator]
}

resource "helm_release" "prometheus" {
  name       = "prometheus"
  repository = "https://prometheus-community.github.io/helm-charts"
  chart      = "kube-prometheus-stack"
  namespace  = kubernetes_namespace.monitoring.metadata[0].name
  version    = "55.0.0"

  set {
    name  = "grafana.enabled"
    value = "true"
  }

  set {
    name  = "grafana.adminPassword"
    value = var.grafana_password
  }

  depends_on = [kubernetes_namespace.monitoring]
  timeout    = 600
}

resource "helm_release" "loki" {
  name       = "loki"
  repository = "https://grafana.github.io/helm-charts"
  chart      = "loki-stack"
  namespace  = kubernetes_namespace.monitoring.metadata[0].name
  version    = "2.9.11"

  set {
    name  = "promtail.enabled"
    value = "true"
  }

  set {
    name  = "loki.persistence.enabled"
    value = "false"
  }

  depends_on = [kubernetes_namespace.monitoring]
  timeout    = 300
}
