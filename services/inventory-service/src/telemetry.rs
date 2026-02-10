//! OpenTelemetry instrumentation setup for Inventory Service.
//! All components use 100% open source tools (Apache 2.0 licensed).

use opentelemetry::global;
use opentelemetry::KeyValue;
use opentelemetry_otlp::WithExportConfig;
use opentelemetry_sdk::propagation::TraceContextPropagator;
use opentelemetry_sdk::trace::{self, Sampler};
use opentelemetry_sdk::Resource;
use tracing::info;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;
use tracing_subscriber::{EnvFilter, Registry};

/// Configuration for OpenTelemetry
pub struct OtelConfig {
    pub service_name: String,
    pub service_version: String,
    pub environment: String,
    pub otlp_endpoint: String,
}

impl Default for OtelConfig {
    fn default() -> Self {
        Self {
            service_name: std::env::var("OTEL_SERVICE_NAME")
                .unwrap_or_else(|_| "inventory-service".to_string()),
            service_version: std::env::var("SERVICE_VERSION")
                .unwrap_or_else(|_| "1.0.0".to_string()),
            environment: std::env::var("ENVIRONMENT")
                .unwrap_or_else(|_| "development".to_string()),
            otlp_endpoint: std::env::var("OTEL_EXPORTER_OTLP_ENDPOINT")
                .unwrap_or_else(|_| "otel-collector:4317".to_string()),
        }
    }
}

/// Check if OpenTelemetry SDK is disabled via environment variable
fn is_otel_disabled() -> bool {
    std::env::var("OTEL_SDK_DISABLED")
        .map(|v| v.eq_ignore_ascii_case("true") || v == "1")
        .unwrap_or(false)
}

/// Initialize OpenTelemetry tracing with OTLP exporter
pub fn init_telemetry(config: OtelConfig) -> anyhow::Result<()> {
    // Create env filter for log levels
    let env_filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("info"));

    // Create JSON formatting layer for structured logs
    let fmt_layer = tracing_subscriber::fmt::layer()
        .json()
        .with_target(true)
        .with_thread_ids(true)
        .with_file(true)
        .with_line_number(true);

    // Check if OpenTelemetry SDK is disabled
    if is_otel_disabled() {
        // Initialize subscriber without OpenTelemetry layer
        Registry::default()
            .with(env_filter)
            .with(fmt_layer)
            .init();

        info!(
            service_name = %config.service_name,
            service_version = %config.service_version,
            environment = %config.environment,
            "OpenTelemetry disabled via OTEL_SDK_DISABLED, using local logging only"
        );

        return Ok(());
    }

    // Set up W3C Trace Context propagation
    global::set_text_map_propagator(TraceContextPropagator::new());

    // Create resource with service information
    let resource = Resource::new(vec![
        KeyValue::new("service.name", config.service_name.clone()),
        KeyValue::new("service.version", config.service_version.clone()),
        KeyValue::new("deployment.environment", config.environment.clone()),
        KeyValue::new("service.namespace", "ecomm-stack"),
    ]);

    // Create OTLP trace exporter
    let tracer = opentelemetry_otlp::new_pipeline()
        .tracing()
        .with_exporter(
            opentelemetry_otlp::new_exporter()
                .tonic()
                .with_endpoint(&config.otlp_endpoint),
        )
        .with_trace_config(
            trace::config()
                .with_sampler(Sampler::AlwaysOn)
                .with_resource(resource),
        )
        .install_batch(opentelemetry_sdk::runtime::Tokio)?;

    // Create tracing-opentelemetry layer
    let telemetry_layer = tracing_opentelemetry::layer().with_tracer(tracer);

    // Initialize the subscriber with all layers
    Registry::default()
        .with(env_filter)
        .with(fmt_layer)
        .with(telemetry_layer)
        .init();

    info!(
        service_name = %config.service_name,
        service_version = %config.service_version,
        environment = %config.environment,
        otlp_endpoint = %config.otlp_endpoint,
        "OpenTelemetry initialized successfully"
    );

    Ok(())
}

/// Shutdown OpenTelemetry providers gracefully
pub fn shutdown_telemetry() {
    global::shutdown_tracer_provider();
    info!("OpenTelemetry shutdown complete");
}

/// Custom metrics for Inventory Service
pub mod metrics {
    use opentelemetry::global;
    use opentelemetry::metrics::{Counter, Histogram, Meter, Unit};
    use std::sync::OnceLock;

    static METER: OnceLock<Meter> = OnceLock::new();

    fn get_meter() -> &'static Meter {
        METER.get_or_init(|| global::meter("inventory-service"))
    }

    pub fn stock_updates_counter() -> Counter<u64> {
        get_meter()
            .u64_counter("inventory.stock_updates")
            .with_description("Number of stock updates")
            .with_unit(Unit::new("1"))
            .init()
    }

    pub fn reservations_counter() -> Counter<u64> {
        get_meter()
            .u64_counter("inventory.reservations")
            .with_description("Number of inventory reservations")
            .with_unit(Unit::new("1"))
            .init()
    }

    pub fn low_stock_alerts_counter() -> Counter<u64> {
        get_meter()
            .u64_counter("inventory.low_stock_alerts")
            .with_description("Number of low stock alerts triggered")
            .with_unit(Unit::new("1"))
            .init()
    }

    pub fn stock_level_histogram() -> Histogram<u64> {
        get_meter()
            .u64_histogram("inventory.stock_level")
            .with_description("Stock level distribution")
            .with_unit(Unit::new("items"))
            .init()
    }

    pub fn reservation_duration_histogram() -> Histogram<f64> {
        get_meter()
            .f64_histogram("inventory.reservation_duration")
            .with_description("Reservation duration in seconds")
            .with_unit(Unit::new("s"))
            .init()
    }
}

