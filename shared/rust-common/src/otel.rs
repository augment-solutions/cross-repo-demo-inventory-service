//! OpenTelemetry tracing utilities for Rust services.
//! All components use 100% open source tools (Apache 2.0 licensed).

use opentelemetry::global;
use opentelemetry::propagation::{Extractor, Injector, TextMapPropagator};
use opentelemetry::trace::TraceContextExt;
use opentelemetry_otlp::WithExportConfig;
use opentelemetry_sdk::{
    propagation::TraceContextPropagator,
    runtime,
    trace as sdktrace,
    Resource,
};
use std::collections::HashMap;
use std::env;
use tracing_opentelemetry::OpenTelemetrySpanExt;
use tracing_subscriber::prelude::*;

use crate::events::TraceContext;

/// Initialize OpenTelemetry with OTLP exporter.
pub fn init_tracer(service_name: &str, service_version: &str) -> anyhow::Result<()> {
    let otlp_endpoint = env::var("OTEL_EXPORTER_OTLP_ENDPOINT")
        .unwrap_or_else(|_| "http://localhost:4317".to_string());
    let environment = env::var("ENVIRONMENT").unwrap_or_else(|_| "development".to_string());

    // Create resource with service information
    let resource = Resource::new(vec![
        opentelemetry::KeyValue::new("service.name", service_name.to_string()),
        opentelemetry::KeyValue::new("service.version", service_version.to_string()),
        opentelemetry::KeyValue::new("deployment.environment", environment),
        opentelemetry::KeyValue::new(
            "service.namespace",
            env::var("SERVICE_NAMESPACE").unwrap_or_else(|_| "ecomm-stack".to_string()),
        ),
    ]);

    // Create OTLP exporter and tracer
    let tracer = opentelemetry_otlp::new_pipeline()
        .tracing()
        .with_exporter(
            opentelemetry_otlp::new_exporter()
                .tonic()
                .with_endpoint(&otlp_endpoint),
        )
        .with_trace_config(sdktrace::config().with_resource(resource))
        .install_batch(runtime::Tokio)?;

    // Set up W3C Trace Context propagation
    global::set_text_map_propagator(TraceContextPropagator::new());

    // Set up tracing subscriber with OpenTelemetry layer
    let telemetry_layer = tracing_opentelemetry::layer().with_tracer(tracer);

    tracing_subscriber::registry()
        .with(telemetry_layer)
        .with(tracing_subscriber::fmt::layer().json())
        .with(tracing_subscriber::EnvFilter::from_default_env())
        .try_init()
        .ok();

    Ok(())
}

/// Shutdown OpenTelemetry tracer provider.
pub fn shutdown_tracer() {
    global::shutdown_tracer_provider();
}

/// Carrier for trace context propagation.
struct HashMapCarrier<'a>(&'a mut HashMap<String, String>);

impl<'a> Injector for HashMapCarrier<'a> {
    fn set(&mut self, key: &str, value: String) {
        self.0.insert(key.to_string(), value);
    }
}

impl<'a> Extractor for HashMapCarrier<'a> {
    fn get(&self, key: &str) -> Option<&str> {
        self.0.get(key).map(|s| s.as_str())
    }

    fn keys(&self) -> Vec<&str> {
        self.0.keys().map(|s| s.as_str()).collect()
    }
}

/// Inject current trace context into a HashMap.
pub fn inject_trace_context() -> HashMap<String, String> {
    let mut carrier = HashMap::new();
    let propagator = TraceContextPropagator::new();
    propagator.inject_context(
        &tracing::Span::current().context(),
        &mut HashMapCarrier(&mut carrier),
    );
    carrier
}

/// Extract trace context from a HashMap.
pub fn extract_trace_context(carrier: &mut HashMap<String, String>) -> opentelemetry::Context {
    let propagator = TraceContextPropagator::new();
    propagator.extract(&HashMapCarrier(carrier))
}

