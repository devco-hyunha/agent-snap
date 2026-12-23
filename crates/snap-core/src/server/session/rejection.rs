//! 세션 라우트 거부 구분과 HTTP 상태 코드 표. 세션 동작의 거부 상태를 상태 코드로 옮김.

use crate::consts::server::SESSION_AUTH_STATUS;
use crate::consts::server::SESSION_BODY_FAILED_STATUS;
use crate::consts::server::SESSION_NOT_FOUND_STATUS;
use crate::consts::server::SESSION_READ_FAILED_STATUS;
use crate::consts::server::SESSION_SCOPE_STATUS;

/// 라우트 거부 구분. 세션 동작의 실패 상태와 1:1로 대응함.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rejection {
    /// 토큰 인증을 통과하지 못함.
    AuthRejected,

    /// 프로젝트 폴더 아래 `.snap/sessions/` 세션이 아니어서 거부.
    ScopeRejected,

    /// 지정한 ID가 세션 목록에 없음.
    NotFound,

    /// 요청 본문을 해석하지 못했거나 프로젝트 경로가 비어 있음.
    BodyRejected,

    /// 세션 파일을 읽지 못함.
    ReadFailed,

    /// 턴 실행 재료를 준비하지 못함.
    TurnPrepareFailed,

    /// 턴 결과를 저장하지 못함.
    TurnStoreFailed,
}

/// 거부 구분별 HTTP 상태 코드. 변환 표의 코드 쪽 정본.
#[must_use]
pub const fn status_of(rejection: Rejection) -> u16 {
    match rejection {
        Rejection::AuthRejected => SESSION_AUTH_STATUS,
        Rejection::ScopeRejected => SESSION_SCOPE_STATUS,
        Rejection::NotFound => SESSION_NOT_FOUND_STATUS,
        Rejection::BodyRejected => SESSION_BODY_FAILED_STATUS,
        Rejection::ReadFailed => SESSION_READ_FAILED_STATUS,
        Rejection::TurnPrepareFailed => SESSION_READ_FAILED_STATUS,
        Rejection::TurnStoreFailed => SESSION_READ_FAILED_STATUS,
    }
}
