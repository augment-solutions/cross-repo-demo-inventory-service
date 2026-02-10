mod api;
mod config;
mod db;
mod models;
mod services;
mod telemetry;

use actix_web::{middleware, web, App, HttpServer};
use anyhow::Result;
use tracing::info;

use api::handlers::AppState;
use config::Config;
use services::{EventPublisher, InventoryService};
use telemetry::{init_telemetry, shutdown_telemetry, OtelConfig};

#[tokio::main]
async fn main() {
    // Print to stderr to verify binary is running
    eprintln!("=== Inventory Service Starting ===");

    // Load configuration first
    let config = match Config::from_env() {
        Ok(cfg) => {
            eprintln!("Configuration loaded successfully");
            cfg
        }
        Err(e) => {
            eprintln!("Failed to load configuration: {}", e);
            std::process::exit(1);
        }
    };

    // Initialize OpenTelemetry (must be inside Tokio runtime for tonic)
    let otel_config = OtelConfig {
        service_name: config.service_name.clone(),
        service_version: config.service_version.clone(),
        environment: std::env::var("ENVIRONMENT").unwrap_or_else(|_| "development".to_string()),
        ..Default::default()
    };

    if let Err(e) = init_telemetry(otel_config) {
        eprintln!("Failed to initialize OpenTelemetry: {}", e);
        std::process::exit(1);
    }

    eprintln!("OpenTelemetry initialized");
    info!("Loading configuration from environment...");

    // Run async main
    if let Err(e) = async_main(config).await {
        eprintln!("Application error: {}", e);
        shutdown_telemetry();
        std::process::exit(1);
    }

    // Graceful shutdown
    shutdown_telemetry();
}

async fn async_main(config: Config) -> Result<()> {

    info!("Configuration loaded successfully");
    info!("Starting {} v{}", config.service_name, config.service_version);
    info!("Listening on {}:{}", config.host, config.port);

    // Create database pool
    let pool = db::create_pool(&config.database_url)?;
    info!("Database connection pool created");

    // Create event publisher
    let event_publisher = EventPublisher::new(&config.redis_streams_url, &config.service_name)?;
    info!("Event publisher initialized");

    // Create inventory service
    let inventory_service = InventoryService::new(
        pool.clone(),
        event_publisher,
        config.low_stock_threshold,
        config.reservation_ttl_seconds,
    );

    // Create app state
    let app_state = web::Data::new(AppState { inventory_service });

    // Start HTTP server
    HttpServer::new(move || {
        App::new()
            .app_data(app_state.clone())
            .wrap(middleware::Logger::default())
            .wrap(tracing_actix_web::TracingLogger::default())
            .configure(api::configure_routes)
    })
    .bind((config.host.as_str(), config.port))?
    .run()
    .await?;

    Ok(())
}

