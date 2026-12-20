//! 감시-교정 배선 감시체. 델타·스텝에서 감지 결과를 받아 교정 루프를 돌리고 세션 로그에 남김.
//! 모드·상한은 설정 값, 전략 적용은 주입한 콜백, 이벤트 기록은 주입한 세션 로그 창구가 맡음.

use std::cell::Cell;
use std::sync::Arc;

use crate::llm::ChunkDelta;
use crate::monitor::CorrectionOutcome;
use crate::monitor::Monitor;
use crate::monitor::correct::CorrectionLoop;
use crate::monitor::correct::CorrectionMode;
use crate::monitor::correct::CorrectionTask;
use crate::monitor::correct::outcome_of;
use crate::monitor::correction::events::BreakFlagHandle;
use crate::monitor::correction::events::CorrectionHandler;
use crate::monitor::correction::events::correction_event;
use crate::monitor::correction::limit::LimitExceededFlag;
use crate::monitor::detect::Detection;
use crate::monitor::event_sink::MonitorEvent;
use crate::monitor::event_sink::MonitorEventSink;

/// 세션 로그 이벤트 창구 동적 손. 기록기는 감시 태스크와 함께 사니 공유 손으로 받음.
pub type EventSinkHandle = Arc<dyn MonitorEventSink>;

/// 감시-교정 배선 감시체. 델타·스텝마다 감시 조합에 알리고, 감지 결과가 있으면 교정 루프를 돌림.
/// 자동 모드 감지는 끊기 표시를 세워 재요청 감싼기가 읽고, 결과는 세션 로그 창구에도 남김.
pub struct CorrectionWiring {
    /// 감시 조합(델타 감시체들이 순서대로 붙음). 트레이트 객체로 받아 어떤 조합이든 받음.
    monitors: Box<dyn Monitor>,

    /// 교정 루프(모드·상한).
    correction: CorrectionLoop,

    /// 전략 적용 콜백. 교정 루프가 회차마다 부름.
    handler: CorrectionHandler,

    /// 상한 초과 표시(공유 손). 감시 밖(콜백 조립부)이 같은 손으로 읽음.
    limit: Arc<LimitExceededFlag>,

    /// 감지 끊기 표시(공유 손). 자동 모드 감지가 세우고 재요청 감싼기가 읽음.
    break_flag: BreakFlagHandle,

    /// 세션 로그 이벤트 창구(공유 손). 감지·교정 이벤트를 세션 파일에 남김.
    events: EventSinkHandle,
}

impl CorrectionWiring {
    /// 조합·루프·콜백·초과 표시 손·끊기 표시 손·이벤트 창구로 감시체를 만듦.
    #[must_use]
    pub fn new(
        monitors: Box<dyn Monitor>,
        correction: CorrectionLoop,
        handler: CorrectionHandler,
        limit: Arc<LimitExceededFlag>,
        break_flag: BreakFlagHandle,
        events: EventSinkHandle,
    ) -> Self {
        Self {
            monitors,
            correction,
            handler,
            limit,
            break_flag,
            events,
        }
    }
}

impl Monitor for CorrectionWiring {
    /// 델타 감시: 조합에 스텝을 알리고, 감지 결과가 있으면 교정 루프를 돌림.
    /// 상한 초과이면 콜백을 다시 부르지 않음(중단 표시만 세움).
    fn on_chunk(&mut self, chunk: &ChunkDelta) -> Detection {
        let detection = self.monitors.on_chunk(chunk);
        self.run_correction(&detection);
        detection
    }

    /// 스텝 감시: 조합에 스텝을 알리고, 감지 결과가 있으면 교정 루프를 돌림.
    fn on_step(&mut self, tool_name: &str, arguments: &serde_json::Value) -> Detection {
        let detection = self.monitors.on_step(tool_name, arguments);
        self.run_correction(&detection);
        detection
    }
}

impl CorrectionWiring {
    /// 감지 결과가 있으면 교정 루프를 돌리고 이벤트를 세션 로그에 남김.
    /// 상한 초과면 중단 표시를 남김. 이벤트 남기기는 모드 Off에서 건너뜀.
    fn run_correction(&mut self, detection: &Detection) {
        let Detection::Found(hit) = detection else {
            return;
        };
        // 콜백이 성공한 회차를 교정 이벤트에 싣음. 실패는 상한 초과로만 드러남.
        // 회차는 셀로 감싸 콜백이 갱신(값 포획 대입은 이 툴체인에서 오탐이 나 참조 셀이 정본).
        let attempt = Cell::new(0);
        let attempt: &Cell<u32> = &attempt;
        let handler = Arc::clone(&self.handler);
        let mut apply = move |task: CorrectionTask<'_>| {
            let applied = handler(&correction_event(task.hit.category, task.attempt));
            if applied {
                attempt.set(task.attempt);
            }
            applied
        };
        // 자동 모드가 감지를 받으면 진행 중 스트림을 끊는 표시와 감지 결과를 세움.
        // 재요청 감싼기가 이 표시를 보고 잘린 접두로 새 요청을 다시 보냄.
        if self.correction.mode().corrects_automatically() {
            self.break_flag.raise(*hit.clone());
        }
        let outcome = self.correction.run(detection, &mut apply);
        match outcome {
            // 자동 모드가 상한을 넘긴 경우: 사용자에게 알리고 중단.
            Err(error) => {
                self.record_event(MonitorEvent::Correction {
                    hit,
                    outcome: outcome_of(error),
                });
                self.limit.raise();
            }
            // 자동 모드가 상한 안에서 끝냄: 성공 회차가 담긴 교정 이벤트를 남김.
            Ok(Some(_)) if self.correction.mode().corrects_automatically() => {
                self.record_event(MonitorEvent::Correction {
                    hit,
                    outcome: CorrectionOutcome::Applied(attempt.get()),
                });
            }
            // 그 밖 모드(감지만 포함): 자동 교정하지 않고 감지만 남김.
            Ok(_) => self.record_event(MonitorEvent::Detection(hit)),
        }
    }

    /// 세션 로그에 이벤트 하나를 남김. 기록 실패는 표시 경로를 막지 않음.
    /// 모드 Off에서는 감시 자체가 돌지 않으므로 이벤트도 남기지 않음.
    fn record_event(&self, event: MonitorEvent<'_>) {
        if self.correction.mode() == CorrectionMode::Off {
            return;
        }
        let _ = self.events.record(event);
    }
}
