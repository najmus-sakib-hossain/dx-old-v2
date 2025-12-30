//! HBSP Streaming Protocol
//!
//! Hyper Binary Security Protocol for real-time finding emission.

use std::io::Write;
use std::net::SocketAddr;
use std::path::PathBuf;

/// HBSP packet header
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct HbspHeader {
    /// Magic bytes "DX"
    pub magic: [u8; 2],
    /// Protocol version
    pub version: u8,
    /// Finding type
    pub finding_type: u8,
    /// Payload length
    pub payload_len: u32,
}

impl HbspHeader {
    /// Create a new HBSP header
    pub fn new(finding_type: u8, payload_len: u32) -> Self {
        Self {
            magic: *b"DX",
            version: 1,
            finding_type,
            payload_len,
        }
    }

    /// Serialize header to bytes
    pub fn to_bytes(&self) -> [u8; 8] {
        let mut bytes = [0u8; 8];
        bytes[0..2].copy_from_slice(&self.magic);
        bytes[2] = self.version;
        bytes[3] = self.finding_type;
        bytes[4..8].copy_from_slice(&self.payload_len.to_le_bytes());
        bytes
    }
}

/// Finding types for HBSP
#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FindingType {
    Vulnerability = 0,
    Secret = 1,
    RuleViolation = 2,
    Score = 3,
}

/// Generic finding for streaming
#[derive(Debug, Clone)]
pub struct Finding {
    pub finding_type: FindingType,
    pub severity: u8,
    pub file_path: PathBuf,
    pub line_number: u32,
    pub message: String,
}

/// Stream output target
#[derive(Debug, Clone)]
pub enum StreamOutput {
    Terminal,
    File(PathBuf),
    Network(SocketAddr),
}

/// Streaming protocol implementation
pub struct StreamingProtocol {
    output: StreamOutput,
    buffer: Vec<u8>,
}

impl StreamingProtocol {
    /// Create a new streaming protocol
    pub fn new(output: StreamOutput) -> Self {
        Self {
            output,
            buffer: Vec::new(),
        }
    }

    /// Emit a finding immediately
    pub fn emit(&mut self, finding: Finding) -> std::io::Result<()> {
        let payload = self.serialize_finding(&finding);
        let header = HbspHeader::new(finding.finding_type as u8, payload.len() as u32);

        self.buffer.clear();
        self.buffer.extend_from_slice(&header.to_bytes());
        self.buffer.extend_from_slice(&payload);

        self.write_output()
    }

    /// Serialize finding to bytes
    fn serialize_finding(&self, finding: &Finding) -> Vec<u8> {
        // Simple serialization: severity + line_number + path_len + path + message
        let path_bytes = finding.file_path.to_string_lossy().as_bytes().to_vec();
        let msg_bytes = finding.message.as_bytes();

        let mut payload = Vec::new();
        payload.push(finding.severity);
        payload.extend_from_slice(&finding.line_number.to_le_bytes());
        payload.extend_from_slice(&(path_bytes.len() as u16).to_le_bytes());
        payload.extend_from_slice(&path_bytes);
        payload.extend_from_slice(&(msg_bytes.len() as u16).to_le_bytes());
        payload.extend_from_slice(msg_bytes);
        payload
    }

    /// Write buffer to output
    fn write_output(&self) -> std::io::Result<()> {
        match &self.output {
            StreamOutput::Terminal => {
                std::io::stdout().write_all(&self.buffer)?;
                std::io::stdout().flush()
            }
            StreamOutput::File(path) => {
                let mut file = std::fs::OpenOptions::new()
                    .create(true)
                    .append(true)
                    .open(path)?;
                file.write_all(&self.buffer)
            }
            StreamOutput::Network(_addr) => {
                // TODO: Implement network streaming
                Ok(())
            }
        }
    }

    /// Flush buffered findings
    pub fn flush(&mut self) -> std::io::Result<()> {
        self.buffer.clear();
        Ok(())
    }

    /// Set output target
    pub fn set_output(&mut self, output: StreamOutput) {
        self.output = output;
    }
}