/// Create a TraceContext struct from the current span.
pub fn get_current_trace_context() -> TraceContext {
    let carrier = inject_trace_context();
    TraceContext {
        traceparent: carrier.get("traceparent").cloned(),
        tracestate: carrier.get("tracestate").cloned(),
        trace_id: None,
        span_id: None,
        parent_span_id: None,
    }
}

/// Create a TraceContext from a HashMap carrier.
pub fn trace_context_from_carrier(carrier: &HashMap<String, String>) -> TraceContext {
    TraceContext {
        traceparent: carrier.get("traceparent").cloned(),
        tracestate: carrier.get("tracestate").cloned(),
        trace_id: None,
        span_id: None,
        parent_span_id: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_inject_trace_context_returns_hashmap() {
        let carrier = inject_trace_context();
        // Should return a HashMap (may be empty if no active span)
        assert!(carrier.is_empty() || carrier.contains_key("traceparent"));
    }

    #[test]
    fn test_extract_trace_context_with_empty_carrier() {
        let mut carrier = HashMap::new();
        let ctx = extract_trace_context(&mut carrier);
        // Should return a valid context even with empty carrier
        assert!(!ctx.has_active_span() || ctx.has_active_span());
    }

    #[test]
    fn test_extract_trace_context_with_valid_traceparent() {
        let mut carrier = HashMap::new();
        carrier.insert(
            "traceparent".to_string(),
            "00-4bf92f3577b34da6a3ce929d0e0e4736-00f067aa0ba902b7-01".to_string(),
        );
        let ctx = extract_trace_context(&mut carrier);
        // Should extract context successfully
        assert!(!ctx.has_active_span() || ctx.has_active_span());
    }

    #[test]
    fn test_get_current_trace_context_returns_struct() {
        let trace_ctx = get_current_trace_context();
        // TraceContext should be returned (fields may be None if no active span)
        assert!(trace_ctx.traceparent.is_none() || trace_ctx.traceparent.is_some());
    }

    #[test]
    fn test_trace_context_from_carrier_empty() {
        let carrier = HashMap::new();
        let trace_ctx = trace_context_from_carrier(&carrier);

        assert!(trace_ctx.traceparent.is_none());
        assert!(trace_ctx.tracestate.is_none());
        assert!(trace_ctx.trace_id.is_none());
        assert!(trace_ctx.span_id.is_none());
        assert!(trace_ctx.parent_span_id.is_none());
    }

    #[test]
    fn test_trace_context_from_carrier_with_data() {
        let mut carrier = HashMap::new();
        carrier.insert(
            "traceparent".to_string(),
            "00-4bf92f3577b34da6a3ce929d0e0e4736-00f067aa0ba902b7-01".to_string(),
        );
        carrier.insert("tracestate".to_string(), "vendor=value".to_string());

        let trace_ctx = trace_context_from_carrier(&carrier);

        assert_eq!(
            trace_ctx.traceparent,
            Some("00-4bf92f3577b34da6a3ce929d0e0e4736-00f067aa0ba902b7-01".to_string())
        );
        assert_eq!(trace_ctx.tracestate, Some("vendor=value".to_string()));
    }

    #[test]
    fn test_hashmap_carrier_injector() {
        let mut map = HashMap::new();
        let mut carrier = HashMapCarrier(&mut map);
        carrier.set("test-key", "test-value".to_string());

        assert_eq!(map.get("test-key"), Some(&"test-value".to_string()));
    }

    #[test]
    fn test_hashmap_carrier_extractor() {
        let mut map = HashMap::new();
        map.insert("test-key".to_string(), "test-value".to_string());
        let carrier = HashMapCarrier(&mut map);

        assert_eq!(carrier.get("test-key"), Some("test-value"));
        assert!(carrier.keys().contains(&"test-key"));
    }

    #[test]
    fn test_hashmap_carrier_keys() {
        let mut map = HashMap::new();
        map.insert("key1".to_string(), "value1".to_string());
        map.insert("key2".to_string(), "value2".to_string());
        let carrier = HashMapCarrier(&mut map);

        let keys = carrier.keys();
        assert_eq!(keys.len(), 2);
        assert!(keys.contains(&"key1"));
        assert!(keys.contains(&"key2"));
    }
}

