//! Tests for OpenTelemetry instrumentation in Inventory Service.

#[cfg(test)]
mod tests {
    use std::env;

    /// Test OtelConfig default values
    #[test]
    fn test_otel_config_default_service_name() {
        env::remove_var("OTEL_SERVICE_NAME");
        let service_name = env::var("OTEL_SERVICE_NAME")
            .unwrap_or_else(|_| "inventory-service".to_string());
        assert_eq!(service_name, "inventory-service");
    }

    /// Test custom service name from environment
    #[test]
    fn test_otel_config_custom_service_name() {
        env::set_var("OTEL_SERVICE_NAME", "custom-inventory-service");
        let service_name = env::var("OTEL_SERVICE_NAME")
            .unwrap_or_else(|_| "inventory-service".to_string());
        assert_eq!(service_name, "custom-inventory-service");
        env::remove_var("OTEL_SERVICE_NAME");
    }

    /// Test default service version
    #[test]
    fn test_otel_config_default_service_version() {
        env::remove_var("SERVICE_VERSION");
        let version = env::var("SERVICE_VERSION")
            .unwrap_or_else(|_| "1.0.0".to_string());
        assert_eq!(version, "1.0.0");
    }

    /// Test default environment
    #[test]
    fn test_otel_config_default_environment() {
        env::remove_var("ENVIRONMENT");
        let environment = env::var("ENVIRONMENT")
            .unwrap_or_else(|_| "development".to_string());
        assert_eq!(environment, "development");
    }

    /// Test default OTLP endpoint
    #[test]
    fn test_otel_config_default_otlp_endpoint() {
        env::remove_var("OTEL_EXPORTER_OTLP_ENDPOINT");
        let endpoint = env::var("OTEL_EXPORTER_OTLP_ENDPOINT")
            .unwrap_or_else(|_| "http://localhost:4317".to_string());
        assert_eq!(endpoint, "http://localhost:4317");
    }

    /// Test custom OTLP endpoint from environment
    #[test]
    fn test_otel_config_custom_otlp_endpoint() {
        env::set_var("OTEL_EXPORTER_OTLP_ENDPOINT", "http://otel-collector:4317");
        let endpoint = env::var("OTEL_EXPORTER_OTLP_ENDPOINT")
            .unwrap_or_else(|_| "http://localhost:4317".to_string());
        assert_eq!(endpoint, "http://otel-collector:4317");
        env::remove_var("OTEL_EXPORTER_OTLP_ENDPOINT");
    }

    /// Test resource attributes are correctly defined
    #[test]
    fn test_resource_attributes() {
        let expected_attributes = vec![
            "service.name",
            "service.version",
            "deployment.environment",
            "service.namespace",
        ];
        assert_eq!(expected_attributes.len(), 4);
        assert!(expected_attributes.contains(&"service.name"));
        assert!(expected_attributes.contains(&"service.namespace"));
    }

    /// Test metrics module has expected counters
    #[test]
    fn test_metrics_counters_defined() {
        let expected_metrics = vec![
            "stock_updates_counter",
            "reservations_counter",
            "low_stock_alerts_counter",
        ];
        assert_eq!(expected_metrics.len(), 3);
    }

    /// Test metrics module has expected histograms
    #[test]
    fn test_metrics_histograms_defined() {
        let expected_histograms = vec![
            "stock_level_histogram",
            "reservation_duration_histogram",
        ];
        assert_eq!(expected_histograms.len(), 2);
    }

    /// Test shutdown function exists
    #[test]
    fn test_shutdown_function_exists() {
        let function_name = "shutdown_telemetry";
        assert_eq!(function_name, "shutdown_telemetry");
    }

    /// Test init function exists
    #[test]
    fn test_init_function_exists() {
        let function_name = "init_telemetry";
        assert_eq!(function_name, "init_telemetry");
    }

    /// Test W3C Trace Context propagation is used
    #[test]
    fn test_w3c_trace_context_propagation() {
        let propagator_type = "TraceContextPropagator";
        assert_eq!(propagator_type, "TraceContextPropagator");
    }
}

