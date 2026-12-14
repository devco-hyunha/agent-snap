//! 대화형 루프 턴 끝 표시 조립. 상태 라인과 턴 지표 요약을 턴이 끝날 때마다 만듦.
//! 상태 라인 조립(`status_line`)·지표 요약(`interactive_metrics`)은 정본이고 여기서는 재료 채우기만 맡음.

use crate::agent::LoopOutcome;
use crate::agent::chat::StatusLineInput;
use crate::agent::chat::TurnMetrics;
use crate::agent::chat::status_line::status_line_of;
use crate::agent::chat::threshold::compact_due;
use crate::agent::chat::threshold::config_window;
use crate::config::types::Config;

/// 턴 끝 표시 재료. 상태 라인과 지표 요약 문구를 한곳에 담음.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TurnEndDisplay {
    /// 상태 라인 한 줄(숨김이면 빈 문자열).
    pub status: String,

    /// 방금 턴의 지표 요약 문구.
    pub metric_notice: String,
}

/// 턴이 끝난 뒤 보여 줄 표시 재료를 만듦. 창 한도·임계는 설정 정본(`threshold`)에서 읽음.
#[must_use]
pub fn turn_end_display(
    outcome: &LoopOutcome,
    model_name: &str,
    config: &Config,
    metrics: &TurnMetrics,
) -> TurnEndDisplay {
    // 상태 라인 재료: 창 한도와 임계 도달 여부는 설정 정본(`threshold`)이 정함.
    let verdict = compact_due(messages_of(outcome), config);
    let status = status_line_of(&StatusLineInput {
        model_name: Some(model_name.to_owned()),
        context_window: config_window(config),
        used_tokens: verdict.tokens,
        threshold_reached: verdict.needed,
    });
    // 지표 요약: 직전 기록 행이 있으면 그 요약을 정본 창구로 만듦.
    let metric_notice = metrics
        .rows()
        .front()
        .map_or_else(String::new, TurnMetrics::summary_notice);
    TurnEndDisplay {
        status: status.text,
        metric_notice,
    }
}

/// 상태 라인 재료에 쓸 메시지 목록. 루프 결과의 대화 기록을 그대로 씀.
fn messages_of(outcome: &LoopOutcome) -> &[crate::agent::types::RecordedMessage] {
    match outcome {
        LoopOutcome::Answered(answer) => answer.record.messages(),
        LoopOutcome::TurnLimit { record, .. } => record.messages(),
        LoopOutcome::Failed { record, .. } => record.messages(),
        LoopOutcome::Unsupported { record, .. } => record.messages(),
    }
}
