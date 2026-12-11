//! `execute` 시험 설정·폴더 조립 재료. 설정·작업 폴더·컨텍스트 묶음을 만듦.

use std::path::Path;
use std::path::PathBuf;

use snap_core::config::Config;
use snap_core::config::config_from_str;
use snap_core::tools::Approval;
use snap_core::tools::Approver;
use snap_core::tools::AsyncApprover;
use snap_core::tools::ToolContext;
use snap_core::tools::background::BackgroundList;
use tokio_util::sync::CancellationToken;

/// 항상 승인으로 답하는 승인자. 읽기 전용 도구 시험에는 승인이 필요 없음.
pub struct ApproveAll;

impl Approver for ApproveAll {
    fn approve(&self, _tool_name: &str, _action: &str) -> Approval {
        Approval::Approved
    }
}

/// 빈 설정 텍스트를 검증 규칙으로 거쳐 만듦.
#[allow(clippy::expect_used)]
pub fn config() -> Config {
    config_from_str("{}", Path::new("test-execute.jsonc")).expect("test config parses")
}

/// `agent` 값이 들어간 설정 텍스트로 만듦.
#[allow(clippy::expect_used)]
pub fn config_with(text: &str) -> Config {
    config_from_str(text, Path::new("test-execute.jsonc")).expect("test config parses")
}

/// 시험용 작업 폴더를 만들고 파일 하나를 미리 넣어 만듦.
#[allow(clippy::expect_used)]
pub fn working_dir_with_file(name: &str, content: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("snap-execute-{}", file_name_hash(name, content)));
    let _ = std::fs::create_dir_all(&dir);
    std::fs::write(dir.join(name), content).expect("test writes fixture file");
    dir
}

/// 이름과 내용으로 시험 폴더 이름을 정하는 짧은 표식.
fn file_name_hash(name: &str, content: &str) -> String {
    let mut sum = 0usize;
    for byte in name.bytes().chain(content.bytes()) {
        sum = sum.wrapping_add(usize::from(byte));
    }
    sum.to_string()
}

/// 작업 폴더·설정·승인자를 들고 있는 시험용 묶음. 목록도 함께 들어 감.
pub struct Kit {
    pub background: BackgroundList,
}

impl Kit {
    /// 빈 백그라운드 목록을 얹은 묶음을 만듦.
    pub fn new() -> Self {
        Self {
            background: BackgroundList::new(),
        }
    }

    /// 작업 폴더·설정·승인자 참조로 컨텍스트를 만듦.
    pub fn context<'a>(
        &'a self,
        working_dir: &'a Path,
        config: &'a Config,
        approver: &'a ApproveAll,
    ) -> ToolContext<'a> {
        ToolContext::new(
            working_dir,
            working_dir,
            config,
            approver,
            CancellationToken::new(),
            &self.background,
        )
    }

    /// 비동기 승인자를 얹은 컨텍스트. 승인 게이트 경로를 보는 시험이 씀.
    pub fn context_with_async<'a>(
        &'a self,
        working_dir: &'a Path,
        config: &'a Config,
        approver: &'a ApproveAll,
        async_approver: &'a dyn AsyncApprover,
    ) -> ToolContext<'a> {
        ToolContext::with_async_approver(
            working_dir,
            working_dir,
            config,
            approver,
            async_approver,
            CancellationToken::new(),
            &self.background,
        )
    }
}
