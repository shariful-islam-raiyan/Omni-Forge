pub mod adapter;
pub mod api_contract;
pub mod build_report;
pub mod component;
pub mod project;
pub mod project_lock;
pub mod test_report;

pub use adapter::{AdapterCapabilities, AdapterManifest};
pub use api_contract::{
    ApiContract, ApiInfo, ApiOperation, ApiRequest, ApiResponse, API_CONTRACT_SCHEMA_VERSION,
};
pub use build_report::{ArtifactRecord, BuildReport, CacheResult, TargetReport, TargetStatus};
pub use component::{
    ComponentImplementation, ComponentInterface, ComponentKind, ComponentManifest,
};
pub use project::{
    BuildConfig, FrameworkInfo, ProjectFile, ProjectInfo, ProjectMetadata, SecurityConfig,
    TargetConfig, TargetTestConfig, TestConfig,
};
pub use project_lock::{
    ProjectLock, CURRENT_PROJECT_SCHEMA_VERSION, PROJECT_LOCK_FILE_NAME,
    PROJECT_LOCK_SCHEMA_VERSION,
};
pub use test_report::{OverallTestStatus, TargetTestResult, TestReport, TestStatus};
