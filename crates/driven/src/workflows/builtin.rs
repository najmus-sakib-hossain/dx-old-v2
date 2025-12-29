//! Built-in Workflow Definitions
//!
//! Provides 30+ guided workflows matching BMAD-METHOD capabilities.

use super::{Workflow, WorkflowPhase, WorkflowStep};

/// Get all built-in workflows
pub fn all_workflows() -> Vec<Workflow> {
    let mut workflows = Vec::new();
    
    // Analysis Phase (4)
    workflows.extend(analysis_workflows());
    
    // Planning Phase (4)
    workflows.extend(planning_workflows());
    
    // Solutioning Phase (4)
    workflows.extend(solutioning_workflows());
    
    // Implementation Phase (5)
    workflows.extend(implementation_workflows());
    
    // Quick Flow (3)
    workflows.extend(quick_flow_workflows());
    
    // Testing (3)
    workflows.extend(testing_workflows());
    
    // Documentation (2)
    workflows.extend(documentation_workflows());
    
    // DevOps (2)
    workflows.extend(devops_workflows());
    
    // Additional workflows (7+)
    workflows.extend(additional_workflows());
    
    workflows
}

/// Analysis phase workflows
pub fn analysis_workflows() -> Vec<Workflow> {
    vec![
        brainstorming(),
        research(),
        product_brief(),
        competitive_analysis(),
    ]
}

/// Planning phase workflows
pub fn planning_workflows() -> Vec<Workflow> {
    vec![
        prd(),
        ux_design(),
        tech_spec(),
        api_design(),
    ]
}

/// Solutioning phase workflows
pub fn solutioning_workflows() -> Vec<Workflow> {
    vec![
        architecture(),
        epics_and_stories(),
        implementation_readiness(),
        data_model(),
    ]
}

/// Implementation phase workflows
pub fn implementation_workflows() -> Vec<Workflow> {
    vec![
        sprint_planning(),
        dev_story(),
        code_review(),
        retrospective(),
        sprint_status(),
    ]
}

/// Quick Flow workflows
pub fn quick_flow_workflows() -> Vec<Workflow> {
    vec![
        quick_bug_fix(),
        quick_feature(),
        quick_refactor(),
    ]
}

/// Testing workflows
pub fn testing_workflows() -> Vec<Workflow> {
    vec![
        test_design(),
        test_automation(),
        test_review(),
    ]
}

/// Documentation workflows
pub fn documentation_workflows() -> Vec<Workflow> {
    vec![
        document_project(),
        api_documentation(),
    ]
}

/// DevOps workflows
pub fn devops_workflows() -> Vec<Workflow> {
    vec![
        ci_setup(),
        deployment(),
    ]
}

/// Additional workflows
pub fn additional_workflows() -> Vec<Workflow> {
    vec![
        security_review(),
        performance_review(),
        onboarding(),
        tech_debt(),
        migration(),
        incident_response(),
        release_planning(),
    ]
}

// ============ Analysis Phase ============

pub fn brainstorming() -> Workflow {
    Workflow::new(
        "brainstorming",
        "Brainstorming",
        WorkflowPhase::Analysis,
        "Generate and explore ideas for a new feature or product",
    )
    .with_step(
        WorkflowStep::new("define-problem", "Define the Problem", "Clearly articulate the problem to solve", "analyst")
            .with_actions(vec![
                "Identify the core problem".to_string(),
                "Define success criteria".to_string(),
                "List constraints and assumptions".to_string(),
            ])
    )
    .with_step(
        WorkflowStep::new("generate-ideas", "Generate Ideas", "Brainstorm potential solutions", "analyst")
            .with_actions(vec![
                "List all possible solutions".to_string(),
                "Encourage wild ideas".to_string(),
                "Build on others' ideas".to_string(),
            ])
    )
    .with_step(
        WorkflowStep::new("evaluate-ideas", "Evaluate Ideas", "Assess and prioritize ideas", "analyst")
            .with_actions(vec![
                "Score ideas against criteria".to_string(),
                "Identify pros and cons".to_string(),
                "Select top candidates".to_string(),
            ])
            .as_checkpoint()
    )
    .as_builtin()
}

