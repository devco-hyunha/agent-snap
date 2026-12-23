//! interrupt 라우트 데이터 타입. 실행 멈춤 요청의 문맥·거부 구분·결과 모양만 담고 로직은 두지 않음.

use std::sync::Arc;

use crate::config::secret_string::SecretString;
use crate::server::session::interrupt_board::InterruptBoard;
use crate::server::stream::live_board::LiveBoard;

/// interrupt 라우터가 매 요청에 넘기는 문맥. 토큰 자격과 멈춤 표시 자리, 실행 중 이벤트 자리를 담음.
pub struct InterruptContext<'a> {
    /// 기대 토큰. Debug에 값이 나오지 않음.
    pub token: &'a SecretString,

    /// 세션별 interrupt 표시 자리. 요청마다 멈춤 표시를 세움.
    pub interrupts: &'a InterruptBoard,

    /// 실행 중 쌓인 실시간 이벤트 자리. 멈춤 표시를 여기에 남김.
    pub live: &'a Arc<LiveBoard>,
}

/// interrupt 라우트 거부 구분. 승인 쪽 거부와 섞지 않고 interrupt 응답 전용으로 둔다.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InterruptRejection {
    /// 토큰 인증을 통과하지 못함.
    AuthRejected,

    /// 프로젝트 폴더 아래 `.snap/sessions/` 세션이 아니어서 거부.
    ScopeRejected,

    /// 지정한 ID가 세션 목록에 없음.
    NotFound,

    /// 멈춘 지점을 저장하지 못함.
    StoreFailed,
}

/// 라우트 처리 결과. 상태 코드와 거부 이유만 담음(성공 본문 없음).
#[derive(Debug, Clone, PartialEq)]
pub struct InterruptOutcome {
    /// 응답 상태 코드.
    pub status: u16,

    /// 거부 이유. 통과하면 없음.
    pub rejection: Option<InterruptRejection>,
}
