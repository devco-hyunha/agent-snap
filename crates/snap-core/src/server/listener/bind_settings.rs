//! 리스너 점화 설정 재료. 주소·포트는 서버 설정에서, 토큰·TLS 재료는 조립부가 넘김.

use std::path::Path;
use std::sync::Arc;

use crate::config::ServerSettings;
use crate::config::types::Config;
use crate::server::listener::tls::types::TlsSettings;
use crate::server::listener::token::TokenPolicy;

/// 리스너 점화 설정. 주소·포트는 `ServerSettings`에서, 토큰·TLS 재료는 조립부가 넘김.
pub struct BindSettings<'a> {
    /// 서버 설정 값(수신 주소·포트·외부 바인딩 켜기).
    pub settings: &'a ServerSettings,
    /// 토큰 정책. 외부 바인딩이면 토큰이 있어야 함.
    pub token: &'a TokenPolicy,
    /// TLS 설정. 외부 바인딩일 때 `Some`이면 HTTPS.
    pub tls: Option<&'a TlsSettings>,
    /// 세션을 확인할 프로젝트 폴더. 라우트가 이 폴더 아래 세션만 받음.
    pub project: &'a Path,
    /// 승인 대기 목록 창구. 점화한 서버가 공유할 창구를 조립부가 넘김.
    pub board: &'a Arc<crate::server::approval::ApprovalBoard>,
    /// 프로그램 설정. 턴 실실행 재료.
    pub config: &'a std::sync::Arc<Config>,
    /// 사용자 설정 폴더 경로. 턴 실실행 재료.
    pub config_dir: &'a Path,
    /// 실행 중 쌓인 실시간 이벤트 자리. 점화한 서버가 공유할 자리를 조립부가 넘김.
    pub live: &'a Arc<crate::server::stream::LiveBoard>,
    /// 세션별 interrupt 표시 자리. 점화한 서버가 공유할 자리를 조립부가 넘김.
    pub interrupts: &'a Arc<crate::server::session::InterruptBoard>,
    /// 세션별 중간 지시 큐 자리. 점화한 서버가 공유할 자리를 조립부가 넘김.
    pub queues: &'a Arc<crate::server::session::QueueBoard>,
}
