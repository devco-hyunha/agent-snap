//! 코어 세션 준비 및 `AgentLoop` 1턴 실행 배선.

use std::sync::Arc;

use serde_json::Value;

use crate::agent::LoopOutcome;
use crate::agent::PromptFreezeBoard;
use crate::agent::RuntimePromptInput;
use crate::agent::build_runtime_norms;
use crate::run::AsyncRuleApprover;
use crate::run::SessionMaterials;
use crate::run::build_runtime_request;
use crate::run::prepare_async;
use crate::server::approval::ServerApprover;
use crate::server::audit::AuditRecorder;
use crate::server::session::live_wiring::LiveTurnWiring;
use crate::server::session::live_wiring::attach_server_monitor;
use crate::server::session::live_wiring::attach_tool_notices;
use crate::server::session::live_wiring::delta_watcher;
use crate::server::session::live_wiring::push_session_end;
use crate::server::session::live_wiring::subscribe_approval;
use crate::server::session::turn_body_types::TurnRequestBody;
use crate::server::session::turn_run_interrupt::AbortOnDrop;
use crate::server::session::turn_run_interrupt::watch_interrupt;
use crate::server::session::turn_run_metrics::selected_context_window;
use crate::server::session::turn_run_types::TurnRunError;
use crate::server::session::turn_run_types::TurnRunMaterials;
use crate::session::RecordRedactor;
use crate::tools::load_rules;

/// 코어 세션 준비 정본으로 모델을 준비하고 루프를 실제로 돌림.
pub(super) async fn run_loop(
    materials: &TurnRunMaterials<'_>,
    session_id: &str,
    body: &TurnRequestBody,
    task: &str,
    attachments: Option<Value>,
    prior_turns: Vec<(String, String)>,
    prompts: Option<&PromptFreezeBoard>,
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
    let plan_mode = body.plan_mode == Some(true);
    let frozen_norms = prompts.map(|board| {
        board.get_or_freeze(session_id, plan_mode, || {
            build_runtime_norms(RuntimePromptInput {
                working_dir: materials.working_dir,
                config_dir: Some(materials.config_dir),
                plan_mode,
            })
        })
    });
    let turn_num = (prior_turns.len() as u32).saturating_add(1);
    crate::context::record_turn_prompt(materials.working_dir, session_id, turn_num, &body.prompt);
    let mut request = build_runtime_request(
        task,
        materials.working_dir,
        Some(materials.config_dir),
        plan_mode,
        frozen_norms.as_deref(),
    );
    let target_window = selected_context_window(materials.config, body.model.as_deref());
    let (prior_turns, compacted) = crate::server::session::turn_compact::run_auto_compact(
        &session.bundle().client,
        &session.model_config().name,
        &session.model_config().id,
        materials.working_dir,
        session_id,
        materials.config,
        target_window,
        prior_turns,
        request.project_rules.as_deref(),
        &materials.board,
    )
    .await;
    let index_sync = crate::server::session::turn_compact::sync_turn_index_boundary(
        materials.working_dir,
        session_id,
        !compacted && request.project_rules.is_some(),
    );
    if (index_sync.reinject_needed || !index_sync.changes.is_empty())
        && let Some(idx_text) = index_sync.index_text
    {
        let next_supp = match request.context_supplement.take() {
            Some(existing) => format!("{existing}\n\n{idx_text}"),
            None => idx_text,
        };
        request.set_context_supplement(Some(next_supp));
    }
    if compacted
        && let Some(block) =
            crate::context::state_block_supplement(materials.working_dir, session_id, turn_num)
    {
        request.task = format!("{}\n\n{block}", request.task);
    }
    request.set_attachments(attachments);
    request.set_prior_turns(prior_turns);
    request.apply_model_config(materials.config, session.model_config());
    let rules = load_rules(materials.config_dir).map_err(|_| TurnRunError::PrepareFailed)?;
    let server_approver = ServerApprover::new(
        Arc::clone(&materials.approval),
        std::time::Duration::from_secs(materials.config.agent.approval_deadline),
        Arc::clone(&materials.interrupts),
        session_id.to_owned(),
    );
    let rule_approver = AsyncRuleApprover::new(&rules, &server_approver);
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
    agent.context().set_session_id(session_id);
    attach_tool_notices(&agent, &wiring, session_id);
    if body.plan_mode == Some(true) {
        agent
            .context()
            .swap_plan_mode(crate::consts::plan_mode::PlanMode::On);
    }
    if let Some(step_context) = monitored.step_context {
        agent.arm_monitor(step_context);
    }
    let cancel = session.cancel().clone();
    let _watch_guard = AbortOnDrop(tokio::spawn(watch_interrupt(
        Arc::clone(&materials.interrupts),
        session_id.to_owned(),
        cancel.clone(),
    )));
    let _ = crate::agent::tool::hooks::run_lifecycle_hooks(
        crate::consts::hooks::HOOK_EVENT_USER_PROMPT_SUBMIT,
        &serde_json::json!({ "session_id": session_id, "task": task }),
        agent.context(),
    )
    .await;
    let outcome = agent.run(&request, cancel).await;
    let _ = crate::agent::tool::hooks::run_lifecycle_hooks(
        crate::consts::hooks::HOOK_EVENT_STOP,
        &serde_json::json!({ "session_id": session_id }),
        agent.context(),
    )
    .await;
    drop(_watch_guard);
    drop(agent);
    drop(monitored.client);
    if let Some(task) = monitored.task {
        task.finish().await;
    }
    materials.interrupts.release(session_id);
    approval_subscriber.detach();
    push_session_end(&wiring, session_id);
    Ok(outcome)
}
