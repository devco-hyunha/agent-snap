//! 감시 트레이트. 청크 감시·스텝 감시 계약만 담음.

use serde_json::Value;

use crate::llm::ChunkDelta;
use crate::monitor::detect::Detection;

/// 스트림 감시 계약. 감시기는 규칙 기반, 판정 모델이 같은 트레이트로 들어옴(09 이음).
///
/// 구현체는 감시 태스크에서 따로 돌며 스트림 표시 경로를 막지 않음.
/// 감지 이후의 중단·교정 동작은 `correct::CorrectionLoop`이 이음.
pub trait Monitor: Send + Sync {
    /// 청크 감시. content와 reasoning 델타를 받아 감지 결과를 돌려줌.
    fn on_chunk(&mut self, chunk: &ChunkDelta) -> Detection;

    /// 스텝 감시. 도구 호출 이름과 인자를 받아 감지 결과를 돌려줌.
    fn on_step(&mut self, tool_name: &str, arguments: &Value) -> Detection;
}
