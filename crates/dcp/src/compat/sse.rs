//! Server-Sent Events (SSE) transport for MCP compatibility.
//!
//! Provides HTTP SSE handling and event stream formatting for MCP clients.

use std::fmt::Write;

/// SSE event types
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SseEventType {
    /// JSON-RPC message event
    Message,
    /// Endpoint information event
    Endpoint,
    /// Error event
    Error,
    /// Ping/keepalive event
    Ping,
}

impl SseEventType {
    /// Get the event type string
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Message => "message",
            Self::Endpoint => "endpoint",
            Self::Error => "error",
            Self::Ping => "ping",
        }
    }
}

/// SSE event for streaming
#[derive(Debug, Clone)]
pub struct SseEvent {
    /// Event type
    pub event_type: SseEventType,
    /// Event data (JSON payload)
    pub data: String,
    /// Optional event ID
    pub id: Option<String>,
    /// Optional retry interval in milliseconds
    pub retry: Option<u32>,
}

impl SseEvent {
    /// Create a new message event
    pub fn message(data: String) -> Self {
        Self {
            event_type: SseEventType::Message,
            data,
            id: None,
            retry: None,
        }
    }

    /// Create a new endpoint event
    pub fn endpoint(url: String) -> Self {
        Self {
            event_type: SseEventType::Endpoint,
            data: url,
            id: None,
            retry: None,
        }
    }

    /// Create a new error event
    pub fn error(message: String) -> Self {
        Self {
            event_type: SseEventType::Error,
            data: message,
            id: None,
            retry: None,
        }
    }

    /// Create a ping event
    pub fn ping() -> Self {
        Self {
            event_type: SseEventType::Ping,
            data: String::new(),
            id: None,
            retry: None,
        }
    }

    /// Set the event ID
    pub fn with_id(mut self, id: String) -> Self {
        self.id = Some(id);
        self
    }

    /// Set the retry interval
    pub fn with_retry(mut self, retry_ms: u32) -> Self {
        self.retry = Some(retry_ms);
        self
    }

    /// Format the event as SSE text
    pub fn format(&self) -> String {
        let mut output = String::new();

        // Event type
        let _ = writeln!(output, "event: {}", self.event_type.as_str());

        // Event ID if present
        if let Some(ref id) = self.id {
            let _ = writeln!(output, "id: {}", id);
        }

        // Retry if present
        if let Some(retry) = self.retry {
            let _ = writeln!(output, "retry: {}", retry);
        }

        // Data lines (split by newlines)
        for line in self.data.lines() {
            let _ = writeln!(output, "data: {}", line);
        }

        // Empty data line if no data
        if self.data.is_empty() {
            let _ = writeln!(output, "data:");
        }

        // Blank line to end event
        let _ = writeln!(output);

        output
    }
}

/// SSE transport handler
pub struct SseTransport {
    /// Event counter for IDs
    event_counter: u64,
    /// Default retry interval
    default_retry_ms: u32,
}

impl Default for SseTransport {
    fn default() -> Self {
        Self::new()
    }
}

impl SseTransport {
    /// Create a new SSE transport
    pub fn new() -> Self {
        Self {
            event_counter: 0,
            default_retry_ms: 3000,
        }
    }

    /// Set the default retry interval
    pub fn with_retry(mut self, retry_ms: u32) -> Self {
        self.default_retry_ms = retry_ms;
        self
    }

