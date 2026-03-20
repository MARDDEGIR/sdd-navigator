output "app_namespace" {
  value = kubernetes_namespace.sdd_navigator.metadata[0].name
}

output "monitoring_namespace" {
  value = kubernetes_namespace.monitoring.metadata[0].name
}

output "grafana_url" {
  value = "Запусти: kubectl port-forward svc/prometheus-grafana 3000:80 -n monitoring"
}

output "prometheus_url" {
  value = "Запусти: kubectl port-forward svc/prometheus-kube-prometheus-prometheus 9090:9090 -n monitoring"
}

output "loki_url" {
  value = "Loki доступен внутри кластера: http://loki:3100"
}
