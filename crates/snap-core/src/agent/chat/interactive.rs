//! 대화형 루프 연결부 모듈 선언과 재수출. 표시·판정 재료는 `chat`이 정본이고 여기서는 조립만 맡음.
//! 입력 판정은 `interactive_input`, 응답 중 취급은 `interactive_busy`,
//! 지표는 `interactive_metrics`·`interactive_turn`,
//! 지표 타입은 `interactive_types`, 턴 실행은 `interactive_turn_run`,
//! 턴 끝 표시는 `interactive_turn_end`, 입력 순환은 `interactive_loop_step`,
//! 시그널 감시는 `interactive_signal`.

#[path = "interactive_busy.rs"]
mod busy;
#[path = "interactive_input.rs"]
mod input;
#[path = "interactive_loop_step.rs"]
mod loop_step;
#[path = "interactive_metrics.rs"]
mod metrics;
#[path = "interactive_signal.rs"]
mod signal;
#[path = "interactive_turn.rs"]
mod turn;
#[path = "interactive_turn_end.rs"]
mod turn_end;
#[path = "interactive_turn_run.rs"]
mod turn_run;
#[path = "interactive_types.rs"]
mod types;

pub use busy::BusyHandling;
pub use busy::candidates;
pub use busy::handling_of;
pub use input::InputVerdict;
pub use input::classify_line;
pub use loop_step::BusyStep;
pub use loop_step::busy_step;
pub use metrics::TurnMetrics;
pub use metrics::metric_line;
pub use signal::watch_interrupt;
pub use turn::outcome_kind_of;
pub use turn::tokens_of;
pub use turn_end::TurnEndDisplay;
pub use turn_end::turn_end_display;
pub use turn_run::TurnContext;
pub use turn_run::run_turn;
pub use types::LoopState;
pub use types::TurnMetric;
pub use types::TurnOutcomeKind;
