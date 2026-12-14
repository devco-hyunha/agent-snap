//! 복원 상태를 클라이언트 수신자로 연결함. `StreamState`만 감쌈.

use std::sync::Arc;
use std::sync::Mutex;
use std::time::Instant;

use crate::llm::ChunkDelta;
use crate::llm::SseError;
use crate::llm::StreamState;
use crate::llm::client::error::TransportError;
use crate::llm::client::stream::StreamOutcome;
use crate::llm::client::token_times::TokenTimes;
use crate::llm::client::traits::StreamReceiver;

/// 조각마다 부르는 델타 훅 슬롯. 전송 클론이 함께 쓰므로 잠금으로 감쌈.
pub type SharedDeltaHook = Arc<Mutex<Box<dyn FnMut(&ChunkDelta) + Send>>>;

/// 복원 상태를 그대로 쓰는 스트림 수신자.
/// 첫 실패 이후에는 같은 복원 상태로 결과를 내지 않음.
pub struct RestoreReceiver {
    /// 복원 상태. SSE·델타 규칙 정본.
    state: StreamState,

    /// 요청 시작과 토큰 시각 기록.
    times: TokenTimes,

    /// 첫 복원 실패. 성공으로 오해할 결과를 막는 기준.
    failure: Option<SseError>,

    /// 스트림이 한 번 끝났는지.
    is_closed: bool,

    /// 조각마다 부르는 델타 훅 슬롯. 대화형 델타 표시 배선이 씀.
    on_delta: Option<SharedDeltaHook>,
}

impl std::fmt::Debug for RestoreReceiver {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RestoreReceiver")
            .field("state", &self.state)
            .field("times", &self.times)
            .field("failure", &self.failure)
            .field("is_closed", &self.is_closed)
            .finish_non_exhaustive()
    }
}

impl RestoreReceiver {
    /// 요청 시작 시각만 받는 수신자 열기.
    pub fn new(request_start: Instant) -> Self {
        Self {
            state: StreamState::new(),
            times: TokenTimes::new(request_start),
            failure: None,
            is_closed: false,
            on_delta: None,
        }
    }

    /// 조각마다 부르는 델타 훅 슬롯을 얹음. 대화형 델타 표시 배선이 씀.
    #[must_use]
    pub fn with_delta_hook_slot(mut self, on_delta: SharedDeltaHook) -> Self {
        self.on_delta = Some(on_delta);
        self
    }

    /// 첫 복원 실패를 남기고 전송 오류로 냄.
    fn fail(&mut self, error: SseError) -> TransportError {
        self.failure = Some(error.clone());
        TransportError::stream(error)
    }

    /// 받은 첫 복원 실패를 전송 오류로 옮김.
    fn stored_error(&self) -> Option<TransportError> {
        let error = self.failure.clone()?;
        Some(TransportError::stream(error))
    }
}

impl StreamReceiver for RestoreReceiver {
    /// 바이트 조각을 복원에 넣고 합침.
    /// 표시 훅 슬롯이 있으면 이번 조각에 새로 붙은 델타를 함께 넘김(스트림 표시 배선).
    fn push(&mut self, bytes: &[u8]) -> Result<(), TransportError> {
        if self.is_closed {
            return Err(TransportError::closed());
        }
        if let Some(error) = self.stored_error() {
            return Err(error);
        }
        let before = self.state.delta();
        self.state.push(bytes).map_err(|error| self.fail(error))?;
        let after = self.state.delta();
        // 표시 훅 슬롯과 새 델타가 모두 있으면 훅에 차이만 넘김.
        if let (Some(on_delta), Some(grown)) =
            (self.on_delta.as_ref(), grown_delta(&before, &after))
        {
            let mut guard = on_delta.lock().unwrap_or_else(|e| e.into_inner());
            guard(&grown);
        }
        self.times
            .record(after.content.len() + after.reasoning.len());
        Ok(())
    }

    /// 스트림 끝. 마지막까지 합친 결과 반환.
    fn finish(&mut self) -> Result<StreamOutcome, TransportError> {
        self.is_closed = true;
        if let Some(error) = self.stored_error() {
            return Err(error);
        }
        self.state.finish().map_err(|error| self.fail(error))?;
        Ok(StreamOutcome {
            delta: self.state.delta(),
            timings: self.times.timings(),
        })
    }
}

/// 직전 델타와 지금 델타의 차이만 새 델타로 만듦. 새로 붙은 것이 없으면 없음.
fn grown_delta(before: &crate::llm::Delta, after: &crate::llm::Delta) -> Option<ChunkDelta> {
    // 표시에 닿는 값(본문·생각·모르는 필드·사용량·종료 이유)에 변화가 있을 때만 넘김.
    // 변화가 없으면 훅이 다시 불려 화면에 중복 표시되는 것을 막음.
    let unchanged = before.content == after.content
        && before.reasoning == after.reasoning
        && before.unknown_fields == after.unknown_fields
        && before.usage == after.usage
        && before.finish_reason == after.finish_reason
        && before.tool_calls == after.tool_calls;
    if unchanged {
        return None;
    }
    let content = after.content.strip_prefix(&before.content)?;
    let reasoning = after
        .reasoning
        .strip_prefix(&before.reasoning)
        .map(str::to_owned);
    if content.is_empty() && reasoning.is_none() {
        return None;
    }
    Some(ChunkDelta {
        content: crate::llm::FieldText::Text(content.to_owned()),
        reasoning: reasoning
            .map(|text| vec![crate::llm::FieldText::Text(text)])
            .unwrap_or_default(),
        tool_calls: Vec::new(),
        unknown_fields: std::collections::BTreeMap::new(),
        usage: None,
        finish_reason: None,
    })
}
