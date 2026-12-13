//! 표시용 스트림 상태. 업스트림 청크는 델타 표시로 그대로 싣고,
//! 종료는 02 델타 정본(`llm::DeltaState`)에 합친 전체 응답과 함께 알림.
//! 델타 누적 로직은 한곳(결정 35)이므로 여기서는 복제하지 않음.

use serde_json::Value;

use crate::llm::ChunkErrorKind;
use crate::llm::DeltaState;
use crate::llm::LineState;
use crate::llm::SseError;
use crate::llm::SseEvent;
use crate::llm::redact_summary;
use crate::llm::stream_error_text;
use crate::server::stream::types::Signal;
use crate::server::stream::types::SignalError;

/// 표시용 스트림 상태. 델타 표시·종료·오류 신호를 한 흐름으로 정함.
#[derive(Debug, Default)]
pub struct StreamState {
    // 업스트림 줄 처리 상태(02 정본).
    lines: LineState,

    // 전체 응답 누적 상태(02 정본).
    delta: DeltaState,

    // 형식 오류에 밝히는 이벤트 번호. data 이벤트가 늘 때마다 1 증가.
    event_index: usize,

    // 종료를 알린 청크의 종료 이유. 한 번 오면 그대로 고정.
    finish_reason: Option<String>,

    // 스트림이 끝났는지(종료·오류 후 조각은 읽지 않음).
    is_done: bool,
}

impl StreamState {
    /// 빈 표시 상태.
    pub fn new() -> Self {
        Self::default()
    }

    /// 업스트림 바이트 조각을 넣고 나온 표시 신호 목록.
    pub fn push(&mut self, bytes: &[u8]) -> Result<Vec<Signal>, SignalError> {
        if self.is_done {
            return Ok(Vec::new());
        }
        let events = self
            .lines
            .push(bytes)
            .map_err(|error| self.format_error(ChunkErrorKind::from_split_error(&error)))?;
        self.consume(events)
    }

    /// 업스트림 스트림 끝 처리. 마지막 델타와 종료 신호를 냄.
    pub fn finish(&mut self) -> Result<Vec<Signal>, SignalError> {
        if self.is_done {
            return Ok(Vec::new());
        }
        let events = self
            .lines
            .finish()
            .map_err(|error| self.format_error(ChunkErrorKind::from_split_error(&error)))?;
        let mut signals = self.consume(events)?;
        if !self.is_done {
            signals.push(self.end_signal());
        }
        Ok(signals)
    }

    /// 잘린 UTF-8을 형식 오류로 옮김. 이벤트 번호와 종류만.
    fn format_error(&self, kind: ChunkErrorKind) -> SignalError {
        SignalError::Format(SseError::format(self.event_index + 1, kind))
    }

    /// 이벤트 목록을 신호로 바꿈. `error` 청크와 JSON 실패를 먼저 처리.
    fn consume(&mut self, events: Vec<SseEvent>) -> Result<Vec<Signal>, SignalError> {
        let mut signals = Vec::new();
        for event in events {
            match event {
                SseEvent::Data { payload } => {
                    signals.push(self.consume_data(&payload)?);
                }
                SseEvent::End => {
                    signals.push(self.end_signal());
                    break;
                }
            }
        }
        Ok(signals)
    }

    /// `data` 페이로드 하나 처리. 오류 청크·종료 이유를 먼저 보고 델타에 합침.
    fn consume_data(&mut self, payload: &str) -> Result<Signal, SignalError> {
        self.event_index += 1;
        let value: Value = serde_json::from_str(payload).map_err(|error| {
            let kind = ChunkErrorKind::from_json_error(&error);
            SignalError::Format(SseError::format(self.event_index, kind))
        })?;
        if let Some(raw) = stream_error_text(&value) {
            self.is_done = true;
            return Ok(Signal::Error {
                error: SseError::stream(redact_summary(&raw)),
            });
        }
        self.keep_finish_reason(&value);
        self.delta.apply_value(&value);
        Ok(Signal::Delta {
            payload: payload.to_owned(),
        })
    }

    /// 첫 번째로 온 `finish_reason`만 남김.
    fn keep_finish_reason(&mut self, value: &Value) {
        if self.finish_reason.is_some() {
            return;
        }
        let reason = value
            .get("choices")
            .and_then(Value::as_array)
            .and_then(|choices| choices.first())
            .and_then(|choice| choice.get("finish_reason"))
            .and_then(Value::as_str);
        if let Some(reason) = reason {
            self.finish_reason = Some(reason.to_owned());
        }
    }

    /// 종료 신호 만들기. `[DONE]`·스트림 끝에서 한 번만.
    fn end_signal(&mut self) -> Signal {
        self.is_done = true;
        Signal::End {
            finish_reason: self.finish_reason.clone(),
            delta: self.delta.current(),
        }
    }
}
