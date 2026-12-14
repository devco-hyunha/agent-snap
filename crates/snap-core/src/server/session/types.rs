//! 세션 라우트 데이터 타입. 요청 문맥과 처리 결과 모양만 담고 로직은 두지 않음.

use crate::config::secret_string::SecretString;
use crate::server::session::body::AddressResponseBody;
use crate::server::session::body::ContinueResponseBody;
use crate::server::session::rejection::Rejection;

/// 서버 라우터가 매 요청에 넘기는 문맥. 요청마다 확인하는 토큰 자격만 담음.
#[derive(Debug, Clone)]
pub struct RouterContext {
    /// 기대 토큰. Debug에 값이 나오지 않음.
    pub token: SecretString,
}

/// 라우트 처리 결과. 상태 코드와 거부 이유, 성공 시 본문.
#[derive(Debug, Clone, PartialEq)]
pub struct RouteOutcome {
    /// 응답 상태 코드.
    pub status: u16,

    /// 거부 이유. 통과하면 없음.
    pub rejection: Option<Rejection>,

    /// 성공 응답 본문. 거부이면 없음.
    pub body: Option<RouteBody>,
}

/// 라우트 성공 본문. 지목과 이어 가기 중 하나.
/// 응답 모양은 이 정본이 정하고, 직렬화는 핸들러가 부름.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
#[serde(untagged)]
pub enum RouteBody {
    /// 지목(`GET /session/:id`) 결과 본문.
    Addressed(AddressResponseBody),

    /// 이어 가기(`POST /session/:id/continue`) 결과 본문.
    Continued(ContinueResponseBody),
}
