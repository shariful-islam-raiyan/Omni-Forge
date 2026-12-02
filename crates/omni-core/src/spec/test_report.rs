use serde::{Deserialize, Serialize};

pub const TEST_REPORT_SCHEMA_VERSION: &str = "omniforge.dev/test-report/v1";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TestStatus {
    /// The configured or auto-detected command ran and exited 0.
    Passed,
    /// The command ran and exited non-zero.
    Failed,
    /// The command was killed after exceeding its timeout.
    TimedOut,
    /// The command could not even be started (executable not found, etc).
    Error,
    /// No explicit test config and no recognized test convention for this
    /// target -- honestly reported, never silently counted as a pass.
    NoTestsFound,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TargetTestResult {
    pub target: String,
    pub status: TestStatus,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub command: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exit_code: Option<i32>,
    pub duration_ms: u64,
    /// How the command was decided: an explicit `test.targets.<name>`
    /// entry in rai.yaml, or an auto-detected convention (e.g. "cargo
    /// test" because a Cargo.toml was found). Lets a report reader tell
    /// the two apart without re-deriving it.
    pub source: String,
    #[serde(skip_serializing_if = "String::is_empty", default)]
    pub stdout_tail: String,
    #[serde(skip_serializing_if = "String::is_empty", default)]
    pub stderr_tail: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum OverallTestStatus {
    Passed,
    Failed,
    /// Every target reported `NoTestsFound` -- nothing actually ran.
    NoTestsFound,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectRef {
    pub name: String,
    pub version: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TestReport {
    pub schema: String,
    pub project: ProjectRef,
    pub timestamp: String,
    pub status: OverallTestStatus,
    pub targets: Vec<TargetTestResult>,
}

impl TestReport {
    pub fn new(project: ProjectRef, targets: Vec<TargetTestResult>) -> Self {
        let any_failed = targets.iter().any(|t| {
            matches!(
                t.status,
                TestStatus::Failed | TestStatus::TimedOut | TestStatus::Error
            )
        });
        let all_no_tests =
            !targets.is_empty() && targets.iter().all(|t| t.status == TestStatus::NoTestsFound);

        let status = if any_failed {
            OverallTestStatus::Failed
        } else if all_no_tests {
            OverallTestStatus::NoTestsFound
        } else {
            OverallTestStatus::Passed
        };

        Self {
            schema: TEST_REPORT_SCHEMA_VERSION.to_string(),
            project,
            timestamp: chrono::Utc::now().to_rfc3339(),
            status,
            targets,
        }
    }
}
