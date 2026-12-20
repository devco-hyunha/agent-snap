//! 스텝 감시-교정 상태 타입. 도구 실행 컨텍스트에 담겨 도구 왕복까지 같은 손을 쓰게 함.

use std::sync::Arc;

use crate::monitor::correction::events::BreakFlagHandle;
use crate::monitor::correction::events::CorrectionHandler;
use crate::monitor::correction::limit::LimitExceededFlag;
use crate::monitor::event_sink::MonitorEventSink;

/// 스텝 감시-교정 상태. 자동 모드에서 감지 결과를 재요청·세션 로그와 이어 붙이는 데 씀.
/// 턴마다 한 번 만들어 도구 실행 컨텍스트에 담고, 도구 왕복은 이 칸을 읽음.
pub struct StepMonitorContext {
    /// 감지 끊기 표시(공유 손). 자동 모드 감지가 세우고 재요청 감싼기가 읽음.
    pub break_flag: BreakFlagHandle,

    /// 상한 초과 표시(공유 손).
    pub limit: Arc<LimitExceededFlag>,

    /// 세션 로그 이벤트 창구(공유 손).
    pub events: Arc<dyn MonitorEventSink>,

    /// 전략 적용 콜백.
    pub handler: CorrectionHandler,
}
