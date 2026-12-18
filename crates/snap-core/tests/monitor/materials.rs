//! 감시 배선 시험 재료. 델타 조각 만들기, 늦은 감시체, 모으는 감시체, 언어 이탈 감지 골격.

use std::sync::Arc;
use std::sync::Mutex;
use std::time::Duration;

use snap_core::llm::ChunkDelta;
use snap_core::llm::FieldText;
use snap_core::monitor::Detection;
use snap_core::monitor::DetectionCategory;
use snap_core::monitor::DetectionHit;
use snap_core::monitor::DetectionSignal;
use snap_core::monitor::Monitor;

/// 언어 이탈 감지 결과 기본 골격. 시험 재료 정본.
pub(crate) fn drift_hit() -> DetectionHit {
    DetectionHit {
        category: DetectionCategory::LanguageDrift,
        signal: DetectionSignal::ScriptRatio {
            measured: 10,
            outside: 9,
        },
        evidence: "this is a long english sentence".to_owned(),
        rule: "language_drift_ratio".to_owned(),
        measured: Some("9/10".to_owned()),
    }
}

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

/// 감시 결과가 올 때까지 잠깐 자는 감시체. 감시 태스크를 늦게 만들어 채널을 채운다.
pub(crate) struct SlowMonitor;

impl Monitor for SlowMonitor {
    /// 청크마다 잠깐 자고 감지 없음으로 답함.
    fn on_chunk(&mut self, _chunk: &ChunkDelta) -> Detection {
        std::thread::sleep(Duration::from_millis(5));
        Detection::None
    }

    /// 스텝 감시는 이 묶음 시험에서 쓰지 않음.
    fn on_step(&mut self, _tool_name: &str, _arguments: &serde_json::Value) -> Detection {
        Detection::None
    }
}

/// 모으는 감시체와 그 목록 잠금 손을 함께 받음.
pub(crate) fn collecting() -> (CollectingMonitor, Arc<Mutex<Vec<String>>>) {
    CollectingMonitor::new()
}

/// 받은 델타 본문을 모으는 감시체. 모은 목록은 잠금 손으로 공유함.
pub(crate) struct CollectingMonitor {
    /// 모은 델타 본문 목록.
    seen: Arc<Mutex<Vec<String>>>,
}

impl CollectingMonitor {
    /// 빈 목록으로 감시체를 만들고 그 목록 잠금 손도 함께 돌려줌.
    pub(crate) fn new() -> (Self, Arc<Mutex<Vec<String>>>) {
        let seen = Arc::new(Mutex::new(Vec::new()));
        (
            Self {
                seen: Arc::clone(&seen),
            },
            seen,
        )
    }
}

impl Monitor for CollectingMonitor {
    /// 받은 델타 본문을 목록에 모음.
    fn on_chunk(&mut self, chunk: &ChunkDelta) -> Detection {
        if let FieldText::Text(text) = &chunk.content {
            self.seen
                .lock()
                .unwrap_or_else(|error| error.into_inner())
                .push(text.clone());
        }
        Detection::None
    }

    /// 스텝 감시는 이 묶음 시험에서 쓰지 않음.
    fn on_step(&mut self, _tool_name: &str, _arguments: &serde_json::Value) -> Detection {
        Detection::None
    }
}

/// 잠금 손 값을 복사해 꺼냄. 잠금이 깨져도 안을 그대로 씀.
pub(crate) fn lock_of(values: &Arc<Mutex<Vec<String>>>) -> Vec<String> {
    values
        .lock()
        .unwrap_or_else(|error| error.into_inner())
        .clone()
}
