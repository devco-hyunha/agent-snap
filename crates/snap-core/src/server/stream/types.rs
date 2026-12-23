//! 스트리밍 라우트 데이터 타입. 요청 문맥·표시 신호·서식 이벤트 모양만 담고 로직은 두지 않음.

use crate::config::secret_string::SecretString;
use crate::llm::Delta;
use crate::llm::SseError;
use crate::server::session::rejection::Rejection;
use crate::server::stream::live_board::LiveBoard;

/// 스트리밍 라우터가 매 요청에 넘기는 문맥. 요청마다 확인하는 토큰 자격만 담음.
#[derive(Debug, Clone)]
pub struct StreamContext {
    /// 기대 토큰. Debug에 값이 나오지 않음.
    pub token: SecretString,
}

/// 라우트 처리 결과. 상태 코드와 거부 이유, 통과 시 서식 이벤트 목록.
#[derive(Debug, Clone, PartialEq)]
pub struct StreamOutcome {
    /// 응답 상태 코드.
    pub status: u16,

    /// 거부 이유. 통과하면 없음.
    pub rejection: Option<Rejection>,

    /// 통과 시 보낼 SSE 서식 이벤트 목록. 거부이면 빈 목록.
    pub events: Vec<FormattedEvent>,
}

/// 서식화된 SSE 이벤트 하나. `format` 모듈이 만듦(로직 없음).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormattedEvent {
    /// `event:` 줄 값(이벤트 이름: `delta`·`end`·`error`).
    pub event: &'static str,

    /// `id:` 줄 값(재연결 기준 이벤트 번호). 1부터 순서대로.
    pub id: u64,

    /// `data:` 줄 내용 한 줄.
    pub data: String,
}

/// 실시간 세션 스트림 라우터가 매 요청에 넘기는 문맥. 토큰 자격과 실행 중 이벤트 보관 자리를 함께 담음.
pub struct LiveContext<'a> {
    /// 기대 토큰. Debug에 값이 나오지 않음.
    pub token: &'a SecretString,

    /// 실행 중 쌓인 이벤트 보관 자리.
    pub board: &'a LiveBoard,
}

/// 표시 신호. 클라이언트로 보내는 단위 이벤트 하나.
#[derive(Debug, Clone, PartialEq)]
pub enum Signal {
    /// 델타 표시. 청크 JSON 원문 그대로(재구성 금지).
    Delta {
        /// 청크 `data` 페이로드 원문.
        payload: String,
    },

    /// 종료 신호. 종료 이유와 끝까지 합친 델타.
    End {
        /// `choices[0].finish_reason` 문자열. 한 번도 없으면 없음.
        finish_reason: Option<String>,

        /// 끝까지 합친 하나의 응답(02 델타 정본 결과).
        delta: Delta,
    },

    /// 오류 신호. 가린 서버 오류 요약만.
    Error {
        /// 스트림 오류(가린 요약 포함).
        error: SseError,
    },
}

/// 표시 신호 정하는 중의 실패. 업스트림 형식 오류만 둠.
#[derive(Debug, Clone, PartialEq)]
pub enum SignalError {
    /// 업스트림 줄·JSON 형식 오류.
    Format(SseError),
}