pub fn research() -> Workflow {
    Workflow::new(
        "research",
        "Research",
        WorkflowPhase::Analysis,
        "Conduct research to inform product decisions",
    )
    .with_step(
        WorkflowStep::new("define-questions", "Define Research Questions", "Identify what we need to learn", "analyst")
            .with_actions(vec![
                "List key questions".to_string(),
                "Prioritize by impact".to_string(),
                "Define research methods".to_string(),
            ])
    )
    .with_step(
        WorkflowStep::new("gather-data", "Gather Data", "Collect relevant information", "analyst")
            .with_actions(vec![
                "Review existing documentation".to_string(),
                "Analyze competitors".to_string(),
                "Interview stakeholders".to_string(),
            ])
    )
    .with_step(
        WorkflowStep::new("synthesize", "Synthesize Findings", "Analyze and summarize research", "analyst")
            .with_actions(vec![
                "Identify patterns and themes".to_string(),
                "Draw conclusions".to_string(),
                "Make recommendations".to_string(),
            ])
            .as_checkpoint()
    )
    .as_builtin()
}

pub fn product_brief() -> Workflow {
    Workflow::new(
        "product-brief",
        "Product Brief",
        WorkflowPhase::Analysis,
        "Create a concise product brief",
    )
    .with_step(
        WorkflowStep::new("vision", "Define Vision", "Articulate the product vision", "pm")
            .with_actions(vec![
                "Write vision statement".to_string(),
                "Define target users".to_string(),
                "Identify key benefits".to_string(),
            ])
    )
    .with_step(
        WorkflowStep::new("scope", "Define Scope", "Outline what's in and out of scope", "pm")
            .with_actions(vec![
                "List core features".to_string(),
                "Define MVP boundaries".to_string(),
                "Identify future phases".to_string(),
            ])
    )
    .with_step(
        WorkflowStep::new("success-metrics", "Define Success Metrics", "How we'll measure success", "pm")
            .with_actions(vec![
                "Define KPIs".to_string(),
                "Set targets".to_string(),
                "Plan measurement approach".to_string(),
            ])
            .as_checkpoint()
    )
    .as_builtin()
}

pub fn competitive_analysis() -> Workflow {
    Workflow::new(
        "competitive-analysis",
        "Competitive Analysis",
        WorkflowPhase::Analysis,
        "Analyze competitors and market positioning",
    )
    .with_step(
        WorkflowStep::new("identify-competitors", "Identify Competitors", "List direct and indirect competitors", "analyst")
            .with_actions(vec![
                "Research market landscape".to_string(),
                "Categorize competitors".to_string(),
                "Prioritize for analysis".to_string(),
            ])
    )
    .with_step(
        WorkflowStep::new("analyze-features", "Analyze Features", "Compare feature sets", "analyst")
            .with_actions(vec![
                "Create feature matrix".to_string(),
                "Identify gaps and opportunities".to_string(),
                "Note unique differentiators".to_string(),
            ])
    )
    .with_step(
        WorkflowStep::new("positioning", "Define Positioning", "Determine market positioning", "pm")
            .with_actions(vec![
                "Identify unique value proposition".to_string(),
                "Define competitive advantages".to_string(),
                "Create positioning statement".to_string(),
            ])
            .as_checkpoint()
    )
    .as_builtin()
}


// ============ Planning Phase ============

pub fn prd() -> Workflow {
    Workflow::new(
        "prd",
        "Product Requirements Document",
        WorkflowPhase::Planning,
        "Create a comprehensive PRD",
    )
    .with_step(
        WorkflowStep::new("overview", "Write Overview", "Document product overview", "pm")
            .with_actions(vec![
                "Write executive summary".to_string(),
                "Define problem statement".to_string(),
                "List objectives".to_string(),
            ])
    )
    .with_step(
        WorkflowStep::new("requirements", "Define Requirements", "Document functional requirements", "pm")
            .with_actions(vec![
                "Write user stories".to_string(),
                "Define acceptance criteria".to_string(),
                "Prioritize requirements".to_string(),
            ])
    )
    .with_step(
        WorkflowStep::new("non-functional", "Non-Functional Requirements", "Document NFRs", "architect")
            .with_actions(vec![
                "Define performance requirements".to_string(),
                "Define security requirements".to_string(),
                "Define scalability requirements".to_string(),
            ])
    )
    .with_step(
        WorkflowStep::new("review", "Review PRD", "Get stakeholder approval", "pm")
            .with_actions(vec![
                "Share with stakeholders".to_string(),
                "Collect feedback".to_string(),
                "Finalize document".to_string(),
            ])
            .as_checkpoint()
    )
    .as_builtin()
}

