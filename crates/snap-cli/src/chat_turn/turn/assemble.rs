//! 사용자 텍스트 한 건의 턴 조립. 세션 준비→감시 배선 클라이언트→턴 실행→표시 순서만 이음.
//! 재시도·지표 기록은 코어 정본이 맡고 여기서는 재료 조립과 화면 출력만 함.

use std::path::Path;
use std::sync::Arc;

use snap_core::agent::chat::LoopState;
use snap_core::agent::chat::TurnCancel;
use snap_core::agent::chat::TurnContext;
use snap_core::agent::chat::run_turn;
use snap_core::agent::chat::turn_end_display;
use snap_core::agent::chat::watch_interrupt;
use snap_core::config::Config;
use snap_core::run::AsyncRuleApprover;
use snap_core::run::SessionMaterials;
use snap_core::run::build_request;
use snap_core::run::prepare;

use super::super::super::chat_args::ChatArgs;
use super::super::client_pass::retry_client;
use super::super::delta_display::print_delta;
use super::display::show_outcome;
use super::display::show_turn_end;
use super::hook::turn_hook;

/// 사용자 텍스트 한 건을 코어 턴 실행 부품으로 돌리고 표시·지표를 남김.
/// 클라이언트·등록 목록은 코어 세션 준비 정본이 조립함(단발 경로와 같은 창구).
pub async fn run_user_turn(
    parsed: &ChatArgs,
    config: &Config,
    config_dir: &Path,
    working_dir: &Path,
    state: &mut LoopState,
    rule_approver: &AsyncRuleApprover<'_>,
) {
    // 코어 세션 준비 정본을 부름(클라이언트·등록 목록 조립은 여기 없다).
    let Ok(session) = prepare(&SessionMaterials {
        config,
        config_dir,
        working_dir,
        model: parsed.model.as_deref(),
        auto_approve: parsed.auto_approve,
    }) else {
        return;
    };
    let request = build_request("", working_dir);
    let cancel = TurnCancel::new();
    // 이번 턴 드롭 표시: 감시 채널이 버린 요청 수를 조각 단위 표시에서 확인용 공유 손.
    let drop_count = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    // 델타 표시 훅(4번): 조각마다 코어 표시 정본으로 나눠 바로 보여 줌.
    // 감시 배선·상한 초과 손·재시도 래퍼 조립은 각 역할 파일이 맡음.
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
    // 턴 실행 창구: 훅이 얹힌 클라이언트를 세션 창구에 재료로 전달함.
    let agent = session.agent_with_client(working_dir, config_dir, config, rule_approver, &client);
    // 감시-교정 상태 심기: 이번 턴의 같은 손(상한·끊기·이벤트·콜백)을 도구 왕복에 이어 붙임.
    // 감시가 도는 모드에서만 심고, 그 밖 모드는 빈 자리.
    if config.monitor.monitoring_active() {
        agent.arm_monitor(snap_core::monitor::StepMonitorContext {
            break_flag: Arc::clone(&hands.break_flag),
            limit: Arc::clone(&hands.limit),
            events: Arc::clone(&hands.events),
            handler: Arc::clone(&hands.handler),
        });
    }
    // 시그널 감시(3번): 턴이 끝날 때까지 돌다가 감지되면 취소 토큰을 취소함.
    let interrupt = tokio::spawn(watch_interrupt(cancel.token().clone()));
    // 코어 턴 실행 부품: 지시 갱신→루프 호출→지표 기록 순서만 이음.
    let outcome = run_turn(
        state,
        &agent,
        &request,
        TurnContext {
            working_dir,
            instructions_enabled: false,
            session_override: None,
        },
        &cancel,
    )
    .await;
    // 감시 작업은 턴이 끝났으니 정리함(취소 토큰이 이미 취소라 바로 끝남).
    interrupt.abort();
    show_outcome(&outcome, &cancel);
    // 감시가 도는 턴에서 버린 감시 요청이 있으면 개수를 한 줄로 알림(정책: 표시를 막지 않고 개수만 알림).
    if config.monitor.monitoring_active() {
        let dropped = drop_count.load(std::sync::atomic::Ordering::Relaxed);
        if dropped > 0 {
            println!(
                "{}",
                snap_core::agent::chat::fill(
                    snap_core::locale::monitor::MONITOR_CHANNEL_DROP,
                    &[&dropped.to_string()],
                )
            );
        }
    }
    // 턴 끝 표시: 상태 라인·지표 요약은 코어 정본이 창 한도·임계까지 채워 만듦.
    let display = turn_end_display(&outcome, session.model_name(), config, &state.metrics);
    show_turn_end(&display);
}
