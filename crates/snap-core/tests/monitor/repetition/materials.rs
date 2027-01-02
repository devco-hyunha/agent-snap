//! 글자 반복 감시 시험 재료. 델타 본문 조각과 감시체 실행 도우미만 담는 파일.

use snap_core::llm::ChunkDelta;
use snap_core::llm::FieldText;
use snap_core::monitor::Detection;
use snap_core::monitor::DetectionCategory;
use snap_core::monitor::DetectionSignal;
use snap_core::monitor::Monitor;
use snap_core::monitor::RepetitionMonitor;

/// 본문 델타 하나.
pub(crate) fn chunk(text: &str) -> ChunkDelta {
    ChunkDelta {
        content: FieldText::Text(text.to_owned()),
        reasoning: Vec::new(),
        tool_calls: Vec::new(),
        unknown_fields: Default::default(),
        usage: None,
        finish_reason: None,
    }
}

/// 빈 글자 반복 감시체 하나.
pub(crate) fn monitor() -> RepetitionMonitor {
    RepetitionMonitor::default()
}

/// 델타를 감시체에 넣고 첫 감지의 반복 구간 정보를 반환. 감지 없으면 없음.
pub(crate) fn first_hit(
    monitor: &mut RepetitionMonitor,
    text: &str,
) -> Option<(usize, usize, String, usize)> {
    match monitor.on_chunk(&chunk(text)) {
        Detection::None => None,
        Detection::Found(hit) => {
            assert_eq!(
                hit.category,
                DetectionCategory::CharRepetition,
                "범주는 글자 반복"
            );
            match hit.signal {
                DetectionSignal::RepeatedSpan {
                    start,
                    end,
                    unit,
                    count,
                } => Some((start, end, unit, count)),
                other => panic!("unexpected signal: {other:?}"),
            }
        }
    }
}
