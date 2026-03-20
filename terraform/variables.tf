variable "app_namespace" {
  description = "Namespace для приложения"
  type        = string
  default     = "sdd-navigator"
}

variable "monitoring_namespace" {
  description = "Namespace для мониторинга"
  type        = string
  default     = "monitoring"
}

variable "environment" {
  description = "Окружение (dev, staging, prod)"
  type        = string
  default     = "dev"
}

variable "api_replicas" {
  description = "Количество реплик Rust API"
  type        = number
  default     = 2
}

variable "postgres_storage" {
  description = "Размер хранилища PostgreSQL"
  type        = string
  default     = "1Gi"
}

variable "grafana_password" {
  description = "Пароль для Grafana"
  type        = string
  default     = "admin123"
  sensitive   = true
}
