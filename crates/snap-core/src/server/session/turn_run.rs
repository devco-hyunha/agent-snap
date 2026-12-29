//! 턴 실실행 조립. 코어 세션 준비 정본으로 모델을 준비하고 `AgentLoop`를 실제로 돌림.
//! 턴 실행 정본은 코어 `agent`·`run` 모듈이고 여기서는 서버 재료로 잇기만 함.

use std::path::Path;
use std::sync::Arc;
use std::time::SystemTime;

use serde_json::Value;

use crate::agent::LoopOutcome;
use crate::agent::chat::compact_prior_turns;
use crate::config::types::Config;
use crate::locale::server::TURN_PREPARE_FAILED;
use crate::locale::server::TURN_STORE_FAILED;
use crate::run::AsyncRuleApprover;
use crate::run::SessionMaterials;
use crate::run::build_request;
use crate::run::prepare_async;
use crate::server::approval::ApprovalBoard;
use crate::server::approval::ServerApprover;
use crate::server::audit::AuditRecorder;
use crate::server::session::InterruptBoard;
use crate::server::session::live_wiring::LiveTurnWiring;
use crate::server::session::live_wiring::attach_server_monitor;
use crate::server::session::live_wiring::attach_tool_notices;
use crate::server::session::live_wiring::delta_watcher;
use crate::server::session::live_wiring::push_session_end;
use crate::server::session::live_wiring::subscribe_approval;
use crate::server::session::queue_board::QueueBoard;
use crate::server::session::queued_prompt::join_queued;
use crate::server::session::turn_attachment::image_blocks;
use crate::server::session::turn_attachment::split_attachments;
use crate::server::session::turn_body_types::TurnRequestBody;
use crate::server::session::types::TurnRouteMaterials;
use crate::server::stream::live_board::LiveBoard;
use crate::server::stream::live_contract::LiveEvent;
use crate::session::RecordRedactor;
use crate::session::StoredTurn;
use crate::session::append_turn;
use crate::session::estimate_prompt_tokens;
use crate::session::redact_text;
use crate::session::resume_session;
use crate::tools::load_rules;

/// interrupt 표시 확인 주기. 표시가 서면 취소 토큰을 발동함.
const INTERRUPT_POLL_INTERVAL: std::time::Duration = std::time::Duration::from_millis(100);

/// 턴 실행 실패 이유. 값 대신 이유만 밝힘.
#[derive(Debug, thiserror::Error)]
pub enum TurnRunError {
    /// 실행에 필요한 모델·클라이언트를 준비하지 못함.
    #[error("{TURN_PREPARE_FAILED}")]
    PrepareFailed,

    /// 턴 결과를 저장하지 못함.
    #[error("{TURN_STORE_FAILED}")]
    StoreFailed,
}

/// 턴 실실행 재료. 실행에 쓰는 경로와 설정, 실시간 이벤트 자리를 담음.
pub struct TurnRunMaterials<'a> {
    /// 프로그램 설정.
    pub config: &'a Config,

    /// 사용자 설정 폴더 경로.
    pub config_dir: &'a Path,

    /// 도구 실행 기준 작업 폴더.
    pub working_dir: &'a Path,

    /// 실행 중 이벤트를 쌓을 자리. 실시간 스트림이 여기서 읽음.
    pub board: Arc<LiveBoard>,

    /// 확인 요청을 올릴 대기 목록. 요청 발생 알림을 여기에 단다.
    pub approval: Arc<ApprovalBoard>,

    /// 세션별 interrupt 표시 자리. 실행 중 멈춤 요청을 이 자리로 읽는다.
    pub interrupts: Arc<InterruptBoard>,

    /// 세션별 중간 지시 큐 자리. 턴 끝에 앞부터 가져가 다음 턴 과제 앞에 붙인다.
    pub queues: Arc<QueueBoard>,
}

impl<'a> TurnRunMaterials<'a> {
    /// 라우트 재료를 실행 재료로 옮김. 칸 이동은 이 한 곳에서만 함.
    #[must_use]
    pub fn from_route(materials: &TurnRouteMaterials<'a>) -> Self {
        Self {
            config: materials.config,
            config_dir: materials.config_dir,
            working_dir: materials.project_dir,
            board: Arc::clone(&materials.live),
            approval: Arc::clone(&materials.approval),
            interrupts: Arc::clone(&materials.interrupts),
            queues: Arc::clone(&materials.queues),
        }
    }
}

