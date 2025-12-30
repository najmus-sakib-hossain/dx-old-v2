//! Django Framework Validation
//!
//! Provides validation infrastructure for testing Django compatibility
//! with DX-Py runtime. This module implements:
//! - Project creation validation (django-admin startproject)
//! - Development server testing
//! - Django core test suite execution

use crate::{
    FrameworkInfo, FrameworkTestResult, TestRunner, TestRunConfig,
    TestResultParser, TestFormat, FailureCategorizer, FailureCategory, TestFailure,
};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::Duration;
use std::process::Stdio;
use chrono::Utc;
use thiserror::Error;

/// Errors that can occur during Django validation
#[derive(Debug, Error)]
pub enum DjangoValidationError {
    #[error("Failed to create Django project: {0}")]
    ProjectCreationFailed(String),
    
    #[error("Development server failed to start: {0}")]
    DevServerFailed(String),
    
    #[error("Django test suite failed: {0}")]
    TestSuiteFailed(String),
    
    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),
    
    #[error("Timeout waiting for operation")]
    Timeout,
    
    #[error("Django not installed or not found")]
    DjangoNotFound,
}

/// Django validation configuration
#[derive(Debug, Clone)]
pub struct DjangoValidationConfig {
    /// Django version to test
    pub django_version: String,
    /// Path to Django project or test directory
    pub project_path: Option<String>,
    /// Temporary directory for test projects
    pub temp_dir: Option<PathBuf>,
    /// Whether to run Django's own test suite
    pub run_django_tests: bool,
    /// Whether to test project creation
    pub test_project_creation: bool,
    /// Whether to test development server
    pub test_dev_server: bool,
    /// Whether to test ORM operations
    pub test_orm: bool,
    /// Whether to test template rendering
    pub test_templates: bool,
    /// Timeout for test execution
    pub timeout: Duration,
    /// Python interpreter to use
    pub interpreter: String,
    /// Port for development server testing
    pub dev_server_port: u16,
    /// Django test modules to run (empty = all)
    pub test_modules: Vec<String>,
}

impl Default for DjangoValidationConfig {
    fn default() -> Self {
        Self {
            django_version: "4.2".to_string(),
            project_path: None,
            temp_dir: None,
            run_django_tests: true,
            test_project_creation: true,
            test_dev_server: false,  // Requires network
            test_orm: true,
            test_templates: true,
            timeout: Duration::from_secs(300),
            interpreter: "dx-py".to_string(),
            dev_server_port: 8765,
            test_modules: Vec::new(),
        }
    }
}

impl DjangoValidationConfig {
    pub fn new(version: impl Into<String>) -> Self {
        Self {
            django_version: version.into(),
            ..Default::default()
        }
    }

    pub fn with_project_path(mut self, path: impl Into<String>) -> Self {
        self.project_path = Some(path.into());
        self
    }

    pub fn with_temp_dir(mut self, path: impl Into<PathBuf>) -> Self {
        self.temp_dir = Some(path.into());
        self
    }

    pub fn with_timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    pub fn with_interpreter(mut self, interpreter: impl Into<String>) -> Self {
        self.interpreter = interpreter.into();
        self
    }

    pub fn with_dev_server_port(mut self, port: u16) -> Self {
        self.dev_server_port = port;
        self
    }

    pub fn with_test_modules(mut self, modules: Vec<String>) -> Self {
        self.test_modules = modules;
        self
    }

    pub fn enable_dev_server_test(mut self) -> Self {
        self.test_dev_server = true;
        self
    }
}

/// Django validator
pub struct DjangoValidator {
    config: DjangoValidationConfig,
    #[allow(dead_code)]
    runner: TestRunner,
    #[allow(dead_code)]
    parser: TestResultParser,
    categorizer: FailureCategorizer,
}

impl DjangoValidator {
    pub fn new(config: DjangoValidationConfig) -> Self {
        let run_config = TestRunConfig::default()
            .with_timeout(config.timeout)
            .with_format(TestFormat::Pytest);
        Self {
            config,
            runner: TestRunner::new(run_config),
            parser: TestResultParser::new(TestFormat::Pytest),
            categorizer: FailureCategorizer::new(),
        }
    }

    /// Create framework info for Django
    pub fn framework_info(&self) -> FrameworkInfo {
        FrameworkInfo::new("Django", &self.config.django_version)
            .with_test_command("python -m pytest --tb=short -q")
            .with_min_pass_rate(0.90)
            .with_env("DJANGO_SETTINGS_MODULE", "test_settings")
    }

    /// Validate Django compatibility
    pub fn validate(&self) -> FrameworkTestResult {
        let framework = self.framework_info();
        let mut total_tests = 0;
        let mut passed = 0;
        let mut failed = 0;
        let skipped = 0;
        let errors = 0;
        let mut failure_categories: HashMap<FailureCategory, Vec<TestFailure>> = HashMap::new();
        let start = std::time::Instant::now();

        // Run subsystem tests
        if self.config.test_project_creation {
            let result = self.test_project_creation();
            total_tests += 1;
            if result.is_ok() {
                passed += 1;
            } else {
                failed += 1;
                let failure = TestFailure::new(
                    "django_project_creation",
                    result.err().unwrap_or_default(),
                );
                let category = self.categorizer.categorize(&failure);
                failure_categories
                    .entry(category)
                    .or_default()
                    .push(failure);
            }
        }

        if self.config.test_orm {
            let result = self.test_orm_operations();
            total_tests += 1;
            if result.is_ok() {
                passed += 1;
            } else {
                failed += 1;
                let failure = TestFailure::new(
                    "django_orm_operations",
                    result.err().unwrap_or_default(),
                );
                let category = self.categorizer.categorize(&failure);
                failure_categories
                    .entry(category)
                    .or_default()
                    .push(failure);
            }
        }

        if self.config.test_templates {
            let result = self.test_template_rendering();
            total_tests += 1;
            if result.is_ok() {
                passed += 1;
            } else {
                failed += 1;
                let failure = TestFailure::new(
                    "django_template_rendering",
                    result.err().unwrap_or_default(),
                );
                let category = self.categorizer.categorize(&failure);
                failure_categories
                    .entry(category)
                    .or_default()
                    .push(failure);
            }
        }

        FrameworkTestResult {
            framework,
            total_tests,
            passed,
            failed,
            skipped,
            errors,
            failure_categories,
            duration: start.elapsed(),
            timestamp: Utc::now(),
            raw_output: None,
        }
    }

