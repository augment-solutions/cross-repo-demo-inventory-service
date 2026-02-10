//! Event envelope and publisher

use chrono::Utc;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EventEnvelope<T> {
    pub event_id: String,
    pub event_type: String,
    pub timestamp: String,
    pub source: String,
    pub version: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub correlation_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub causation_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trace_context: Option<TraceContext>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<HashMap<String, serde_json::Value>>,
    pub data: T,
}

/// W3C Trace Context for distributed tracing.
/// Uses standard headers: traceparent and tracestate.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TraceContext {
    /// W3C traceparent header
    #[serde(skip_serializing_if = "Option::is_none")]
    pub traceparent: Option<String>,
    /// W3C tracestate header
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tracestate: Option<String>,
    // Legacy fields for backward compatibility
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trace_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub span_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent_span_id: Option<String>,
}

impl<T> EventEnvelope<T> {
    pub fn new(event_type: String, source: String, data: T) -> Self {
        Self {
            event_id: Uuid::new_v4().to_string(),
            event_type,
            timestamp: Utc::now().to_rfc3339(),
            source,
            version: "1.0.0".to_string(),
            correlation_id: None,
            causation_id: None,
            trace_context: None,
            metadata: None,
            data,
        }
    }
}

pub struct EventPublisher {
    service_name: String,
}

impl EventPublisher {
    pub fn new(service_name: String) -> Self {
        Self { service_name }
    }

    pub fn create_envelope<T>(&self, event_type: String, data: T) -> EventEnvelope<T> {
        EventEnvelope::new(event_type, self.service_name.clone(), data)
    }
}