/// 턴 하나를 실제로 돌리고 세션 파일에 저장함. 저장된 턴 기록을 돌려줌.
pub async fn run_and_store_turn(
    materials: &TurnRunMaterials<'_>,
    session_id: &str,
    body: &TurnRequestBody,
) -> Result<StoredTurn, TurnRunError> {
    let resumed = resume_session(materials.working_dir, session_id)
        .map_err(|_| TurnRunError::PrepareFailed)?;
    let index = resumed.turns.len() as u64 + 1;
    let prior_turns: Vec<(String, String)> = resumed
        .turns
        .into_iter()
        .map(|turn| (turn.input, turn.output))
        .collect();
    let started_at = now_seconds();
    // 중간에 쌓인 지시가 있으면 앞부터 가져와 과제 앞에 붙임.
    let queued = materials.queues.drain(session_id);
    let task = join_queued(&body.prompt, &queued);
    // 첨부를 검증해 이미지 블록과 미첨부 안내로 가른다. 첨부가 없으면 안내도 없음.
    let split = split_attachments(&body.attachments);
    // 턴 시작 직후 사용자 메시지를 라이브 보드에 올려 클라이언트가 즉시 대조·표시할 수 있게 함.
    materials.board.push(
        session_id,
        LiveEvent::UserMessage {
            text: redact_text(&body.prompt),
            client_id: body.client_id.clone(),
            attachment_count: split.accepted.len(),
        },
    );
    let attachments = image_blocks(&split.accepted).map(Value::Array);
    let task = with_attachment_notice(&task, &split.notice());
    let outcome = run_loop(materials, session_id, body, &task, attachments, prior_turns).await?;
    let ended_at = now_seconds();
    let turn = StoredTurn {
        index,
        started_at,
        ended_at,
        input: redact_text(&body.prompt),
        output: redact_text(&answer_text(&outcome)),
        completion_tokens: completion_tokens(&outcome),
        prompt_tokens: estimate_prompt_tokens(&[&body.prompt]),
        tokens_estimated: !outcome_usage_known(&outcome),
        model: model_id(materials, body),
    };
    append_turn(materials.working_dir, session_id, &turn).map_err(|_| TurnRunError::StoreFailed)?;
    Ok(turn)
}

/// 코어 세션 준비 정본으로 모델을 준비하고 루프를 실제로 돌림.
async fn run_loop(
    materials: &TurnRunMaterials<'_>,
    session_id: &str,
    body: &TurnRequestBody,
    task: &str,
    attachments: Option<Value>,
    prior_turns: Vec<(String, String)>,
) -> Result<LoopOutcome, TurnRunError> {
    let session = prepare_async(&SessionMaterials {
        config: materials.config,
        config_dir: materials.config_dir,
        working_dir: materials.working_dir,
        model: body.model.as_deref(),
        auto_approve: false,
    })
    .await
    .map_err(|_| TurnRunError::PrepareFailed)?;
    let mut request = build_request(task, materials.working_dir);
    let target_window = selected_context_window(materials.config, body.model.as_deref());
    let (prior_turns, _) = compact_prior_turns(
        prior_turns,
        materials.config,
        target_window,
        request.project_rules.as_deref(),
    );
    request.set_attachments(attachments);
    request.set_prior_turns(prior_turns);
    request.model_id = session.bundle().model_id.clone();
    // 규칙 승인자는 이 함수가 수명을 지킴(컨텍스트가 이 자리를 가리킴).
    let rules = load_rules(materials.config_dir).map_err(|_| TurnRunError::PrepareFailed)?;
    // 확인 요청(Ask)은 대기 목록에 올리고 클라이언트 회신을 기다림. 기한 내 회신 없으면 만료,
    // interrupt 표시가 서면 취소로 끝냄(승인 기한은 설정값이 게이트가 함께 감쌈).
    let server_approver = ServerApprover::new(
        Arc::clone(&materials.approval),
        std::time::Duration::from_secs(materials.config.agent.approval_deadline),
        Arc::clone(&materials.interrupts),
        session_id.to_owned(),
    );
    let rule_approver = AsyncRuleApprover::new(&rules, &server_approver);
    // 실시간 배선: 델타 관찰과 도구·승인 요청 알림을 이벤트 자리에 이음.
    // 감사 기록 자리는 턴 실행 동안 단계 번호를 세므로 여기서 하나 만들어 함께 씀.
    let audit = Arc::new(AuditRecorder::new(
        materials.working_dir,
        session_id,
        Arc::new(RecordRedactor::new()),
    ));
    let wiring = LiveTurnWiring {
        board: &materials.board,
        approval: &materials.approval,
        audit: &audit,
    };
    // 승인 요청 구독자는 이 턴이 끝날 때까지만 산다(다음 턴에 겹치지 않게).
    let approval_subscriber = subscribe_approval(&wiring, session_id);
    let watcher = delta_watcher(&wiring, session_id);
    let monitored = attach_server_monitor(
        &materials.config.monitor,
        &wiring,
        session_id,
        &watcher,
        &session.bundle().client,
    );
    let agent = session.agent_with_client(
        materials.working_dir,
        materials.config_dir,
        materials.config,
        &rule_approver,
        &monitored.client,
    );
    attach_tool_notices(&agent, &wiring, session_id);
    if body.plan_mode == Some(true) {
        agent
            .context()
            .swap_plan_mode(crate::consts::plan_mode::PlanMode::On);
    }
    if let Some(step_context) = monitored.step_context {
        agent.arm_monitor(step_context);
    }
    // interrupt 표시를 듣는 실행 창구. 세션 토큰을 공유하고 드롭 가드로 태스크 누수를 막음.
    let cancel = session.cancel().clone();
    let _watch_guard = AbortOnDrop(tokio::spawn(watch_interrupt(
        Arc::clone(&materials.interrupts),
        session_id.to_owned(),
        cancel.clone(),
    )));
    let outcome = agent.run(&request, cancel).await;
    drop(_watch_guard);
    // 감시 송신자를 닫아 남은 델타 사본 처리를 마친 뒤 세션 종료 이벤트를 쌓음.
    drop(agent);
    drop(monitored.client);
    if let Some(task) = monitored.task {
        task.finish().await;
    }
    // interrupt 표시는 이 턴이 끝날 때 비움(다음 턴에 겹치지 않게).
    materials.interrupts.release(session_id);
    approval_subscriber.detach();
    push_session_end(&wiring, session_id);
    Ok(outcome)
}

