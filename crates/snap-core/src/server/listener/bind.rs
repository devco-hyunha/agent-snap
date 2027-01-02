//! 리스너 점화 조립. 설정으로 수신 주소·포트를 열고 인증 정책·전송 방식을 정함.
//! 외부 바인딩이면 토큰 없으면 시작 거부, TLS 설정이 있으면 HTTPS.
//! 실패 이유는 `bind_error`, 설정 재료는 `bind_settings`, 점화 결과 타입은 `bind_server`가 맡음.

use std::sync::Arc;

use tokio::net::TcpListener;
use tokio_rustls::TlsAcceptor;
use tokio_util::sync::CancellationToken;

use crate::server::auth::policy::BindPolicy;
use crate::server::auth::policy::bind_policy;
use crate::server::auth::policy::requires_token;
use crate::server::diff::board::CommentBoard;
use crate::server::listener::bind_error::BindError;
use crate::server::listener::bind_server::FilledRouter;
use crate::server::listener::bind_server::HttpsService;
use crate::server::listener::bind_server::RunningServer;
use crate::server::listener::bind_server::ServerService;
use crate::server::listener::bind_settings::BindSettings;
use crate::server::listener::routes::AppState;
use crate::server::listener::routes::make_router;
use crate::server::listener::tls::listener::TlsListener;
use crate::server::listener::tls::load_or_issue;
use crate::server::listener::token::TokenPolicy;

/// 설정대로 리스너를 점화함. 정책 확인 실패는 소스를 열기 전에 거부.
/// 소스는 호출부 런타임에서 열어 그 런타임이 서비스를 구동함(다른 런타임으로 옮기면 수락이 멈춤).
pub async fn start(settings: &BindSettings<'_>) -> Result<RunningServer, BindError> {
    let policy = bind_policy(
        &settings.settings.bind_address,
        settings.settings.allow_external,
    )?;
    require_token_for(policy, settings.token)?;
    let shutdown = CancellationToken::new();
    // HTTPS인지 먼저 정한 뒤 소스를 엶. 소스는 한 곳만 소유함.
    if matches!(policy, BindPolicy::External) && settings.tls.is_some() {
        let service = https_service(settings, shutdown.clone()).await?;
        let local_addr = service.local_addr().map_err(|_| BindError::ListenFailed)?;
        return Ok(RunningServer {
            service: ServerService::Https(service),
            local_addr: local_addr.to_string(),
            https: true,
            shutdown,
        });
    }
    let listener = bind_tcp_listener(policy, settings).await?;
    let local_addr = listener.local_addr().map_err(|_| BindError::ListenFailed)?;
    Ok(RunningServer {
        service: ServerService::Http(axum::serve::serve(
            listener,
            stateful_router(settings, shutdown.clone()),
        )),
        local_addr: local_addr.to_string(),
        https: false,
        shutdown,
    })
}

/// 루프백 포트 충돌 시 동적 포트(0)로 안전 폴백. 외부 바인딩은 지정 포트만 허용.
async fn bind_tcp_listener(
    policy: BindPolicy,
    settings: &BindSettings<'_>,
) -> Result<TcpListener, BindError> {
    let address = format!(
        "{}:{}",
        settings.settings.bind_address, settings.settings.port
    );
    match TcpListener::bind(&address).await {
        Ok(listener) => Ok(listener),
        Err(_) if matches!(policy, BindPolicy::Loopback) && settings.settings.port != 0 => {
            let fallback = format!("{}:0", settings.settings.bind_address);
            TcpListener::bind(&fallback)
                .await
                .map_err(|_| BindError::ListenFailed)
        }
        Err(_) => Err(BindError::ListenFailed),
    }
}

/// 외부 바인딩 정책이면 토큰을 강제함.
fn require_token_for(policy: BindPolicy, token: &TokenPolicy) -> Result<(), BindError> {
    if requires_token(policy) && !token.has_token() {
        return Err(BindError::TokenMissing);
    }
    Ok(())
}

/// 외부 바인딩용 HTTPS 서비스를 만듦. 로컬 CA 재료를 읽고 소트를 연 뒤 수락기를 붙임.
async fn https_service(
    settings: &BindSettings<'_>,
    shutdown: CancellationToken,
) -> Result<HttpsService, BindError> {
    // 호출부에서 `settings.tls`가 참임을 확인했으므로 언랩이 실패하지 않음.
    let tls = settings.tls.ok_or(BindError::TlsFailed)?;
    let address = format!(
        "{}:{}",
        settings.settings.bind_address, settings.settings.port
    );
    let listener = TcpListener::bind(&address)
        .await
        .map_err(|_| BindError::ListenFailed)?;
    let material = load_or_issue(tls.dir.as_deref(), tls)?;
    let acceptor = Arc::new(TlsAcceptor::from(Arc::new(material.server_config)));
    Ok(axum::serve::serve(
        TlsListener::new(listener, acceptor),
        stateful_router(settings, shutdown),
    ))
}

/// 요청 상태까지 찬 라우터를 만듦. 배선 정본은 `routes`가 맡음.
/// 토큰 정책·승인 창구·실행 재료는 점화 설정에서 그대로 받아야 요청 토큰과 비교가 맞고
/// 등록한 승인이 보이며 턴 실실행이 실제로 돌아감.
fn stateful_router(settings: &BindSettings<'_>, shutdown: CancellationToken) -> FilledRouter {
    let persisted = crate::server::approval::pattern_store::init_pattern_store(
        settings.config_dir,
        settings.project,
    );
    crate::server::approval::session_allow::seed_pattern_allows(persisted);
    make_router().with_state(AppState {
        token: Arc::new(settings.token.clone()),
        board: Arc::clone(settings.board),
        project: settings.project.to_path_buf(),
        config: Arc::clone(settings.config),
        config_dir: settings.config_dir.to_path_buf(),
        live: Arc::clone(settings.live),
        interrupts: Arc::clone(settings.interrupts),
        queues: Arc::clone(settings.queues),
        comments: Arc::new(CommentBoard::new()),
        prompts: Arc::new(crate::agent::PromptFreezeBoard::new()),
        runtime_settings: Arc::new(
            crate::server::listener::routes::RuntimeSettingsBoard::from_config(settings.config),
        ),
        workspace: Arc::new(crate::server::listener::routes::WorkspaceBoard::new(
            settings.project,
        )),
        shutdown,
    })
}
