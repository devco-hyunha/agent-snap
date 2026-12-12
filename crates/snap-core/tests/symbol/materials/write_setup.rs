//! 쓰기 도구 승인 시험 재료 조립. 쓰기 컨텍스트·호출·등록 목록을 한곳에서 조립.
//! 체크포인트 기록은 임시 설정 폴더 아래 그림자 저장소를 쓰므로 실제 홈에는 영향이 없음.

use serde_json::Value;
use snap_core::config::Config;
use snap_core::tools::AsyncApprover;
use snap_core::tools::CheckpointStore;
use snap_core::tools::RenameSymbol;
use snap_core::tools::ReplaceSymbol;
use snap_core::tools::ToolRegistry;

use crate::materials::Workspace;

/// 쓰기 도구 2종이 등록된 등록 목록.
#[allow(clippy::expect_used)]
pub fn write_symbol_registry() -> ToolRegistry {
    let mut registry = ToolRegistry::new();
    registry
        .register(Box::new(ReplaceSymbol))
        .expect("test registers replace_symbol");
    registry
        .register(Box::new(RenameSymbol))
        .expect("test registers rename_symbol");
    registry
}

/// 쓰기 도구 호출 하나. 인자 JSON 값으로 만듦.
pub fn write_call(name: &str, arguments: Value) -> snap_core::agent::RecordedToolCall {
    snap_core::agent::RecordedToolCall::new(None, name, &arguments.to_string())
}

impl Workspace {
    /// 쓰기 도구 승인 경로를 타는 컨텍스트를 만듦. 비동기 승인자가 주입됨.
    pub fn context_with_approver<'a>(
        &'a self,
        config: &'a Config,
        async_approver: &'a dyn AsyncApprover,
    ) -> snap_core::tools::ToolContext<'a> {
        snap_core::tools::ToolContext::with_async_approver(
            &self.dir,
            &self.config_dir,
            config,
            &super::setup::ApproveAlways,
            async_approver,
            tokio_util::sync::CancellationToken::new(),
            &self.background,
        )
    }

    /// 체크포인트 목록과 비동기 승인자가 주입된 컨텍스트.
    pub fn context_with_checkpoint<'a>(
        &'a self,
        config: &'a Config,
        async_approver: &'a dyn AsyncApprover,
        store: &'a CheckpointStore,
    ) -> snap_core::tools::ToolContext<'a> {
        snap_core::tools::ToolContext::with_async_approver_and_checkpoints(
            &self.dir,
            &self.config_dir,
            config,
            &super::setup::ApproveAlways,
            async_approver,
            tokio_util::sync::CancellationToken::new(),
            &self.background,
            store,
        )
    }
}
