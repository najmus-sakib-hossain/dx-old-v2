//! Tests for the daemon pool

use super::*;
use std::path::PathBuf;

#[test]
fn test_daemon_config_default() {
    let config = DaemonConfig::default();
    assert!(config.pool_size > 0);
    assert_eq!(config.python_path, "python");
    assert_eq!(config.timeout, Duration::from_secs(60));
}

#[test]
fn test_daemon_config_builder() {
    let config = DaemonConfig::default()
        .with_pool_size(4)
        .with_python("python3")
        .with_timeout(Duration::from_secs(30))
        .with_preload(vec!["pytest".to_string()]);

    assert_eq!(config.pool_size, 4);
    assert_eq!(config.python_path, "python3");
    assert_eq!(config.timeout, Duration::from_secs(30));
    assert_eq!(config.preload_modules, vec!["pytest".to_string()]);
}

#[test]
fn test_worker_state() {
    let mut worker = PythonWorker::new(0);
    assert_eq!(worker.state, WorkerState::Idle);
    assert!(worker.is_available());

    worker.mark_busy();
    assert_eq!(worker.state, WorkerState::Busy);
    assert!(!worker.is_available());

    worker.mark_idle();
    assert_eq!(worker.state, WorkerState::Idle);
    assert!(worker.is_available());

    worker.mark_crashed();
    assert_eq!(worker.state, WorkerState::Crashed);
    assert!(!worker.is_available());
}

#[test]
fn test_test_case_creation() {
    let test = TestCase::new("test_example", "tests/test_example.py", 10);
    assert_eq!(test.name, "test_example");
    assert_eq!(test.file_path, PathBuf::from("tests/test_example.py"));
    assert_eq!(test.line_number, 10);
    assert!(test.class_name.is_none());
}

#[test]
fn test_test_case_with_class() {
    let test = TestCase::new("test_method", "tests/test_class.py", 20)
        .with_class("TestClass");
    assert_eq!(test.name, "test_method");
    assert_eq!(test.class_name, Some("TestClass".to_string()));
    assert_eq!(test.full_name(), "TestClass::test_method");
}

#[test]
fn test_test_result_pass() {
    let test_id = TestId::new(123, 10, 456);
    let result = TestResult::pass(test_id, Duration::from_millis(100));
    assert_eq!(result.test_id, test_id);
    assert_eq!(result.status, TestStatus::Pass);
    assert!(result.status.is_success());
    assert!(!result.status.is_failure());
}

#[test]
fn test_test_result_fail() {
    let test_id = TestId::new(123, 10, 456);
    let result = TestResult::fail(test_id, Duration::from_millis(100), "assertion failed");
    assert_eq!(result.status, TestStatus::Fail);
    assert!(!result.status.is_success());
    assert!(result.status.is_failure());
    assert_eq!(result.traceback, Some("assertion failed".to_string()));
}

#[test]
fn test_test_result_skip() {
    let test_id = TestId::new(123, 10, 456);
    let result = TestResult::skip(test_id, "not implemented");
    assert!(matches!(&result.status, TestStatus::Skip { reason } if reason == "not implemented"));
    assert!(result.status.is_success());
}

#[test]
fn test_test_result_error() {
    let test_id = TestId::new(123, 10, 456);
    let result = TestResult::error(test_id, "import error");
    assert!(matches!(&result.status, TestStatus::Error { message } if message == "import error"));
    assert!(result.status.is_failure());
}