pub fn ux_design() -> Workflow {
    Workflow::new(
        "ux-design",
        "UX Design",
        WorkflowPhase::Planning,
        "Design user experience and interface",
    )
    .with_step(
        WorkflowStep::new("user-research", "User Research", "Understand user needs", "ux-designer")
            .with_actions(vec![
                "Create user personas".to_string(),
                "Map user journeys".to_string(),
                "Identify pain points".to_string(),
            ])
    )
    .with_step(
        WorkflowStep::new("wireframes", "Create Wireframes", "Design low-fidelity wireframes", "ux-designer")
            .with_actions(vec![
                "Sketch key screens".to_string(),
                "Define information architecture".to_string(),
                "Plan navigation flow".to_string(),
            ])
    )
    .with_step(
        WorkflowStep::new("prototype", "Build Prototype", "Create interactive prototype", "ux-designer")
            .with_actions(vec![
                "Build clickable prototype".to_string(),
                "Add interactions".to_string(),
                "Prepare for testing".to_string(),
            ])
    )
    .with_step(
        WorkflowStep::new("validate", "Validate Design", "Test with users", "ux-designer")
            .with_actions(vec![
                "Conduct usability testing".to_string(),
                "Gather feedback".to_string(),
                "Iterate on design".to_string(),
            ])
            .as_checkpoint()
    )
    .as_builtin()
}

pub fn tech_spec() -> Workflow {
    Workflow::new(
        "tech-spec",
        "Technical Specification",
        WorkflowPhase::Planning,
        "Create detailed technical specification",
    )
    .with_step(
        WorkflowStep::new("overview", "Technical Overview", "Document technical approach", "architect")
            .with_actions(vec![
                "Describe solution approach".to_string(),
                "List technologies".to_string(),
                "Identify dependencies".to_string(),
            ])
    )
    .with_step(
        WorkflowStep::new("design", "Detailed Design", "Document component design", "architect")
            .with_actions(vec![
                "Design components".to_string(),
                "Define interfaces".to_string(),
                "Document data flow".to_string(),
            ])
    )
    .with_step(
        WorkflowStep::new("risks", "Risk Assessment", "Identify and mitigate risks", "architect")
            .with_actions(vec![
                "List technical risks".to_string(),
                "Define mitigation strategies".to_string(),
                "Plan contingencies".to_string(),
            ])
    )
    .with_step(
        WorkflowStep::new("review", "Technical Review", "Get technical approval", "architect")
            .with_actions(vec![
                "Review with team".to_string(),
                "Address concerns".to_string(),
                "Finalize spec".to_string(),
            ])
            .as_checkpoint()
    )
    .as_builtin()
}

pub fn api_design() -> Workflow {
    Workflow::new(
        "api-design",
        "API Design",
        WorkflowPhase::Planning,
        "Design RESTful or GraphQL API",
    )
    .with_step(
        WorkflowStep::new("resources", "Define Resources", "Identify API resources", "architect")
            .with_actions(vec![
                "List resources".to_string(),
                "Define relationships".to_string(),
                "Plan URL structure".to_string(),
            ])
    )
    .with_step(
        WorkflowStep::new("endpoints", "Design Endpoints", "Define API endpoints", "architect")
            .with_actions(vec![
                "Define CRUD operations".to_string(),
                "Specify request/response formats".to_string(),
                "Document error handling".to_string(),
            ])
    )
    .with_step(
        WorkflowStep::new("security", "Security Design", "Plan API security", "security")
            .with_actions(vec![
                "Define authentication".to_string(),
                "Plan authorization".to_string(),
                "Document rate limiting".to_string(),
            ])
    )
    .with_step(
        WorkflowStep::new("documentation", "API Documentation", "Create API docs", "tech-writer")
            .with_actions(vec![
                "Write OpenAPI spec".to_string(),
                "Add examples".to_string(),
                "Generate documentation".to_string(),
            ])
            .as_checkpoint()
    )
    .as_builtin()
}

// ============ Solutioning Phase ============

