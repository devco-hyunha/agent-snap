//! 델타 감시 배선 시험 공용 재료. 델타 조각 만들기, 모은 본문 잠금 손, 표시 콜백 세기.

use std::sync::Arc;
use std::sync::Mutex;

use snap_core::llm::ChunkDelta;
use snap_core::llm::FieldText;

/// 감시 도달 확인에 쓰는 델타 조각 수. 코어 감시 시험과 같은 개수.
pub const CHUNK_COUNT: usize = 24;

/// 본문 델타 조각 하나.
pub fn chunk(text: &str) -> ChunkDelta {
    ChunkDelta {
        content: FieldText::Text(text.to_owned()),
        reasoning: Vec::new(),
        tool_calls: Vec::new(),
        unknown_fields: Default::default(),
        usage: None,
        finish_reason: None,
    }
}

/// 모은 델타 본문 잠금 손.
pub type SeenTexts = Arc<Mutex<Vec<String>>>;

/// 잠금 손 값을 복사해 꺼냄. 잠금이 깨져도 안을 그대로 씀.
pub fn locked(values: &SeenTexts) -> Vec<String> {
    values
        .lock()
        .unwrap_or_else(|error| error.into_inner())
        .clone()
}

/// 표시 콜백 호출 세기 상태. 클로저가 자기 것을 들어야 하므로 잠금 손으로 공유함.
#[derive(Clone)]
pub struct Counter(Arc<Mutex<usize>>);

impl Counter {
    /// 세기 0으로 시작하는 잠금 손.
    pub fn new() -> Self {
        Self(Arc::new(Mutex::new(0)))
    }

    /// 세기 하나 올림.
    pub fn bump(&self) {
        *self.0.lock().unwrap_or_else(|error| error.into_inner()) += 1;
    }

    /// 지금까지 세기.
    pub fn count(&self) -> usize {
        *self.0.lock().unwrap_or_else(|error| error.into_inner())
    }
}