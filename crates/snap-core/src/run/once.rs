//! 단발 실행 창구. 설정·과제 원문·작업 폴더로 루프를 한 번 돌림.
//! 모델 선택 경로로 대상을 고르고, 규범 본문과 프로젝트 규칙을 함께 채워 루프 입력을 만듦.

use std::path::Path;

use crate::agent::AgentLoop;
use crate::agent::LoopOutcome;
use crate::config::read_credentials;
use crate::config::resolve_api_key;
use crate::config::types::Config;
use crate::llm::assemble_client;
use crate::run::cancel::cancel_token;
use crate::run::context::AsyncApproveAll;
use crate::run::context::AsyncRuleApprover;
use crate::run::context::RejectAll;
use crate::run::context::build_context;
use crate::run::health::wait_until_healthy;
use crate::run::once_error::RunOnceError;
use crate::run::request::build_request;
use crate::run::select::select_model;
use crate::tools::AsyncApprover;
use crate::tools::ToolRegistry;
use crate::tools::background::BackgroundList;
use crate::tools::load_rules;

/// 설정·과제 원문·작업 폴더로 루프를 한 번 돌림. 모델은 선택 경로로 고름.
/// 선택 실패·자격 파일 실패는 오류로 드러냄(호출부가 종료 코드로 처리).
/// 파일 없음만 키 없이 진행.
/// `auto_approve`가 참이면 전부 통과 승인자를, 거짓이면 규칙 테이블 승인자를 씀.
pub async fn run_once(
    config: &Config,
    task: &str,
    model: Option<&str>,
    working_dir: &Path,
    config_dir: &Path,
    auto_approve: bool,
) -> Result<LoopOutcome, RunOnceError> {
    let target = select_model(config, model)?;
    let key = resolve_api_key(read_credentials(config_dir), &target.endpoint.name)?;
    let cancel = cancel_token();
    wait_until_healthy(target.endpoint.base_url.expose(), &config.http, &cancel).await?;
    let bundle = assemble_client(&target, key, &config.http);
    let request = build_request(task, working_dir);
    let registry = build_registry();
    let rules = load_rules(config_dir)?;
    let approve_all = AsyncApproveAll;
    let async_approver = if auto_approve {
        &approve_all as &dyn AsyncApprover
    } else {
        &AsyncRuleApprover::new(&rules, &RejectAll)
    };
    let background = BackgroundList::new();
    let context = build_context(working_dir, config_dir, config, async_approver, &background);
    let agent = AgentLoop::new(&bundle.client, &registry, context);
    Ok(agent.run(&request, cancel).await)
}

/// 단발 실행에 등록할 도구 목록. 읽기 4종 + 쓰기 2종 + 명령 1종.
fn build_registry() -> ToolRegistry {
    use crate::tools::EditFile;
    use crate::tools::GlobPaths;
    use crate::tools::GrepText;
    use crate::tools::ListDir;
    use crate::tools::ReadFile;
    use crate::tools::RunCommand;
    use crate::tools::WriteFile;
    let mut registry = ToolRegistry::new();
    let _ = registry.register(Box::new(ReadFile));
    let _ = registry.register(Box::new(GrepText));
    let _ = registry.register(Box::new(GlobPaths));
    let _ = registry.register(Box::new(ListDir));
    let _ = registry.register(Box::new(WriteFile));
    let _ = registry.register(Box::new(EditFile));
    let _ = registry.register(Box::new(RunCommand));
    registry
}
