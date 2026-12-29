//! 승인 라우트 데이터 타입. 요청 문맥·거부 구분·결과 모양만 담고 로직은 두지 않음.

use std::sync::Arc;

use crate::config::secret_string::SecretString;
use crate::server::approval::board::ApprovalBoard;
use crate::server::stream::types::FormattedEvent;
use crate::tools::Approval;

/// 승인 라우터가 매 요청에 넘기는 문맥. 토큰 자격과 대기 목록 창구를 함께 담음.
#[derive(Clone)]
pub struct ApprovalContext {
    /// 기대 토큰. Debug에 값이 나오지 않음.
    pub token: SecretString,

    /// 대기 목록 창구. 요청마다 열쇠를 읽고 결정을 정함.
    pub board: Arc<ApprovalBoard>,
}

/// 세션 단위 승인 회신 라우터가 매 요청에 넘기는 문맥.
/// 토큰 자격과 대기 목록 창구, 지목 범위 확인에 쓸 프로젝트 폴더를 함께 담음.
pub struct ReplyContext<'a> {
    /// 기대 토큰. Debug에 값이 나오지 않음.
    pub token: &'a SecretString,

    /// 대기 목록 창구. 세션의 대기 중 첫 건에 결정을 정함.
    pub board: &'a ApprovalBoard,

    /// 세션을 확인할 프로젝트 폴더. 접근 범위 확인에 씀.
    pub project_dir: &'a std::path::Path,
}

/// 승인 라우트 거부 구분. 승인 쪽 상태만 두고 세션 라우트 거부와 섞지 않음.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApprovalRejection {
    /// 토큰 인증을 통과하지 못함.
    AuthRejected,

    /// 지정한 ID가 대기 목록에 없음.
    NotFound,

    /// 세션 단위 회신에서 지정한 세션이 접근 범위 밖.
    ScopeRejected,

    /// 요청 본문을 해석하지 못했거나 결정 값이 잘못됨.
    BodyRejected,

    /// 이미 결정이 확정된 요청에 다시 결정을 보내려 함.
    AlreadyDecided,
}

/// 라우트 처리 결과. 상태 코드와 거부 이유, 클라이언트로 보낼 서식 이벤트 목록.
#[derive(Debug, Clone, PartialEq)]
pub struct ApprovalOutcome {
    /// 응답 상태 코드.
    pub status: u16,

    /// 거부 이유. 통과하면 없음.
    pub rejection: Option<ApprovalRejection>,

    /// 클라이언트로 보낼 SSE 서식 이벤트 목록.
    pub events: Vec<FormattedEvent>,
}

/// 승인 대기 통보 신호. 클라이언트로 보내는 단위 이벤트 하나.
#[derive(Debug, Clone, PartialEq)]
pub enum ApprovalSignal {
    /// 대기 중 승인 요청 통보.
    Waiting {
        /// 대기 목록에서 받은 열쇠.
        key: String,

        /// 확인 요청 동작 단위 설명.
        description: String,
    },

    /// 승인 결정 결과 통보.
    Decided {
        /// 결정에 쓰인 열쇠.
        key: String,

        /// 확정된 승인 결과.
        approval: Approval,
    },
}

/// 결정 요청 본문. 4지 선택(`allow`·`allow_session`·`allow_pattern`·`deny`) 지원.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecisionRequest {
    /// 한 번 허용 결정.
    Allow,

    /// 이번 세션 동안 허용 결정.
    AllowSession,

    /// 패턴 영속 저장 후 허용 결정.
    AllowPattern,

    /// 거부 결정.
    Deny,
}

/// 결정 요청 본문 해석 실패 이유.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BodyError {
    /// 본문을 json으로 해석하지 못했거나 정해진 모양이 아님.
    Unparsable,

    /// 결정 값이 허락·거부가 아님.
    InvalidDecision,
}

/// 결정 요청 결과를 응답 본문으로 바꾼 값. 열쇠와 확정 승인 결과.
#[derive(Debug, Clone, PartialEq)]
pub struct DecisionBody {
    /// 결정에 쓰인 열쇠.
    pub key: String,

    /// 확정된 승인 결과.
    pub approval: Approval,
}
