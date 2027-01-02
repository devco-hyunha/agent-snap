//! 대화형 루프 턴 지표 기록. 턴마다 지표 행을 모으고 보여 줄 문구를 조립함.
//! 행 보관과 문구 조립만 맡고, 실행·판정 로직은 두지 않음. 문구는 전부 로케일 키.

use std::collections::VecDeque;

use crate::agent::chat::interactive::TurnMetric;
use crate::agent::chat::interactive::TurnOutcomeKind;
use crate::agent::chat::notice::fill;
use crate::consts::interactive::TURN_METRICS_KEEP;
use crate::locale::interactive::CHAT_OUTCOME_ANSWERED;
use crate::locale::interactive::CHAT_OUTCOME_CANCELLED;
use crate::locale::interactive::CHAT_OUTCOME_FAILED;
use crate::locale::interactive::CHAT_OUTCOME_TURN_LIMIT;
use crate::locale::interactive::CHAT_OUTCOME_UNSUPPORTED;
use crate::locale::interactive::CHAT_TURN_METRIC_LINE;
use crate::locale::interactive::CHAT_TURN_METRICS;

/// 턴 지표 기록부. 최근 지표 행을 상한만큼만 들고 다님.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TurnMetrics {
    /// 최근 턴 지표 행. 앞이 최신.
    rows: VecDeque<TurnMetric>,
}

impl TurnMetrics {
    /// 빈 지표 기록.
    pub fn new() -> Self {
        Self::default()
    }

    /// 턴 지표 행 하나를 기록함. 오래된 행은 상한을 넘기면 버림.
    pub fn record(&mut self, metric: TurnMetric) {
        self.rows.push_front(metric);
        self.rows.truncate(TURN_METRICS_KEEP);
    }

    /// 기록된 지표 행 수.
    #[must_use]
    pub fn len(&self) -> usize {
        self.rows.len()
    }

    /// 비어 있는지.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }

    /// 최신 순서로 지표 행 목록 읽기.
    #[must_use]
    pub fn rows(&self) -> &VecDeque<TurnMetric> {
        &self.rows
    }

    /// 방금 턴 한 건을 보여 줄 지표 요약 문구. 문구는 로케일 키만 씀.
    #[must_use]
    pub fn summary_notice(metric: &TurnMetric) -> String {
        let line = metric_line(metric);
        fill(CHAT_TURN_METRICS.as_str(), &[&line])
    }
}

/// 지표 행 한 줄 문구. 모델 이름·토큰 수·결과 문구를 로케일 형식에 채움.
#[must_use]
pub fn metric_line(metric: &TurnMetric) -> String {
    let tokens = metric
        .tokens_predicted
        .map_or_else(String::new, |count| count.to_string());
    fill(
        CHAT_TURN_METRIC_LINE.as_str(),
        &[&metric.model_name, &tokens, outcome_text(metric.outcome)],
    )
}

/// 결과 종류를 로케일 문구로 옮김. 즉석 문자열 없음.
fn outcome_text(kind: TurnOutcomeKind) -> &'static str {
    match kind {
        TurnOutcomeKind::Answered => CHAT_OUTCOME_ANSWERED.as_str(),
        TurnOutcomeKind::TurnLimit => CHAT_OUTCOME_TURN_LIMIT.as_str(),
        TurnOutcomeKind::Failed => CHAT_OUTCOME_FAILED.as_str(),
        TurnOutcomeKind::Unsupported => CHAT_OUTCOME_UNSUPPORTED.as_str(),
        TurnOutcomeKind::Cancelled => CHAT_OUTCOME_CANCELLED.as_str(),
    }
}
