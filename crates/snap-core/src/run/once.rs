//! 단발 실행 창구. 설정·과제 원문·작업 폴더로 루프를 한 번 돌림.
//! 세션 준비는 `session` 정본이 맡고, 여기서는 헬스 대기·과제 원문 채움만 맡음.

use std::path::Path;

use crate::agent::LoopOutcome;
use crate::config::types::Config;
use crate::consts::plan_mode::PlanMode;
use crate::run::cancel::cancel_token;
use crate::run::context::AsyncRuleApprover;
use crate::run::context::RejectAll;
use crate::run::health::wait_until_healthy;
use crate::run::once_error::RunOnceError;
use crate::run::request::build_runtime_request;
use crate::run::select::select_model;
use crate::run::session::SessionMaterials;
use crate::run::session::prepare_async;
use crate::tools::load_rules;

/// 설정·과제 원문·작업 폴더로 루프를 한 번 돌림(모델은 선택 경로로 고름).
pub async fn run_once(
    config: &Config,
    task: &str,
    model: Option<&str>,
    working_dir: &Path,
    config_dir: &Path,
    auto_approve: bool,
) -> Result<LoopOutcome, RunOnceError> {
    run_once_with_plan(
        config,
        task,
        model,
        working_dir,
        config_dir,
        auto_approve,
        PlanMode::Off,
    )
    .await
}

/// 계획 모드 지정과 함께 루프를 한 번 돌림.
pub async fn run_once_with_plan(
    config: &Config,
    task: &str,
    model: Option<&str>,
    working_dir: &Path,
    config_dir: &Path,
    auto_approve: bool,
    plan_mode: PlanMode,
) -> Result<LoopOutcome, RunOnceError> {
    // 헬스 대기는 세션 준비 전에 함(대기 중에는 클라이언트를 쓰지 않음).
    let target = select_model(config, model)?;
    wait_until_healthy(
        target.endpoint.base_url.expose(),
        &config.http,
        &cancel_token(),
    )
    .await?;
    // 세션 준비 정본을 부름(클라이언트·등록 목록·승인자·컨텍스트 조립은 여기 없다).
    let cancel = cancel_token();
    let session = prepare_async(&SessionMaterials {
        config,
        config_dir,
        working_dir,
        model,
        auto_approve,
    })
    .await?;
    // 모드별 규범·외부 로더·조상 계층 AGENTS.md·선택 모델 설정을 함께 채운 루프 입력.
    let mut request = build_runtime_request(
        task,
        working_dir,
        Some(config_dir),
        plan_mode == PlanMode::On,
        None,
    );
    request.apply_model_config(config, session.model_config());
    // 규칙 승인자는 이 함수가 수명을 지킴(컨텍스트가 이 자리를 가리킴).
    let rules = load_rules(config_dir)?;
    let rule_approver = AsyncRuleApprover::new(&rules, &RejectAll);
    let agent = session.agent(working_dir, config_dir, config, &rule_approver);
    agent.context().swap_plan_mode(plan_mode);
    Ok(agent.run(&request, cancel).await)
}
