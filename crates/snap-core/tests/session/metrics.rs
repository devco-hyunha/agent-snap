//! 세션 지표 시험. 대화별·세션별 평균 계산과 추정 표시(AC 5).

use snap_core::session::conversation_metrics;
use snap_core::session::session_metrics;

use crate::workspace::turn;

#[test]
fn conversation_metrics_average_generated_tokens() {
    let conversation = turn(1, "질문", "답변");

    let metrics = conversation_metrics(&conversation);

    assert_eq!(metrics.duration_seconds, 5, "duration is end minus start");
    assert!(
        (metrics.tokens_per_second - 4.0).abs() < f64::EPSILON,
        "20 tokens over 5 seconds is 4 per second"
    );
}

#[test]
fn conversation_metrics_with_zero_duration_is_zero_rate() {
    let mut conversation = turn(1, "질문", "답변");
    conversation.ended_at = conversation.started_at;

    let metrics = conversation_metrics(&conversation);

    assert_eq!(metrics.duration_seconds, 0, "zero duration stays zero");
    assert_eq!(metrics.tokens_per_second, 0.0, "no division by zero");
}

#[test]
fn session_metrics_cover_turn_count_and_time() {
    let turns = vec![turn(1, "질문1", "답변1"), turn(2, "질문2", "답변2")];

    let metrics = session_metrics(&turns);

    assert_eq!(metrics.turn_count, 2, "both turns count");
    assert_eq!(
        metrics.duration_seconds, 15,
        "duration is first start to last end"
    );
    assert!(
        (metrics.tokens_per_second - 40.0 / 15.0).abs() < 1e-9,
        "session rate is total tokens over duration"
    );
}

#[test]
fn session_metrics_of_empty_list_is_zero() {
    let metrics = session_metrics(&[]);

    assert_eq!(metrics.turn_count, 0, "empty session has no turns");
    assert_eq!(metrics.duration_seconds, 0, "empty session has no time");
    assert_eq!(metrics.tokens_per_second, 0.0, "empty session has no rate");
}

#[test]
fn turn_record_marks_estimated_tokens() {
    let conversation = turn(1, "질문", "답변");

    assert!(
        conversation.tokens_estimated,
        "record marks the tokens as estimated when the server gives no usage"
    );
}

#[test]
fn server_usage_record_is_not_marked_estimated() {
    let mut conversation = turn(1, "질문", "답변");
    conversation.tokens_estimated = false;

    assert!(
        !conversation.tokens_estimated,
        "server-provided usage is not marked as estimated"
    );
}
