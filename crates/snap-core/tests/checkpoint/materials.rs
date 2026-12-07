//! 체크포인트 시험 재료. 임시 "작업 폴더"·"전역 저장소 기준 폴더"·컨텍스트 조립을 맡음.
//! 그림자 저장소 생성은 코드가 전역 경로에 맡고, 시험은 임시 기준 폴더만 주입한다.

use snap_core::config::Config;
use snap_core::config::config_dir_in;
use snap_core::config::config_from_str;
use snap_core::tools::AsyncApprover;
use snap_core::tools::CheckpointStore;
use snap_core::tools::CheckpointTool;
use snap_core::tools::ToolContext;
use snap_core::tools::ToolRegistry;
use snap_core::tools::background::BackgroundList;
use tokio_util::sync::CancellationToken;

/// 시험용 설정·승인자·백그라운드 목록·기준 폴더를 한곳에 모은 재료.
/// 컨텍스트 생성자가 모두 이 재료의 빌림을 향하므로 수명이 재료와 같아야 한다.
pub struct CheckpointMaterials {
    /// 임시 폴더를 들고 있는 값. 드롭으로 지워짐.
    _temp: tempfile::TempDir,

    /// 도구 실행에 쓰는 작업 폴더 경로.
    pub dir: std::path::PathBuf,

    /// 사용자 설정 폴더 경로(전역 저장소 기준으로도 쓰임).
    pub config_dir: std::path::PathBuf,

    /// 시험용 설정 값.
    config: Config,

    /// 로컬 승인자(항상 승인).
    approver: AlwaysAllow,

    /// 컨텍스트에 주입하는 백그라운드 목록.
    background: BackgroundList,
}

impl CheckpointMaterials {
    /// 빈 임시 작업 폴더와 설정·기준 폴더를 만듦.
    /// 실제 사용자 홈에는 손대지 않고 임시 폴더만 쓴다.
    #[allow(clippy::expect_used)]
    pub fn new() -> Self {
        let temp = tempfile::tempdir().expect("test creates temp folder");
        let root = temp.path();
        let dir = root.join("working");
        let config_dir = config_dir_in(root);
        std::fs::create_dir_all(&dir).expect("test creates working folder");
        std::fs::create_dir_all(&config_dir).expect("test creates config folder");
        // 제품 코드는 작업 폴더 경로를 정규화해서 해시를 정하므로,
        // 시험도 같은 정규화 경로를 써야 "코드가 계산한 저장소 폴더"와 일치한다.
        let dir = dir
            .canonicalize()
            .expect("test canonicalizes working folder");
        Self {
            _temp: temp,
            dir,
            config_dir,
            config: config(),
            approver: AlwaysAllow,
            background: BackgroundList::new(),
        }
    }

    /// 작업 폴더 안에 파일을 씀.
    #[allow(clippy::expect_used)]
    pub fn write(&self, name: &str, content: &str) {
        std::fs::write(self.dir.join(name), content).expect("test writes file");
    }

    /// 작업 폴더 안 파일 내용을 읽음.
    #[allow(clippy::expect_used)]
    pub fn read(&self, name: &str) -> String {
        std::fs::read_to_string(self.dir.join(name)).expect("test reads file")
    }

    /// 그림자 저장소가 실제로 생기는 "전역 기준 폴더" 경로.
    /// 제품에서 이 자리가 사용자 홈 아래 전역 경로이고, 시험은 임시 폴더다.
    #[must_use]
    pub fn global_root(&self) -> std::path::PathBuf {
        snap_core::config::checkpoint_paths::global_root_in(&self.config_dir)
    }

    /// 이 프로젝트의 그림자 저장소 폴더 경로(코드가 계산한 것과 같은 규칙).
    #[must_use]
    pub fn project_store_dir(&self) -> std::path::PathBuf {
        snap_core::config::checkpoint_paths::project_store_dir_in(&self.global_root(), &self.dir)
    }

    /// 작업 폴더 안에 "프로젝트 `git` 저장소" 모의를 만든다.
    /// 무접촉 회귀 시험이 프로젝트 저장소가 있어도 코드가 만지지 않는지 확인하는 데 쓴다.
    #[allow(clippy::expect_used)]
    pub fn init_project_repo(&self) {
        let output = std::process::Command::new("git")
            .args(["init", "-q"])
            .current_dir(&self.dir)
            .output()
            .expect("test runs git init");
        assert!(output.status.success(), "git init succeeds in temp folder");
    }

    /// 프로젝트 저장소의 인덱스 파일 사본을 미리 읽어 비교용으로 돌려줌.
    #[allow(clippy::expect_used)]
    pub fn project_index_bytes(&self) -> Vec<u8> {
        std::fs::read(self.dir.join(".git").join("index")).expect("test reads project index")
    }

    /// 프로젝트 저장소 `HEAD` 내용을 문자열로 읽음.
    #[allow(clippy::expect_used)]
    pub fn project_head_text(&self) -> String {
        std::fs::read_to_string(self.dir.join(".git").join("HEAD"))
            .expect("test reads project HEAD")
    }

    /// 체크포인트 목록이 주입된 컨텍스트. 승인자는 로컬 항상 승인.
    pub fn context_with<'a>(&'a self, store: &'a CheckpointStore) -> ToolContext<'a> {
        ToolContext::with_checkpoints(
            &self.dir,
            &self.config_dir,
            &self.config,
            &self.approver,
            CancellationToken::new(),
            &self.background,
            store,
        )
    }

    /// 체크포인트 목록과 비동기 승인자가 주입된 컨텍스트.
    pub fn context_with_async<'a>(
        &'a self,
        store: &'a CheckpointStore,
        async_approver: &'a dyn AsyncApprover,
    ) -> ToolContext<'a> {
        ToolContext::with_async_approver_and_checkpoints(
            &self.dir,
            &self.config_dir,
            &self.config,
            &self.approver,
            async_approver,
            CancellationToken::new(),
            &self.background,
            store,
        )
    }
}

/// 시험용 설정. 빈 객체 텍스트를 검증 규칙으로 거쳐 만듦.
#[allow(clippy::expect_used)]
fn config() -> Config {
    config_from_str("{}", std::path::Path::new("snap.jsonc")).expect("test config parses")
}

/// `checkpoint` 도구가 등록된 시험용 등록 목록.
#[allow(clippy::expect_used)]
pub fn registry_with_checkpoint() -> ToolRegistry {
    let mut registry = ToolRegistry::new();
    registry
        .register(Box::new(CheckpointTool))
        .expect("test registers checkpoint tool");
    registry
}

/// `checkpoint` 되돌리기 호출 하나. 인자 JSON 원문으로 만듦.
pub fn restore_call() -> snap_core::agent::RecordedToolCall {
    let arguments = serde_json::json!({"action": "restore"}).to_string();
    snap_core::agent::RecordedToolCall::new(None, "checkpoint", &arguments)
}

/// 항상 승인으로 답하는 로컬 승인자.
struct AlwaysAllow;

impl snap_core::tools::Approver for AlwaysAllow {
    fn approve(&self, _tool_name: &str, _action: &str) -> snap_core::tools::Approval {
        snap_core::tools::Approval::Approved
    }
}
