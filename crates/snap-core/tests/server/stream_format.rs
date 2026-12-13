//! 스트리밍 표시 서식 시험. 신호→SSE 표준 필드 서식 이벤트 변환.

use snap_core::consts::server::STREAM_EVENT_DELTA;
use snap_core::consts::server::STREAM_EVENT_END;
use snap_core::consts::server::STREAM_EVENT_ERROR;
use snap_core::llm::SseError;
use snap_core::server::stream::format::format_signals;
use snap_core::server::stream::types::Signal;

#[test]
fn delta_signal_formats_with_delta_event_name() {
    let events = format_signals(
        vec![Signal::Delta {
            payload: r#"{"choices":[]}"#.to_owned(),
        }],
        1,
    );

    assert_eq!(events[0].event, STREAM_EVENT_DELTA);
    assert_eq!(events[0].id, 1);
    assert_eq!(events[0].data, r#"{"choices":[]}"#);
}

#[test]
fn ids_increase_by_one_per_delta() {
    let events = format_signals(
        vec![
            Signal::Delta {
                payload: "a".to_owned(),
            },
            Signal::Delta {
                payload: "b".to_owned(),
            },
            Signal::Delta {
                payload: "c".to_owned(),
            },
        ],
        1,
    );

    let ids: Vec<u64> = events.iter().map(|event| event.id).collect();
    assert_eq!(ids, vec![1, 2, 3]);
}

#[test]
fn start_index_offset_is_kept() {
    let events = format_signals(
        vec![Signal::Delta {
            payload: "a".to_owned(),
        }],
        7,
    );

    assert_eq!(events[0].id, 7, "reconnect resume keeps id base");
}

#[test]
fn end_signal_carries_finish_reason_and_delta() {
    let events = format_signals(
        vec![Signal::End {
            finish_reason: Some("stop".to_owned()),
            delta: snap_core::llm::Delta {
                content: "가나".to_owned(),
                ..snap_core::llm::Delta::default()
            },
        }],
        1,
    );

    assert_eq!(events[0].event, STREAM_EVENT_END);
    let parsed: serde_json::Value =
        serde_json::from_str(&events[0].data).expect("end data is json");
    assert_eq!(parsed["finish_reason"], "stop");
    assert_eq!(parsed["content"], "가나");
}

#[test]
fn error_signal_formats_with_error_event_name() {
    let events = format_signals(
        vec![Signal::Error {
            error: SseError::format(2, snap_core::llm::ChunkErrorKind::Syntax),
        }],
        1,
    );

    assert_eq!(events[0].event, STREAM_EVENT_ERROR);
    assert!(!events[0].data.is_empty());
}