/// 선택된 모델의 창 한도. 찾지 못하면 설정 창 기본값으로 폴백함.
fn selected_context_window(config: &Config, requested: Option<&str>) -> u64 {
    crate::run::select_model(config, requested).map_or_else(
        |_| crate::agent::chat::config_window(config),
        |t| t.model.context_window,
    )
}

/// 검증이 만든 미첨부 안내를 과제 문장 끝에 한 줄로 붙임. 안내가 없으면 원문 그대로.
#[must_use]
pub fn with_attachment_notice(task: &str, notice: &Option<String>) -> String {
    match notice {
        Some(text) => format!("{task}\n{text}"),
        None => task.to_owned(),
    }
}

/// 스코프 종료·Future 드롭·패닉 시 백그라운드 감시 태스크를 반드시 중단하는 가드.
struct AbortOnDrop(tokio::task::JoinHandle<()>);

impl Drop for AbortOnDrop {
    fn drop(&mut self) {
        self.0.abort();
    }
}

/// interrupt 표시가 서면 취소 토큰을 발동하는 감시 창구.
/// 표시가 없으면 참을 기다리고, 세우면 참이 되어 취소 토큰이 함께 발동한다(실행은 멈춤).
async fn watch_interrupt(
    interrupts: Arc<InterruptBoard>,
    session_id: String,
    cancel: tokio_util::sync::CancellationToken,
) {
    loop {
        if interrupts.halted_of(&session_id) {
            cancel.cancel();
            return;
        }
        tokio::time::sleep(INTERRUPT_POLL_INTERVAL).await;
    }
}

/// 유닉 초 현재 시각.
fn now_seconds() -> u64 {
    SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map_or(0, |since| since.as_secs())
}

/// 결과에서 보여 줄 응답 본문. 정상 응답이면 내용, 그 밖은 빈 글자.
fn answer_text(outcome: &LoopOutcome) -> String {
    match outcome {
        LoopOutcome::Answered(answer) => answer.content.clone(),
        _ => String::new(),
    }
}

/// 결과에서 생성 토큰 수. 서버가 안 주면 0.
fn completion_tokens(outcome: &LoopOutcome) -> u64 {
    match outcome {
        LoopOutcome::Answered(answer) => answer.tokens_predicted.unwrap_or(0),
        _ => 0,
    }
}

/// 서버가 사용량을 주었는지. 정상이면 참.
fn outcome_usage_known(outcome: &LoopOutcome) -> bool {
    matches!(outcome, LoopOutcome::Answered(_))
}

/// 턴에 쓴 모델 식별 값. 요청 모델 이름이 있으면 그 값, 없으면 설정 첫 모델.
fn model_id(materials: &TurnRunMaterials<'_>, body: &TurnRequestBody) -> String {
    match &body.model {
        Some(name) => name.clone(),
        None => crate::run::select_first_target(materials.config)
            .map(|target| target.model.id.clone())
            .unwrap_or_default(),
    }
}
