//! 중간 지시 큐 라우트 데이터 타입. 요청 문맥·거부 구분·결과 모양만 담고 로직은 두지 않음.

use std::sync::Arc;

use crate::config::secret_string::SecretString;
use crate::server::session::queue_board::QueueBoard;
use crate::server::stream::live_board::LiveBoard;

/// 지시 라우터가 매 요청에 넘기는 문맥. 토큰 자격과 큐 자리, 실행 중 이벤트 자리를 담음.
pub struct QueueContext<'a> {
    /// 기대 토큰. Debug에 값이 나오지 않음.
    pub token: &'a SecretString,

    /// 세션별 중간 지시 큐 자리. 요청마다 지시를 쌓음.
    pub queues: &'a QueueBoard,

    /// 실행 중 쌓인 실시간 이벤트 자리. 큐 초과 거부 이유를 여기에 남김.
    pub live: &'a Arc<LiveBoard>,

    /// 큐 깊이 상한(설정 `agent.queue_depth`).
    pub depth: usize,
}

/// 지시 라우트 거부 구분. 세션 라우트 거부와 섞지 않고 지시 응답 전용으로 둠.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QueueRejection {
    /// 토큰 인증을 통과하지 못함.
    AuthRejected,

    /// 프로젝트 폴더 아래 `.snap/sessions/` 세션이 아니어서 거부.
    ScopeRejected,

    /// 지정한 ID가 세션 목록에 없음.
    NotFound,

    /// 요청 본문을 해석하지 못했거나 지시 문장이 비어 있음.
    BodyRejected,

    /// 큐가 가득 차서 새 지시를 쌓지 못함.
    QueueFull,

    /// 큐 자리 잠금을 못 얻음. 한도 초과가 아님.
    BoardFailed,
}

/// 라우트 처리 결과. 상태 코드·거부 이유·거부 문구만 담음(성공 본문 없음).
#[derive(Debug, Clone, PartialEq)]
pub struct QueueOutcome {
    /// 응답 상태 코드.
    pub status: u16,

    /// 거부 이유. 통과하면 없음.
    pub rejection: Option<QueueRejection>,

    /// 거부 이유 문구. 큐 초과만 싣고 그 밖은 없음.
    pub reason: Option<String>,
}

/// 지시를 쌓지 못한 이유. 한도 초과와 잠금 실패를 섞지 않음.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PushError {
    /// 큐가 한도에 닿음.
    Full,

    /// 큐 자리의 잠금을 못 얻음. 한도 초과가 아님.
    BoardLocked,
}

/// 큐 지시를 수정하지 못한 이유.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpdateError {
    /// 지정한 인덱스가 큐에 없음.
    IndexOutOfRange,

    /// 큐 자리의 잠금을 못 얻음.
    BoardLocked,
}

/// 큐 지시를 빼내지 못한 이유.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RemoveError {
    /// 지정한 인덱스가 큐에 없음.
    IndexOutOfRange,

    /// 큐 자리의 잠금을 못 얻음.
    BoardLocked,
}
