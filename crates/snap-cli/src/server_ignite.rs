//! `server` 진입 점화 조립. 설정으로 토큰 정책과 TLS 재료를 정하고 리스너를 켠 뒤 구동함.
//! 점화 정본은 `snap_core::server::listener`이고 여기서는 재료 조립과 호출 순서만 맡음.

use std::path::Path;
use std::sync::Arc;

use snap_core::config::Config;
use snap_core::server::approval::ApprovalBoard;
use snap_core::server::auth::policy::bind_policy;
use snap_core::server::listener::BindError;
use snap_core::server::listener::BindSettings;
use snap_core::server::listener::ServerService;
use snap_core::server::listener::TlsSettings;
use snap_core::server::listener::TokenPolicy;
use snap_core::server::listener::start;

/// 점화 재료. 설정에서 읽은 값과 대기 목록 창구만 담고 로직은 두지 않음.
pub struct IgniteInput<'a> {
    /// 프로그램 설정(서버 칸이 정본).
    pub config: &'a Config,

    /// 사용자 설정 폴더 경로. 토큰 자격·TLS 기본 자리를 여기서 읽음.
    pub config_dir: &'a Path,

    /// 세션을 확인할 프로젝트 폴더.
    pub project: &'a Path,
}

/// 점화한 리스너. 서비스 구동은 호출부가 런타임에서 맡음.
pub struct Ignited {
    /// 구동할 서비스.
    pub service: ServerService,

    /// 실제로 연 수신 주소(포트 포함).
    pub addr: String,

    /// HTTPS로 떠 있는지.
    pub https: bool,
}

/// 설정대로 리스너를 점화함. 토큰 재발급 켜기와 `tls_dir`은 설정 그대로 넘김.
/// 실패 이유만 담고 값은 밝히지 않음. 소스는 호출부 런타임에서 열어야 하므로 같은 런타임에서 부름.
pub async fn ignite(input: &IgniteInput<'_>) -> Result<Ignited, BindError> {
    let policy = bind_policy(
        &input.config.server.bind_address,
        input.config.server.allow_external,
    )?;
    // 토큰 정책: `rotate_token`이 켜져 있으면 시작마다 재발급, 아니면 자격 창구에서 읽음.
    // 정책 실패는 리스너 점화 실패로 옮겨 값은 밝히지 않음.
    let token = TokenPolicy::new(policy, input.config.server.rotate_token, input.config_dir)
        .map_err(|error| match error {
            snap_core::server::listener::TokenPolicyError::TokenMissing => BindError::TokenMissing,
            _ => BindError::ListenFailed,
        })?;
    let board = Arc::new(ApprovalBoard::new());
    // TLS 재료는 설정 `tls_dir`이 있으면 그 폴더, 없으면 설정 폴더 아래 기본 자리.
    let tls = TlsSettings {
        dir: input
            .config
            .server
            .tls_dir
            .as_deref()
            .map(std::path::PathBuf::from),
    };
    let server = start(&BindSettings {
        settings: &input.config.server,
        token: &token,
        tls: Some(&tls),
        project: input.project,
        board: &board,
    })
    .await?;
    Ok(Ignited {
        service: server.service,
        addr: server.local_addr,
        https: server.https,
    })
}