pub fn architecture() -> Workflow {
    Workflow::new(
        "architecture",
        "Architecture Design",
        WorkflowPhase::Solutioning,
        "Design system architecture",
    )
    .with_step(
        WorkflowStep::new("context", "System Context", "Define system boundaries", "architect")
            .with_actions(vec![
                "Identify external systems".to_string(),
                "Define integration points".to_string(),
                "Document data flows".to_string(),
            ])
    )
    .with_step(
        WorkflowStep::new("containers", "Container Design", "Design high-level components", "architect")
            .with_actions(vec![
                "Identify containers".to_string(),
                "Define responsibilities".to_string(),
                "Plan communication".to_string(),
            ])
    )
    .with_step(
        WorkflowStep::new("components", "Component Design", "Design internal components", "architect")
            .with_actions(vec![
                "Break down containers".to_string(),
                "Define interfaces".to_string(),
                "Plan dependencies".to_string(),
            ])
    )
    .with_step(
        WorkflowStep::new("decisions", "Architecture Decisions", "Document ADRs", "architect")
            .with_actions(vec![
                "Document key decisions".to_string(),
                "Explain rationale".to_string(),
                "Note alternatives considered".to_string(),
            ])
            .as_checkpoint()
    )
    .as_builtin()
}

pub fn epics_and_stories() -> Workflow {
    Workflow::new(
        "epics-and-stories",
        "Epics and Stories",
        WorkflowPhase::Solutioning,
        "Break down work into epics and user stories",
    )
    .with_step(
        WorkflowStep::new("epics", "Define Epics", "Create high-level epics", "pm")
            .with_actions(vec![
                "Identify major features".to_string(),
                "Group related functionality".to_string(),
                "Prioritize epics".to_string(),
            ])
    )
    .with_step(
        WorkflowStep::new("stories", "Write User Stories", "Break epics into stories", "pm")
            .with_actions(vec![
                "Write user stories".to_string(),
                "Define acceptance criteria".to_string(),
                "Estimate complexity".to_string(),
            ])
    )
    .with_step(
        WorkflowStep::new("refine", "Refine Backlog", "Groom and prioritize", "scrum-master")
            .with_actions(vec![
                "Review with team".to_string(),
                "Clarify requirements".to_string(),
                "Update estimates".to_string(),
            ])
            .as_checkpoint()
    )
    .as_builtin()
}

pub fn implementation_readiness() -> Workflow {
    Workflow::new(
        "implementation-readiness",
        "Implementation Readiness",
        WorkflowPhase::Solutioning,
        "Ensure team is ready to implement",
    )
    .with_step(
        WorkflowStep::new("checklist", "Readiness Checklist", "Verify prerequisites", "scrum-master")
            .with_actions(vec![
                "Check requirements clarity".to_string(),
                "Verify design completeness".to_string(),
                "Confirm resource availability".to_string(),
            ])
    )
    .with_step(
        WorkflowStep::new("environment", "Environment Setup", "Prepare development environment", "devops")
            .with_actions(vec![
                "Set up repositories".to_string(),
                "Configure CI/CD".to_string(),
                "Prepare test environments".to_string(),
            ])
    )
    .with_step(
        WorkflowStep::new("kickoff", "Sprint Kickoff", "Start implementation", "scrum-master")
            .with_actions(vec![
                "Review sprint goals".to_string(),
                "Assign initial tasks".to_string(),
                "Set communication cadence".to_string(),
            ])
            .as_checkpoint()
    )
    .as_builtin()
}

pub fn data_model() -> Workflow {
    Workflow::new(
        "data-model",
        "Data Model Design",
        WorkflowPhase::Solutioning,
        "Design database schema and data model",
    )
    .with_step(
        WorkflowStep::new("entities", "Define Entities", "Identify data entities", "data-engineer")
            .with_actions(vec![
                "List entities".to_string(),
                "Define attributes".to_string(),
                "Identify relationships".to_string(),
            ])
    )
    .with_step(
        WorkflowStep::new("schema", "Design Schema", "Create database schema", "data-engineer")
            .with_actions(vec![
                "Design tables".to_string(),
                "Define indexes".to_string(),
                "Plan partitioning".to_string(),
            ])
    )
    .with_step(
        WorkflowStep::new("migration", "Migration Strategy", "Plan data migration", "data-engineer")
            .with_actions(vec![
                "Design migration scripts".to_string(),
                "Plan rollback strategy".to_string(),
                "Test migration".to_string(),
            ])
            .as_checkpoint()
    )
    .as_builtin()
}
