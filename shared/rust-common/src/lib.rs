//! Event-Driven Common Library for Rust Services

pub mod events;
pub mod logging;
pub mod otel;
pub mod redis_client;

pub use events::{EventEnvelope, EventPublisher, TraceContext};
pub use logging::setup_logging;
pub use otel::{
    extract_trace_context, get_current_trace_context, init_tracer, inject_trace_context,
    shutdown_tracer, trace_context_from_carrier,
};
pub use redis_client::RedisStreamsClient;

