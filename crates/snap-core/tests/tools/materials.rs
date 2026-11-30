//! 도구 골격 시험 재료. 가짜 도구·가짜 승인자·설정.

use std::path::Path;
use std::path::PathBuf;

use serde_json::Value;
use serde_json::json;

use snap_core::config::Config;
use snap_core::config::config_from_str;
use snap_core::tools::Approval;
use snap_core::tools::Approver;
use snap_core::tools::Tool;
use snap_core::tools::ToolContext;
use snap_core::tools::ToolOutcome;

/// 가짜 도구. 이름과 쓰기 여부, 결과를 정해서 채움.
pub struct FakeTool {
    /// 시험이 정한 도구 이름.
    pub name: String,

    /// 시험이 정한 쓰기·실행 여부.
    pub writes: bool,

    /// 시험이 정한 실행 결과.
    pub outcome: ToolOutcome,
}

impl FakeTool {
    /// 쓰기 여부와 결과를 정해 가짜 도구를 만듦.
    pub fn new(name: &str, writes: bool, outcome: ToolOutcome) -> Self {
        Self {
            name: name.to_owned(),
            writes,
            outcome,
        }
    }
}

impl Tool for FakeTool {
    fn name(&self) -> &str {
        &self.name
    }

    fn description(&self) -> &str {
        "시험용 가짜 도구"
    }

    fn schema(&self) -> Value {
        json!({"type": "object", "properties": {"path": {"type": "string"}}})
    }

    fn executes_writes(&self) -> bool {
        self.writes
    }

    fn execute(&self, _context: &ToolContext<'_>, _arguments: &Value) -> ToolOutcome {
        self.outcome.clone()
    }
}

/// 가짜 승인자. 정한 승인 결과만 돌려줌.
pub struct StaticApprover {
    /// 시험이 정한 승인 결과.
    pub approval: Approval,
}

impl StaticApprover {
    /// 정한 승인 결과로 확인하는 승인자.
    pub const fn new(approval: Approval) -> Self {
        Self { approval }
    }
}

impl Approver for StaticApprover {
    fn approve(&self, _tool_name: &str, _action: &str) -> Approval {
        self.approval
    }
}

/// 시험용 설정. 빈 객체 텍스트를 검증 규칙으로 거쳐 만듦.
#[allow(clippy::expect_used)]
pub fn config() -> Config {
    config_from_str("{}", Path::new("test-snap.jsonc")).expect("test config parses")
}

/// 시험용 승인자. 승인으로 고정.
pub const fn approver() -> StaticApprover {
    StaticApprover::new(Approval::Approved)
}

/// 빈 성공 결과. 도구 결과 생성을 쓰지 않고 만듦.
pub const fn empty_success() -> ToolOutcome {
    ToolOutcome::Success {
        content: String::new(),
    }
}

/// 시험용 작업 폴더. 저장소 루트 기준 임시 폴더 경로.
pub fn test_dir() -> PathBuf {
    std::env::temp_dir().join("snap-tools-test")
}

/// 시험용 사용자 설정 폴더. 작업 폴더와 같은 부모 아래에 두는 경로.
pub fn test_config_dir() -> PathBuf {
    test_dir()
        .parent()
        .map(|parent| parent.join("snap-tools-config-test"))
        .unwrap_or_else(|| std::env::temp_dir().join("snap-tools-config-test"))
}
