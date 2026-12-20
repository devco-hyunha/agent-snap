//! 언어 혼합 감시 시험 재료. 델타 본문 조각과 감시체 실행 도우미만 담는 파일.

use snap_core::llm::ChunkDelta;
use snap_core::llm::FieldText;
use snap_core::monitor::Detection;
use snap_core::monitor::DetectionCategory;
use snap_core::monitor::DetectionSignal;
use snap_core::monitor::LanguageMixedMonitor;
use snap_core::monitor::Monitor;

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

/// 빈 언어 혼합 감시체 하나.
pub(crate) fn monitor() -> LanguageMixedMonitor {
    LanguageMixedMonitor
}

/// 델타를 감시체에 넣고 첫 감지 신호의 구간 정보를 반환. 감지 없으면 없음.
pub(crate) fn first_hit(
    monitor: &mut LanguageMixedMonitor,
    text: &str,
) -> Option<(usize, usize, String)> {
    match monitor.on_chunk(&chunk(text)) {
        Detection::None => None,
        Detection::Found(hit) => {
            assert_eq!(
                hit.category,
                DetectionCategory::LanguageMix,
                "범주는 언어 혼합"
            );
            match hit.signal {
                DetectionSignal::ForeignScript { start, end, text } => Some((start, end, text)),
                other => panic!("unexpected signal: {other:?}"),
            }
        }
    }
}