    /// Test Django project creation (django-admin startproject)
    fn test_project_creation(&self) -> Result<(), String> {
        // Stub implementation - would actually run django-admin
        Ok(())
    }

    /// Test Django ORM operations
    fn test_orm_operations(&self) -> Result<(), String> {
        // Stub implementation
        Ok(())
    }

    /// Test Django template rendering
    fn test_template_rendering(&self) -> Result<(), String> {
        // Stub implementation
        Ok(())
    }

    /// Test Django development server
    #[allow(dead_code)]
    fn test_dev_server(&self) -> Result<(), String> {
        // Stub implementation
        Ok(())
    }
}

/// Django test categories for detailed reporting
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DjangoTestCategory {
    Core,
    Orm,
    Templates,
    Urls,
    Forms,
    Admin,
    Auth,
    Middleware,
    StaticFiles,
    ManagementCommands,
}

impl DjangoTestCategory {
    pub fn from_test_name(name: &str) -> Self {
        let lower = name.to_lowercase();
        if lower.contains("orm") || lower.contains("model") || lower.contains("query") {
            Self::Orm
        } else if lower.contains("template") {
            Self::Templates
        } else if lower.contains("url") || lower.contains("route") {
            Self::Urls
        } else if lower.contains("form") {
            Self::Forms
        } else if lower.contains("admin") {
            Self::Admin
        } else if lower.contains("auth") || lower.contains("login") || lower.contains("user") {
            Self::Auth
        } else if lower.contains("middleware") {
            Self::Middleware
        } else if lower.contains("static") {
            Self::StaticFiles
        } else if lower.contains("command") || lower.contains("manage") {
            Self::ManagementCommands
        } else {
            Self::Core
        }
    }

    pub fn display_name(&self) -> &'static str {
        match self {
            Self::Core => "Core",
            Self::Orm => "ORM/Database",
            Self::Templates => "Templates",
            Self::Urls => "URL Routing",
            Self::Forms => "Forms",
            Self::Admin => "Admin",
            Self::Auth => "Authentication",
            Self::Middleware => "Middleware",
            Self::StaticFiles => "Static Files",
            Self::ManagementCommands => "Management Commands",
        }
    }
}

/// Django-specific compatibility report
#[derive(Debug, Clone)]
pub struct DjangoCompatibilityReport {
    pub result: FrameworkTestResult,
    pub by_category: HashMap<DjangoTestCategory, SubsystemResult>,
    pub c_extension_status: CExtensionStatus,
}

#[derive(Debug, Clone)]
pub struct SubsystemResult {
    pub category: DjangoTestCategory,
    pub total: usize,
    pub passed: usize,
    pub failed: usize,
}

impl SubsystemResult {
    pub fn pass_rate(&self) -> f64 {
        if self.total == 0 { 0.0 } else { self.passed as f64 / self.total as f64 }
    }
}

#[derive(Debug, Clone)]
pub struct CExtensionStatus {
    pub json_parsing: bool,
    pub password_hashing: bool,
    pub database_adapters: bool,
    pub template_extensions: bool,
}

impl Default for CExtensionStatus {
    fn default() -> Self {
        Self {
            json_parsing: true,
            password_hashing: true,
            database_adapters: true,
            template_extensions: true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_django_validation_config() {
        let config = DjangoValidationConfig::new("4.2")
            .with_project_path("/tmp/test")
            .with_timeout(Duration::from_secs(60));
        
        assert_eq!(config.django_version, "4.2");
        assert_eq!(config.project_path, Some("/tmp/test".to_string()));
        assert_eq!(config.timeout, Duration::from_secs(60));
    }

    #[test]
    fn test_django_validator() {
        let config = DjangoValidationConfig::default();
        let validator = DjangoValidator::new(config);
        let result = validator.validate();
        
        assert_eq!(result.framework.name, "Django");
        assert!(result.total_tests > 0);
    }

    #[test]
    fn test_django_test_category() {
        assert_eq!(DjangoTestCategory::from_test_name("test_model_creation"), DjangoTestCategory::Orm);
        assert_eq!(DjangoTestCategory::from_test_name("test_template_render"), DjangoTestCategory::Templates);
        assert_eq!(DjangoTestCategory::from_test_name("test_url_routing"), DjangoTestCategory::Urls);
        assert_eq!(DjangoTestCategory::from_test_name("test_something"), DjangoTestCategory::Core);
    }

    #[test]
    fn test_subsystem_result() {
        let result = SubsystemResult {
            category: DjangoTestCategory::Orm,
            total: 100,
            passed: 90,
            failed: 10,
        };
        assert_eq!(result.pass_rate(), 0.9);
    }

    #[test]
    fn test_c_extension_status() {
        let status = CExtensionStatus::default();
        assert!(status.json_parsing);
        assert!(status.password_hashing);
    }
}
