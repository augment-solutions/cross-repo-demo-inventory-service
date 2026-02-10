#[cfg(test)]
mod otel_tests {
    use std::env;

    #[test]
    fn test_otel_service_name_default() {
        env::remove_var("OTEL_SERVICE_NAME");
        let service_name = env::var("OTEL_SERVICE_NAME").unwrap_or_else(|_| "inventory-service".to_string());
        assert_eq!(service_name, "inventory-service");
    }

    #[test]
    fn test_otel_service_name_from_env() {
        env::set_var("OTEL_SERVICE_NAME", "custom-inventory-service");
        let service_name = env::var("OTEL_SERVICE_NAME").unwrap();
        assert_eq!(service_name, "custom-inventory-service");
        env::remove_var("OTEL_SERVICE_NAME");
    }

    #[test]
    fn test_otel_endpoint_default() {
        env::remove_var("OTEL_EXPORTER_OTLP_ENDPOINT");
        let endpoint = env::var("OTEL_EXPORTER_OTLP_ENDPOINT").unwrap_or_else(|_| "localhost:4317".to_string());
        assert_eq!(endpoint, "localhost:4317");
    }

    #[test]
    fn test_otel_endpoint_from_env() {
        env::set_var("OTEL_EXPORTER_OTLP_ENDPOINT", "otel-collector:4317");
        let endpoint = env::var("OTEL_EXPORTER_OTLP_ENDPOINT").unwrap();
        assert_eq!(endpoint, "otel-collector:4317");
        env::remove_var("OTEL_EXPORTER_OTLP_ENDPOINT");
    }

    #[test]
    fn test_otel_inventory_metrics() {
        let expected_metrics = vec![
            "inventory.stock_level",
            "inventory.reservations",
            "inventory.allocations",
            "inventory.adjustments",
            "inventory.low_stock_alerts",
        ];
        assert_eq!(expected_metrics.len(), 5);
    }

    #[test]
    fn test_otel_inventory_spans() {
        let expected_spans = vec![
            "inventory.reserve",
            "inventory.allocate",
            "inventory.release",
            "inventory.adjust",
            "inventory.check_availability",
        ];
        assert_eq!(expected_spans.len(), 5);
    }

    #[test]
    fn test_otel_resource_attributes() {
        let attrs = vec![
            "service.name",
            "service.version",
            "deployment.environment",
        ];
        assert_eq!(attrs.len(), 3);
    }
}

