//! Expanded Agent Library
//!
//! Provides 15+ specialized AI agent personas for different development tasks,
//! matching and exceeding BMAD-METHOD capabilities.

mod builtin;
mod registry;

pub use builtin::*;
pub use registry::AgentRegistry;

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// A specialized AI agent with defined persona and capabilities
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Agent {
    /// Unique identifier for the agent
    pub id: String,
    /// Display name
    pub name: String,
    /// Professional title
    pub title: String,
    /// Icon/emoji for the agent
    pub icon: String,
    /// Agent's persona definition
    pub persona: AgentPersona,
    /// List of capabilities this agent has
    pub capabilities: Vec<String>,
    /// Workflows this agent can execute
    pub workflows: Vec<String>,
    /// Other agents this agent can delegate to
    pub delegates_to: Vec<String>,
    /// Whether this is a built-in agent
    #[serde(default)]
    pub builtin: bool,
}

/// Defines an agent's personality and behavior
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentPersona {
    /// The agent's role description
    pub role: String,
    /// Identity statement - who the agent is
    pub identity: String,
    /// Communication style
    pub communication_style: String,
    /// Core principles the agent follows
    pub principles: Vec<String>,
    /// Personality traits
    pub traits: Vec<String>,
}

impl Agent {
    /// Create a new agent with the given parameters
    pub fn new(
        id: impl Into<String>,
        name: impl Into<String>,
        title: impl Into<String>,
        icon: impl Into<String>,
        persona: AgentPersona,
    ) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            title: title.into(),
            icon: icon.into(),
            persona,
            capabilities: Vec::new(),
            workflows: Vec::new(),
            delegates_to: Vec::new(),
            builtin: false,
        }
    }

    /// Add a capability to this agent
    pub fn with_capability(mut self, capability: impl Into<String>) -> Self {
        self.capabilities.push(capability.into());
        self
    }

    /// Add multiple capabilities
    pub fn with_capabilities(mut self, capabilities: Vec<String>) -> Self {
        self.capabilities.extend(capabilities);
        self
    }

    /// Add a workflow this agent can execute
    pub fn with_workflow(mut self, workflow: impl Into<String>) -> Self {
        self.workflows.push(workflow.into());
        self
    }

    /// Add multiple workflows
    pub fn with_workflows(mut self, workflows: Vec<String>) -> Self {
        self.workflows.extend(workflows);
        self
    }

    /// Add an agent this agent can delegate to
    pub fn with_delegate(mut self, delegate: impl Into<String>) -> Self {
        self.delegates_to.push(delegate.into());
        self
    }

    /// Mark as built-in agent
    pub fn as_builtin(mut self) -> Self {
        self.builtin = true;
        self
    }

    /// Check if this agent has a specific capability
    pub fn has_capability(&self, capability: &str) -> bool {
        self.capabilities.iter().any(|c| c == capability)
    }

    /// Check if this agent can delegate to another agent
    pub fn can_delegate_to(&self, agent_id: &str) -> bool {
        self.delegates_to.iter().any(|d| d == agent_id)
    }
}

impl AgentPersona {
    /// Create a new agent persona
    pub fn new(
        role: impl Into<String>,
        identity: impl Into<String>,
        communication_style: impl Into<String>,
    ) -> Self {
        Self {
            role: role.into(),
            identity: identity.into(),
            communication_style: communication_style.into(),
            principles: Vec::new(),
            traits: Vec::new(),
        }
    }

    /// Add a principle
    pub fn with_principle(mut self, principle: impl Into<String>) -> Self {
        self.principles.push(principle.into());
        self
    }

    /// Add multiple principles
    pub fn with_principles(mut self, principles: Vec<String>) -> Self {
        self.principles.extend(principles);
        self
    }

    /// Add a trait
    pub fn with_trait(mut self, trait_: impl Into<String>) -> Self {
        self.traits.push(trait_.into());
        self
    }

    /// Add multiple traits
    pub fn with_traits(mut self, traits: Vec<String>) -> Self {
        self.traits.extend(traits);
        self
    }
}
