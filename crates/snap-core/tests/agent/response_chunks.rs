//! 응답 조각 재료. content·도구 호출 조각 원문과 모의 서버 본문 옮김.
//! 루프 입력 재료(`loop/materials`)와 함께 쓰면 왕복 한 라운드분이 완성됨.

use crate::payload::data_line;
use crate::payload::delta_payload;
use crate::script::StreamStep;
use crate::script::StreamStop;

/// content 조각 원문.
pub(crate) fn content_chunk(text: &str) -> String {
    data_line(&delta_payload(serde_json::json!({ "content": text })))
}

/// 도구 호출 조각 원문. `id`·`function.name`·`function.arguments`.
pub(crate) fn tool_call_chunk(id: &str, name: &str, arguments: &str) -> String {
    data_line(&delta_payload(serde_json::json!({
        "tool_calls": [{
            "index": 0,
            "id": id,
            "function": { "name": name, "arguments": arguments }
        }]
    })))
}

/// 모의 서버 본문 규칙으로 조각을 옮김.
pub(crate) fn body_steps(chunks: &[String]) -> Vec<StreamStep> {
    let mut steps: Vec<StreamStep> = chunks
        .iter()
        .map(|chunk| StreamStep::chunk(chunk.clone()))
        .collect();
    steps.push(StreamStep::Stop(StreamStop::End));
    steps
}
