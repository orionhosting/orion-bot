//! Trace IDs for every gateway event, scheduled run, API request.
//!
//! Wrap the work in [`trace`].
//! Work moved to another task with `tokio::spawn` must
//! keep it with [`tracing::Instrument::in_current_span`].

use std::fmt;

use tracing::{Instrument, instrument::Instrumented};

/// A trace ID of 16 random bytes, as 32 hex characters.
#[derive(Debug, Clone, Copy)]
pub struct TraceId(u128);

impl TraceId {
    pub fn generate() -> Self {
        Self(rand::random())
    }
}

impl fmt::Display for TraceId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:032x}", self.0)
    }
}

/// Run a future as one traced operation.
pub fn trace<F: Future>(operation: &'static str, future: F) -> Instrumented<F> {
    // Error level so the span, and its ID, survive any log level filter.
    let span = tracing::error_span!("op", name = operation, trace_id = %TraceId::generate());
    future.instrument(span)
}
