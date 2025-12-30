//! Binary Dependency Graph (BDG)
//!
//! Flat binary array representation of dependency trees.

use crate::error::{Result, SecurityError};
use std::path::Path;

/// Dependency node flags
pub mod flags {
    /// Node is vulnerable
    pub const VULNERABLE: u8 = 0b0000_0001;
    /// Node is a dev dependency
    pub const DEV_DEP: u8 = 0b0000_0010;
    /// Node is optional
    pub const OPTIONAL: u8 = 0b0000_0100;
}

/// Node in the binary dependency graph
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DepNode {
    /// Unique node identifier
    pub id: u32,
    /// Version encoded as u32
    pub version: u32,
    /// Parent node ID (0 for root)
    pub parent: u32,
    /// Flags (bit 0: vulnerable, bit 1: dev-dep, etc.)
    pub flags: u8,
}

impl DepNode {
    /// Check if node is marked vulnerable
    pub fn is_vulnerable(&self) -> bool {
        self.flags & flags::VULNERABLE != 0
    }

    /// Mark node as vulnerable
    pub fn set_vulnerable(&mut self) {
        self.flags |= flags::VULNERABLE;
    }
}

/// Binary Dependency Graph
pub struct BinaryDependencyGraph {
    nodes: Vec<DepNode>,
    /// Package names indexed by node ID
    names: Vec<String>,
}

impl BinaryDependencyGraph {
    /// Create a new empty graph
    pub fn new() -> Self {
        Self {
            nodes: Vec::new(),
            names: Vec::new(),
        }
    }

    /// Parse lockfile into binary graph
    pub fn from_lockfile(&mut self, path: &Path) -> Result<()> {
        let content = std::fs::read_to_string(path)?;

        if path.ends_with("Cargo.lock") {
            self.parse_cargo_lock(&content)
        } else if path.ends_with("package-lock.json") {
            self.parse_package_lock(&content)
        } else {
            Err(SecurityError::LockfileParseError(
                "Unknown lockfile format".to_string(),
            ))
        }
    }

    /// Parse Cargo.lock format
    fn parse_cargo_lock(&mut self, _content: &str) -> Result<()> {
        // TODO: Implement Cargo.lock parsing
        Ok(())
    }

    /// Parse package-lock.json format
    fn parse_package_lock(&mut self, _content: &str) -> Result<()> {
        // TODO: Implement package-lock.json parsing
        Ok(())
    }

    /// Propagate vulnerability flags using bitwise OR
    pub fn propagate_vulnerabilities(&mut self) {
        // Build parent-child relationships
        let node_count = self.nodes.len();
        let mut children: Vec<Vec<usize>> = vec![Vec::new(); node_count];

        for (idx, node) in self.nodes.iter().enumerate() {
            if node.parent > 0 && (node.parent as usize) < node_count {
                children[node.parent as usize].push(idx);
            }
        }

        // Propagate from vulnerable nodes to children using BFS
        let mut queue: Vec<usize> = self
            .nodes
            .iter()
            .enumerate()
            .filter(|(_, n)| n.is_vulnerable())
            .map(|(i, _)| i)
            .collect();

        while let Some(idx) = queue.pop() {
            for &child_idx in &children[idx] {
                if !self.nodes[child_idx].is_vulnerable() {
                    self.nodes[child_idx].set_vulnerable();
                    queue.push(child_idx);
                }
            }
        }
    }

    /// Get all vulnerable nodes
    pub fn vulnerable_nodes(&self) -> Vec<&DepNode> {
        self.nodes.iter().filter(|n| n.is_vulnerable()).collect()
    }

    /// Get node count
    pub fn node_count(&self) -> usize {
        self.nodes.len()
    }

    /// Add a node to the graph
    pub fn add_node(&mut self, name: String, version: u32, parent: u32, flags: u8) -> u32 {
        let id = self.nodes.len() as u32;
        self.nodes.push(DepNode {
            id,
            version,
            parent,
            flags,
        });
        self.names.push(name);
        id
    }

    /// Get node by ID
    pub fn get_node(&self, id: u32) -> Option<&DepNode> {
        self.nodes.get(id as usize)
    }

    /// Get all nodes
    pub fn nodes(&self) -> &[DepNode] {
        &self.nodes
    }
}

impl Default for BinaryDependencyGraph {
    fn default() -> Self {
        Self::new()
    }
}
