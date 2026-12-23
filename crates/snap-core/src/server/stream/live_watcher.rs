//! 턴 실행 중 생긴 델타 조각을 실시간 자리로 넘기는 관찰.
//! 본문 글자만 싣고, 도구 이벤트는 도구가 있는 곳에서 알리는 채널(`tools::ToolNotice`)이 정본.
//! 표시 훅은 본문·생각이 늘어난 조각만 부르고 도구 호출은 싣지 않으므로 도구 이벤트는 여기서 보지 않음.

use std::sync::Arc;

use crate::llm::ChunkDelta;
use crate::llm::FieldText;
use crate::llm::HttpTransport;
use crate::llm::RetryClient;
use crate::llm::SystemRandomSource;
use crate::server::stream::live_board::LiveBoard;
use crate::server::stream::live_contract::LiveEvent;

/// 턴 실행 중 델타를 실시간 자리로 넘기는 관찰.
pub struct LiveWatcher {
    /// 실행 중 이벤트를 쌓을 자리.
    board: Arc<LiveBoard>,

    /// 관찰 대상 세션 ID.
    session_id: String,
}

impl LiveWatcher {
    /// 세션 ID와 쌓을 자리로 관찰을 만듦.
    #[must_use]
    pub fn new(board: Arc<LiveBoard>, session_id: String) -> Self {
        Self { board, session_id }
    }

    /// 델타 훅이 얹힌 재시도 래퍼 클라이언트를 만듦.
    pub fn hooked_client(
        &self,
        client: &RetryClient<HttpTransport, SystemRandomSource>,
    ) -> RetryClient<HttpTransport, SystemRandomSource> {
        let board = Arc::clone(&self.board);
        let session_id = self.session_id.clone();
        let transport = client.inner().clone().with_delta_hook(move |chunk| {
            if let Some(text) = grown_text(chunk) {
                board.push(&session_id, LiveEvent::AssistantText { text });
            }
        });
        client.clone().with_inner(transport)
    }
}

/// 이번 조각에 실린 본문 글자. 없으면 없음.
fn grown_text(chunk: &ChunkDelta) -> Option<String> {
    match &chunk.content {
        FieldText::Text(text) if !text.is_empty() => Some(text.clone()),
        _ => None,
    }
}
