//! 세션 로그 이벤트 남기기. 감시-교정 배선이 이벤트를 넘기면 이 창구가 세션 파일에 기록함.
//! 기록 본문(`SessionEventLog`)은 이미 있어 이벤트 종류만 가려 넘기는 배선 자리.

use crate::monitor::CorrectionOutcome;
use crate::monitor::SessionEventLog;
use crate::monitor::SessionLogError;
use crate::monitor::detect::DetectionHit;

/// 세션 로그에 남길 이벤트 하나. 감지 결과와 교정 루프 결과를 함께 가림.
pub enum MonitorEvent<'a> {
    /// 감지 하나(교정 루프 결과 없음).
    Detection(&'a DetectionHit),

    /// 교정 루프를 돌린 하나(적용 회차 또는 상한 초과).
    Correction {
        /// 감지 결과.
        hit: &'a DetectionHit,

        /// 교정 루프 결과.
        outcome: CorrectionOutcome,
    },
}

/// 세션 로그 이벤트 받기 창구. 구현체는 기록기 하나뿐이고 배선은 이 계약에만 의존.
pub trait MonitorEventSink: Send + Sync {
    /// 이벤트 하나를 세션 파일에 남김. 실패는 이유를 담아 `Err`로 돌려줌.
    /// 배선 감시체는 기록 실패가 표시 경로를 막지 않도록 이 실패를 일부러 삼킴(의도된 동작).
    fn record(&self, event: MonitorEvent<'_>) -> Result<(), SessionLogError>;
}

/// 세션 로그 기록기. 경정본 `SessionEventLog`를 이벤트 종류에 맞춰 그대로 부름.
pub struct SessionLogSink {
    /// 감지·교정 이벤트를 세션 파일에 덧붙이는 기록기.
    log: SessionEventLog,
}

impl SessionLogSink {
    /// 기록기로 이벤트 받기 창구를 만듦.
    #[must_use]
    pub const fn new(log: SessionEventLog) -> Self {
        Self { log }
    }
}

impl MonitorEventSink for SessionLogSink {
    /// 이벤트 종류에 맞춰 감지 또는 교정 이벤트를 기록기에 넘김.
    fn record(&self, event: MonitorEvent<'_>) -> Result<(), SessionLogError> {
        match event {
            MonitorEvent::Detection(hit) => self.log.record_detection(hit),
            MonitorEvent::Correction { hit, outcome } => self.log.record_correction(hit, outcome),
        }
    }
}

/// 이벤트 없는 창구. 완전 끄기 모드처럼 세션 로그에 남기지 않는 자리에 씀.
pub struct NoEventSink;

impl MonitorEventSink for NoEventSink {
    /// 이벤트를 받지 않음. 이 자리에는 아무것도 남지 않는 것이 계약.
    fn record(&self, _event: MonitorEvent<'_>) -> Result<(), SessionLogError> {
        Ok(())
    }
}
