//! 감시 트레이트. 청크 감시·스텝 감시 계약만 담음.
//! 판정 모델 수용 지점은 `on_chunk`·`on_step`.

use serde_json::Value;

use crate::llm::ChunkDelta;
use crate::monitor::detect::Detection;

/// 스트림 감시 계약. 감시체는 감시 태스크에서 따로 돌며 스트림 표시 경로를 막지 않음.
/// 판정 모델 구현도 같은 트레이트로 합류. 감지 이후의 중단·교정은 `correct::CorrectionLoop`이 이음.
pub trait Monitor: Send + Sync {
    /// 청크 감시. content와 reasoning 델타를 받아 감지 결과를 반환.
    /// 판정 모델이 채우는 지점.
    fn on_chunk(&mut self, chunk: &ChunkDelta) -> Detection;

    /// 스텝 감시. 도구 호출 이름과 인자를 받아 감지 결과를 반환.
    /// 판정 모델이 채우는 지점.
    fn on_step(&mut self, tool_name: &str, arguments: &Value) -> Detection;
}
