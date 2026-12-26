//! 세션 라우트 데이터 타입. 요청 문맥과 처리 결과 모양만 담고 로직은 두지 않음.

use std::path::Path;
use std::sync::Arc;

use crate::config::secret_string::SecretString;
use crate::config::types::Config;
use crate::server::approval::ApprovalBoard;
use crate::server::session::body_types::AddressResponseBody;
use crate::server::session::body_types::ContinueResponseBody;
use crate::server::session::body_types::CreateResponseBody;
use crate::server::session::body_types::ListResponseBody;
use crate::server::session::body_types::RenameResponseBody;
use crate::server::session::body_types::SettingsResponseBody;
use crate::server::session::body_types::TurnResponseBody;
use crate::server::session::interrupt_board::InterruptBoard;
use crate::server::session::rejection::Rejection;
use crate::server::stream::live_board::LiveBoard;

/// 서버 라우터가 매 요청에 넘기는 문맥. 요청마다 확인하는 토큰 자격만 담음.
#[derive(Debug, Clone)]
pub struct RouterContext {
    /// 기대 토큰. Debug에 값이 나오지 않음.
    pub token: SecretString,
}

/// 턴 실실행 재료. 경로·설정·실행 중 이벤트 자리를 한 자료로 묶음.
pub struct TurnRouteMaterials<'a> {
    /// 세션을 확인할 프로젝트 폴더. 지목 범위 확인과 도구 실행 기준에 같이 씀.
    pub project_dir: &'a Path,

    /// 프로그램 설정.
    pub config: &'a Config,

    /// 사용자 설정 폴더 경로.
    pub config_dir: &'a Path,

    /// 실행 중 쌓인 실시간 이벤트 자리.
    pub live: Arc<LiveBoard>,

    /// 확인 요청을 올릴 대기 목록. 요청 발생 알림을 여기에 딴다.
    pub approval: Arc<ApprovalBoard>,

    /// 세션별 interrupt 표시 자리. 실행 중 멈춤 요청을 이 자리로 읽음.
    pub interrupts: Arc<InterruptBoard>,

    /// 세션별 중간 지시 큐 자리. 지시 요청이 쌓고 턴 실행이 가져감.
    pub queues: Arc<crate::server::session::queue_board::QueueBoard>,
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

/// 라우트 성공 본문. 지목·이어 가기·생성·턴 중 하나.
/// 응답 모양은 이 정본이 정하고, 직렬화는 핸들러가 부름.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
#[serde(untagged)]
pub enum RouteBody {
    /// 지목(`GET /session/:id`) 결과 본문.
    Addressed(AddressResponseBody),

    /// 이어 가기(`POST /session/:id/continue`) 결과 본문.
    Continued(ContinueResponseBody),

    /// 세션 목록 조회(`GET /sessions`) 결과 본문.
    Listed(ListResponseBody),

    /// 새 세션 생성(`POST /sessions`) 결과 본문.
    Created(CreateResponseBody),

    /// 세션 이름 변경(`PATCH /sessions/:id`) 결과 본문.
    Renamed(RenameResponseBody),

    /// 세션 아카이브(`DELETE /sessions/:id`) 결과 본문. 이름 한 칸만 싣음.
    Archived(RenameResponseBody),

    /// 설정 조회(`GET /settings`) 결과 본문.
    Settings(SettingsResponseBody),

    /// 턴 실행(`POST /sessions/:id/turn`) 결과 본문.
    Turned(TurnResponseBody),
}
