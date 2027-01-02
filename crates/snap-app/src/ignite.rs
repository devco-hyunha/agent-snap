//! 코어 프로세스 Axum 점화. `snap-cli`의 `server_ignite`와 같은 관행으로
//! 설정을 읽고 리스너를 점화해 `Ignited` 결과를 돌려줌.

use std::path::Path;
use std::sync::Arc;

use snap_core::config::Config;
use snap_core::config::SecretString;
use snap_core::server::approval::ApprovalBoard;
use snap_core::server::auth::policy::bind_policy;
use snap_core::server::listener::BindError;
use snap_core::server::listener::BindSettings;
use snap_core::server::listener::ServerService;
use snap_core::server::listener::TlsSettings;
use snap_core::server::listener::TokenPolicy;
use snap_core::server::listener::start;
use snap_core::server::session::InterruptBoard;
use snap_core::server::session::QueueBoard;
use snap_core::server::stream::LiveBoard;
use tokio_util::sync::CancellationToken;

/// 점화 재료. 설정과 폴더 경로만 담고 로직은 두지 않음.
pub struct IgniteInput<'a> {
    /// 프로그램 설정(서버 칸이 정본).
    pub config: Arc<Config>,
    /// 사용자 설정 폴더 경로. 토큰 자격·TLS 기본 자리.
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
    /// 실행 중 쌓인 실시간 이벤트 자리. 구동까지 수명을 지킴.
    pub live: Arc<LiveBoard>,
    /// 요청 인증 토큰. 프론트 연결 창구에서 그대로 씀.
    pub token: SecretString,
    /// 내장 서버와 활성 PTY를 정상 종료할 취소 토큰.
    pub shutdown: CancellationToken,
}

/// 설정대로 리스너를 점화함. 실패 이유는 담고 값은 밝히지 않음.
pub async fn ignite(input: &IgniteInput<'_>) -> Result<Ignited, BindError> {
    let settings = &input.config.server;
    let policy = bind_policy(&settings.bind_address, settings.allow_external)?;
    // 토큰 정책: 재발급 켜짐이면 시작마다 재발급, 아니면 자격 창구에서 읽음.
    let token =
        TokenPolicy::new(policy, settings.rotate_token, input.config_dir).map_err(|error| {
            match error {
                snap_core::server::listener::TokenPolicyError::TokenMissing => {
                    BindError::TokenMissing
                }
                _ => BindError::ListenFailed,
            }
        })?;
    let board = Arc::new(ApprovalBoard::new());
    let live = Arc::new(LiveBoard::new());
    let interrupts = Arc::new(InterruptBoard::new());
    let queues = Arc::new(QueueBoard::new());
    let tls = TlsSettings {
        dir: settings.tls_dir.as_deref().map(std::path::PathBuf::from),
    };
    let server = start(&BindSettings {
        settings,
        token: &token,
        tls: Some(&tls),
        project: input.project,
        board: &board,
        config: &input.config,
        config_dir: input.config_dir,
        live: &live,
        interrupts: &interrupts,
        queues: &queues,
    })
    .await?;
    Ok(Ignited {
        service: server.service,
        addr: server.local_addr,
        https: server.https,
        live,
        token: SecretString::new(token.token().expose().to_owned()),
        shutdown: server.shutdown,
    })
}