    /// Get the content type header for SSE
    pub fn content_type() -> &'static str {
        "text/event-stream"
    }

    /// Get required headers for SSE response
    pub fn headers() -> Vec<(&'static str, &'static str)> {
        vec![
            ("Content-Type", "text/event-stream"),
            ("Cache-Control", "no-cache"),
            ("Connection", "keep-alive"),
        ]
    }

    /// Format a JSON-RPC response as an SSE event
    pub fn format_response(&mut self, json: &str) -> String {
        self.event_counter += 1;
        SseEvent::message(json.to_string())
            .with_id(self.event_counter.to_string())
            .with_retry(self.default_retry_ms)
            .format()
    }

    /// Format an error as an SSE event
    pub fn format_error(&mut self, message: &str) -> String {
        self.event_counter += 1;
        SseEvent::error(message.to_string())
            .with_id(self.event_counter.to_string())
            .format()
    }

    /// Format a ping/keepalive event
    pub fn format_ping(&self) -> String {
        SseEvent::ping().format()
    }

    /// Format an endpoint event (for initial connection)
    pub fn format_endpoint(&mut self, url: &str) -> String {
        self.event_counter += 1;
        SseEvent::endpoint(url.to_string())
            .with_id(self.event_counter.to_string())
            .format()
    }

    /// Parse Last-Event-ID header to resume from
    pub fn parse_last_event_id(header: &str) -> Option<u64> {
        header.trim().parse().ok()
    }

    /// Reset event counter (for testing)
    pub fn reset_counter(&mut self) {
        self.event_counter = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sse_event_format_message() {
        let event = SseEvent::message(r#"{"jsonrpc":"2.0","result":{},"id":1}"#.to_string());
        let formatted = event.format();
        
        assert!(formatted.contains("event: message"));
        assert!(formatted.contains(r#"data: {"jsonrpc":"2.0","result":{},"id":1}"#));
        assert!(formatted.ends_with("\n\n"));
    }

    #[test]
    fn test_sse_event_with_id_and_retry() {
        let event = SseEvent::message("test".to_string())
            .with_id("42".to_string())
            .with_retry(5000);
        let formatted = event.format();
        
        assert!(formatted.contains("id: 42"));
        assert!(formatted.contains("retry: 5000"));
    }

    #[test]
    fn test_sse_event_multiline_data() {
        let event = SseEvent::message("line1\nline2\nline3".to_string());
        let formatted = event.format();
        
        assert!(formatted.contains("data: line1"));
        assert!(formatted.contains("data: line2"));
        assert!(formatted.contains("data: line3"));
    }

    #[test]
    fn test_sse_transport_format_response() {
        let mut transport = SseTransport::new();
        let response = transport.format_response(r#"{"result":"ok"}"#);
        
        assert!(response.contains("event: message"));
        assert!(response.contains("id: 1"));
        assert!(response.contains("retry: 3000"));
        assert!(response.contains(r#"data: {"result":"ok"}"#));
    }

    #[test]
    fn test_sse_transport_format_error() {
        let mut transport = SseTransport::new();
        let error = transport.format_error("Something went wrong");
        
        assert!(error.contains("event: error"));
        assert!(error.contains("data: Something went wrong"));
    }

    #[test]
    fn test_sse_transport_format_ping() {
        let transport = SseTransport::new();
        let ping = transport.format_ping();
        
        assert!(ping.contains("event: ping"));
        assert!(ping.contains("data:"));
    }

    #[test]
    fn test_sse_transport_headers() {
        let headers = SseTransport::headers();
        
        assert!(headers.contains(&("Content-Type", "text/event-stream")));
        assert!(headers.contains(&("Cache-Control", "no-cache")));
        assert!(headers.contains(&("Connection", "keep-alive")));
    }

    #[test]
    fn test_parse_last_event_id() {
        assert_eq!(SseTransport::parse_last_event_id("42"), Some(42));
        assert_eq!(SseTransport::parse_last_event_id("  100  "), Some(100));
        assert_eq!(SseTransport::parse_last_event_id("invalid"), None);
    }

    #[test]
    fn test_sse_event_types() {
        assert_eq!(SseEventType::Message.as_str(), "message");
        assert_eq!(SseEventType::Endpoint.as_str(), "endpoint");
        assert_eq!(SseEventType::Error.as_str(), "error");
        assert_eq!(SseEventType::Ping.as_str(), "ping");
    }
}
