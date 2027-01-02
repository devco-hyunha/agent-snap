//! 사용자 텍스트 한 건의 턴 조립. 세션 준비→감시 배선 클라이언트→턴 실행→표시·저장 순서만 이음.
//! 재시도·지표 기록은 코어 정본이 맡고 여기서는 재료 조립과 화면 출력만 함.

use std::path::Path;
use std::sync::Arc;

use snap_core::agent::chat::LoopState;
use snap_core::agent::chat::TurnCancel;
use snap_core::agent::chat::TurnContext;
use snap_core::agent::chat::compact_prior_turns;
use snap_core::agent::chat::run_turn;
use snap_core::agent::chat::toggle_enabled_for;
use snap_core::agent::chat::turn_end_display;
use snap_core::agent::chat::watch_interrupt;
use snap_core::config::Config;
use snap_core::run::AsyncRuleApprover;
use snap_core::run::SessionMaterials;
use snap_core::run::build_request;
use snap_core::run::prepare_async;

use super::super::super::chat_args::ChatArgs;
use super::super::super::chat_session::ChatSessionState;
use super::super::client_pass::retry_client;
use super::super::delta_display::print_delta;
use super::display::show_outcome;
use super::display::show_turn_end;
use super::hook::turn_hook;

/// 사용자 텍스트 한 건을 코어 턴 실행 부품으로 돌리고 표시·지표·세션 기록을 남김.
#[allow(clippy::too_many_arguments)]
pub async fn run_user_turn(
    user_input: &str,
    parsed: &ChatArgs,
    config: &Config,
    config_dir: &Path,
    working_dir: &Path,
    state: &mut LoopState,
    session_state: &mut ChatSessionState,
    rule_approver: &AsyncRuleApprover<'_>,
) {
    let model = session_state
        .active_model
        .as_deref()
        .or(parsed.model.as_deref());
    let Ok(session) = prepare_async(&SessionMaterials {
        config,
        config_dir,
        working_dir,
        model,
        auto_approve: parsed.auto_approve,
    })
    .await
    else {
        return;
    };
    let mut request = build_request(user_input, working_dir);
    let (prior_turns, _notices) = compact_prior_turns(
        session_state.prior_turns.clone(),
        config,
        session_state.active_window,
        request.project_rules.as_deref(),
    );
    request.set_prior_turns(prior_turns);
    request.model_id = session.bundle().model_id.clone();
    let cancel = TurnCancel::new();
    let drop_count = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let (mut hook, hands) = turn_hook(config, working_dir, Arc::clone(&drop_count));
    let transport = session
        .bundle()
        .client
        .inner()
        .clone()
        .with_delta_hook(move |chunk| {
            print_delta(chunk);
            hook.on_delta(chunk);
        });
    let client = retry_client(
        config,
        transport,
        Arc::clone(&hands.break_flag),
        Arc::clone(&hands.limit),
    );
    let agent = session.agent_with_client(working_dir, config_dir, config, rule_approver, &client);
    agent.context().swap_plan_mode(session_state.plan_mode);
    if config.monitor.monitoring_active() {
        agent.arm_monitor(snap_core::monitor::StepMonitorContext {
            break_flag: Arc::clone(&hands.break_flag),
            limit: Arc::clone(&hands.limit),
            events: Arc::clone(&hands.events),
            handler: Arc::clone(&hands.handler),
        });
    }
    let interrupt = tokio::spawn(watch_interrupt(cancel.token().clone()));
    let outcome = run_turn(
        state,
        &agent,
        &request,
        TurnContext {
            working_dir,
            instructions_enabled: toggle_enabled_for(None),
            session_override: None,
        },
        &cancel,
    )
    .await;
    interrupt.abort();
    let _ = session_state.record_turn(working_dir, &outcome, user_input, config);
    show_outcome(&outcome, &cancel);
    if config.monitor.monitoring_active() {
        let dropped = drop_count.load(std::sync::atomic::Ordering::Relaxed);
        if dropped > 0 {
            println!(
                "{}",
                snap_core::agent::chat::fill(
                    snap_core::locale::monitor::MONITOR_CHANNEL_DROP.as_str(),
                    &[&dropped.to_string()],
                )
            );
        }
    }
    let display = turn_end_display(&outcome, session.model_name(), config, &state.metrics);
    show_turn_end(&display);
}
