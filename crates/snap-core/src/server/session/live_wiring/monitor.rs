//! 서버 턴 실행의 델타 감시·자동 교정 배선 조립.
//! 감시가 도는 모드에서만 `MonitorWire` + `CorrectionPass` + `StepMonitorContext`를 한곳에서 얹음.

use std::sync::Arc;

use super::types::LiveTurnWiring;
use crate::config::MonitorSettings;
use crate::llm::HttpTransport;
use crate::llm::RetryClient;
use crate::llm::SystemRandomSource;
use crate::monitor::CorrectionPass;
use crate::monitor::EventSinkHandle;
use crate::monitor::MonitorTaskHandle;
use crate::monitor::StepMonitorContext;
use crate::monitor::correction_client;
use crate::monitor::corrects_with_reissue;
use crate::monitor::spawn_turn_monitor;
use crate::server::audit::MonitorBroadcaster;
use crate::server::stream::live_watcher::LiveWatcher;

/// 감시 배선이 얹힌 서버 턴 클라이언트와 뒷정리 손 묶음.
pub struct MonitoredServerClient {
    /// 델타 감시·재요청 감싼기가 얹힌 재시도 클라이언트.
    pub client: RetryClient<CorrectionPass, SystemRandomSource>,

    /// 도구 왕복에 심을 감시-교정 공유 손(감시 꺼짐이면 없음).
    pub step_context: Option<StepMonitorContext>,

    /// 턴 종료 뒤 남은 델타 사본 처리를 기다릴 감시 태스크 손.
    pub task: Option<MonitorTaskHandle>,
}

/// 서버 턴 클라이언트에 실시간 델타 훅과 설정에 따른 감시·교정 배선을 얹음.
#[must_use]
pub fn attach_server_monitor(
    settings: &MonitorSettings,
    wiring: &LiveTurnWiring<'_>,
    session_id: &str,
    watcher: &LiveWatcher,
    base_client: &RetryClient<HttpTransport, SystemRandomSource>,
) -> MonitoredServerClient {
    if !settings.monitoring_active() {
        let transport = watcher.hooked_transport(base_client, None);
        return MonitoredServerClient {
            client: base_client
                .clone()
                .with_inner(CorrectionPass::Plain(transport)),
            step_context: None,
            task: None,
        };
    }
    let broadcaster: EventSinkHandle = Arc::new(MonitorBroadcaster::new(
        Arc::clone(wiring.board),
        session_id.to_owned(),
        Arc::clone(wiring.audit),
    ));
    let bundle = spawn_turn_monitor(settings, broadcaster);
    let break_flag = Arc::clone(&bundle.step_context.break_flag);
    let limit = Arc::clone(&bundle.step_context.limit);
    let sync = bundle.wire.sync_handle();
    let transport = watcher.hooked_transport(base_client, Some(bundle.wire));
    let pass = if corrects_with_reissue(settings) {
        CorrectionPass::Wrapped(
            correction_client(transport, break_flag, limit, settings.strategy.clone())
                .with_sync(sync),
        )
    } else {
        CorrectionPass::Plain(transport)
    };
    MonitoredServerClient {
        client: base_client.clone().with_inner(pass),
        step_context: Some(bundle.step_context),
        task: Some(bundle.task),
    }
}
