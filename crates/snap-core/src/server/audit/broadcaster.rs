//! 감시 이벤트를 스트림과 감사 기록 양쪽에 남기는 배선.
//! 코어 감시의 이벤트 받기 계약(`MonitorEventSink`)을 구현해 한 이벤트가 두 자리에 함께 남게 함.
//! 두 자리 쓰기 실패는 표시 경로를 막지 않으므로 삼키고 넘어간다(05 관행 계승).

use std::sync::Arc;

use crate::monitor::CorrectionOutcome;
use crate::monitor::DetectionHit;
use crate::monitor::MonitorEvent;
use crate::monitor::MonitorEventSink;
use crate::monitor::SessionLogError;
use crate::monitor::category_key;
use crate::server::audit::AuditRecorder;
use crate::server::stream::live_board::LiveBoard;
use crate::server::stream::live_contract::LiveEvent;

/// 감시 이벤트를 스트림 자리와 감사 기록 자리에 함께 남기는 창구.
pub struct MonitorBroadcaster {
    /// 감시 이벤트를 쌓을 실시간 자리.
    board: Arc<LiveBoard>,

    /// 감시 이벤트가 난 세션 ID.
    session_id: String,

    /// 단계·상태 변화를 감사 파일에 남기는 자리.
    audit: Arc<AuditRecorder>,
}

impl MonitorBroadcaster {
    /// 실시간 자리·세션 ID·감사 자리로 창구를 만듦.
    #[must_use]
    pub fn new(board: Arc<LiveBoard>, session_id: String, audit: Arc<AuditRecorder>) -> Self {
        Self {
            board,
            session_id,
            audit,
        }
    }

    /// 감지 하나를 스트림에 쌓고 감사 파일에 범주 변화를 남김.
    fn broadcast(&self, hit: &DetectionHit, suffix: Option<&str>) {
        let rule = match suffix {
            Some(tag) => format!("{}:{tag}", hit.rule),
            None => hit.rule.clone(),
        };
        self.board.push(
            &self.session_id,
            LiveEvent::MonitorDetected {
                category: category_key(hit.category).to_owned(),
                rule,
            },
        );
        self.audit.record_state(category_key(hit.category));
    }
}

impl MonitorEventSink for MonitorBroadcaster {
    /// 이벤트 종류에 맞춰 감지·교정 결과를 두 자리에 남김.
    /// 이 창구는 표시 경로가 아니라 실패를 돌려주지 않음(기록 실패는 삼키는 쪽이 정본).
    fn record(&self, event: MonitorEvent<'_>) -> Result<(), SessionLogError> {
        match event {
            MonitorEvent::Detection(hit) => self.broadcast(hit, None),
            MonitorEvent::Correction { hit, outcome } => {
                let state = correction_state(outcome);
                self.broadcast(hit, Some(state));
                self.audit.record_state(state);
            }
        }
        Ok(())
    }
}

/// 교정 결과를 감사 기록 상태 이름으로 바꿈. 상한 초과와 적용 회차를 구분해 남김.
#[must_use]
fn correction_state(outcome: CorrectionOutcome) -> &'static str {
    match outcome {
        CorrectionOutcome::Applied(_) => "corrected",
        CorrectionOutcome::LimitExceeded => "correction-limit",
    }
}
