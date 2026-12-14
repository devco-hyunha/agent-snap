//! 세션 지표 계산. 대화별·세션별 평균을 턴 기록 목록만으로 계산.

use crate::session::record::StoredTurn;

/// 대화 한 건의 지표. 대화 시간과 초당 평균 생성 토큰.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ConversationMetrics {
    /// 대화 시간 초.
    pub duration_seconds: u64,

    /// 초당 평균 생성 토큰. 대화 시간이 0이면 0.
    pub tokens_per_second: f64,
}

/// 세션 전체 지표. 이어진 턴 수와 작업 시간, 초당 평균 토큰.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SessionMetrics {
    /// 이어진 턴 수.
    pub turn_count: u64,

    /// 작업 시간 초. 첫 턴 시작부터 마지막 턴 끝까지.
    pub duration_seconds: u64,

    /// 초당 평균 생성 토큰. 작업 시간이 0이면 0.
    pub tokens_per_second: f64,
}

/// 턴 목록에서 대화 한 건의 지표를 계산.
pub fn conversation_metrics(turn: &StoredTurn) -> ConversationMetrics {
    let duration_seconds = turn.ended_at.saturating_sub(turn.started_at);
    ConversationMetrics {
        duration_seconds,
        tokens_per_second: per_second(turn.completion_tokens, duration_seconds),
    }
}

/// 턴 목록 전체에서 세션 지표를 계산. 빈 목록이면 0 지표.
pub fn session_metrics(turns: &[StoredTurn]) -> SessionMetrics {
    let Some(first) = turns.first() else {
        return SessionMetrics {
            turn_count: 0,
            duration_seconds: 0,
            tokens_per_second: 0.0,
        };
    };
    let Some(last) = turns.last() else {
        return SessionMetrics {
            turn_count: 0,
            duration_seconds: 0,
            tokens_per_second: 0.0,
        };
    };
    let duration_seconds = last.ended_at.saturating_sub(first.started_at);
    let total_tokens: u64 = turns.iter().map(|turn| turn.completion_tokens).sum();
    SessionMetrics {
        turn_count: turns.len() as u64,
        duration_seconds,
        tokens_per_second: per_second(total_tokens, duration_seconds),
    }
}

/// 토큰을 시간으로 나눈 초당 평균. 시간이 0이면 0.
fn per_second(total_tokens: u64, duration_seconds: u64) -> f64 {
    if duration_seconds == 0 {
        return 0.0;
    }
    total_tokens as f64 / duration_seconds as f64
}
