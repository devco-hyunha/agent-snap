//! 라우터 공유 상태 타입 정의. 로직 함수 없이 요청 상태 필드만 보유.

use std::path::PathBuf;
use std::sync::Arc;

use tokio_util::sync::CancellationToken;

use crate::agent::PromptFreezeBoard;
use crate::config::types::Config;
use crate::server::approval::ApprovalBoard;
use crate::server::diff::board::CommentBoard;
use crate::server::listener::routes::runtime_settings::RuntimeSettingsBoard;
use crate::server::listener::routes::workspace_board::WorkspaceBoard;
use crate::server::listener::token::TokenPolicy;
use crate::server::session::InterruptBoard;
use crate::server::session::QueueBoard;
use crate::server::stream::LiveBoard;

/// 라우터가 매 요청에 넘기는 상태.
/// 토큰 정책과 승인 대기 창구, 프로젝트 폴더, 턴 실행 재료를 함께 보유.
#[derive(Clone)]
pub struct AppState {
    /// 토큰 수명 정책. 요청마다 현재 토큰 조회.
    pub token: Arc<TokenPolicy>,

    /// 승인 대기 목록 창구. 요청마다 열쇠 조회와 결정 확정.
    pub board: Arc<ApprovalBoard>,

    /// 세션을 확인할 프로젝트 폴더. 점화 설정에서 수신.
    pub project: PathBuf,

    /// 프로그램 설정. 턴 실행에 사용.
    pub config: Arc<Config>,

    /// 사용자 설정 폴더 경로. 턴 실행에 사용.
    pub config_dir: PathBuf,

    /// 실행 중 쌓인 실시간 이벤트 자리. 턴 실행이 기록하고 스트림이 조회.
    pub live: Arc<LiveBoard>,

    /// 세션별 interrupt 표시 자리. interrupt 요청이 설정하고 턴 실행이 확인.
    pub interrupts: Arc<InterruptBoard>,

    /// 세션별 중간 지시 큐 자리. 지시 요청이 쌓고 턴 실행이 소비.
    pub queues: Arc<QueueBoard>,

    /// 인라인 코멘트 인메모리 보관. diff 라인 코멘트 세션별 저장과 조회.
    pub comments: Arc<CommentBoard>,

    /// 세션별 첫 턴 시스템 프롬프트 동결 보드.
    pub prompts: Arc<PromptFreezeBoard>,

    /// `/settings` 저장 직후 즉시 반영하는 런타임 설정 보드.
    pub runtime_settings: Arc<RuntimeSettingsBoard>,

    /// 멀티 워크스페이스 동적 허용 목록과 세션별 작업 폴더 고정 보드.
    pub workspace: Arc<WorkspaceBoard>,

    /// 서버 종료 신호. 취소되면 열린 PTY·스트림 정리 경로를 깨움.
    pub shutdown: CancellationToken,
}
