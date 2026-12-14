//! 리스너 바인딩 조립. 설정으로 수신 주소·포트를 열고 인증 정책·전송 방식을 정함.
//! 외부 바인딩이면 토큰 없으면 시작 거부, TLS 설정이 있으면 HTTPS(결정 75·76).
//! 외부 도메인은 리버스 프록시 뒤 평문으로 대기하므로 여기서는 평문 HTTP가 기본.

use std::path::Path;
use std::sync::Arc;

use tokio::net::TcpListener;
use tokio_rustls::TlsAcceptor;

use crate::config::ServerSettings;
use crate::server::auth::policy::BindPolicy;
use crate::server::auth::policy::bind_policy;
use crate::server::auth::policy::requires_token;
use crate::server::listener::routes::AppState;
use crate::server::listener::routes::make_router;
use crate::server::listener::tls::load_or_issue;
use crate::server::listener::tls_listener::TlsListener;
use crate::server::listener::tls_types::TlsError;
use crate::server::listener::tls_types::TlsSettings;
use crate::server::listener::token::TokenPolicy;

/// 라우터 서비스 타입. `serve`의 제조기 자리에 붙는 라우터(상태까지 찬 형태).
pub type FilledRouter = axum::Router<()>;

/// 평문 HTTP 서비스 타입. 리스너·제조기·서비스 종류를 한 곳에서만 표기.
/// 제조기는 라우터가 그대로 맡고, 연결 서비스는 라우터가 다시 받음.
pub type PlainService = axum::serve::Serve<TcpListener, axum::Router<()>, axum::Router<()>>;

/// TLS 서비스 타입. 리스너·제조기·서비스 종류를 한 곳에서만 표기.
pub type HttpsService = axum::serve::Serve<TlsListener, axum::Router<()>, axum::Router<()>>;

/// 리스너 점화 설정. 주소·포트는 `ServerSettings`에서, 토큰·TLS 재료는 조립부가 넘김.
pub struct BindSettings<'a> {
    /// 서버 설정 값(수신 주소·포트·외부 바인딩 켜기).
    pub settings: &'a ServerSettings,
    /// 토큰 정책. 외부 바인딩이면 토큰이 있어야 함.
    pub token: &'a TokenPolicy,
    /// TLS 설정. 외부 바인딩일 때 `Some`이면 HTTPS(결정 76).
    pub tls: Option<&'a TlsSettings>,
    /// 세션을 확인할 프로젝트 폴더. 라우트가 이 폴더 아래 세션만 받음.
    pub project: &'a Path,
    /// 승인 대기 목록 창구. 점화한 서버가 공유할 창구를 조립부가 넘김.
    pub board: &'a Arc<crate::server::approval::ApprovalBoard>,
}

/// 리스너 점화 실패 이유. 값은 밝히지 않음.
#[derive(Debug, PartialEq, Eq)]
pub enum BindError {
    /// 주소를 IP로 해석하지 못함.
    BadAddress,

    /// 외부 바인딩인데 켜기 설정이 꺼짐.
    ExternalNotAllowed,

    /// 외부 바인딩인데 토큰이 없음.
    TokenMissing,

    /// TLS 재료를 읽거나 발급하지 못함.
    TlsFailed,

    /// 수신 소스를 열지 못함.
    ListenFailed,
}

impl std::fmt::Display for BindError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        use crate::locale::server;
        match self {
            Self::BadAddress => write!(f, "{}", server::BIND_ADDRESS_FAILED),
            Self::ExternalNotAllowed => write!(f, "{}", server::BIND_EXTERNAL_DISABLED),
            Self::TokenMissing => write!(f, "{}", server::BIND_TOKEN_REQUIRED),
            Self::TlsFailed => write!(f, "{}", server::BIND_TLS_FAILED),
            Self::ListenFailed => write!(f, "{}", server::BIND_LISTEN_FAILED),
        }
    }
}

/// 표준 오류 구현. 문구는 로케일 상수만 씀.
impl std::error::Error for BindError {}

/// 바인딩 정책 실패를 리스너 실패로 옮김.
impl From<crate::server::auth::policy::BindPolicyError> for BindError {
    fn from(error: crate::server::auth::policy::BindPolicyError) -> Self {
        match error {
            crate::server::auth::policy::BindPolicyError::UnparsableAddress => Self::BadAddress,
            crate::server::auth::policy::BindPolicyError::ExternalNotAllowed => {
                Self::ExternalNotAllowed
            }
        }
    }
}

/// TLS 준비 실패를 리스너 실패로 옮김.
impl From<TlsError> for BindError {
    fn from(_error: TlsError) -> Self {
        Self::TlsFailed
    }
}

/// 점화 결과. 실행할 서비스와 실제 바인딩 주소, 전송 방식을 담음.
pub struct RunningServer {
    /// 실행할 서비스. 호출부 런타임이 구동함.
    pub service: ServerService,
    /// 실제로 연 수신 주소(포트 포함).
    pub local_addr: String,
    /// HTTPS로 떠 있는지(외부 바인딩+TLS).
    pub https: bool,
}

/// 점화 결과 표시. 서비스 내부는 숨기고 주소·방식만 밝힘(비밀 값 미포출).
impl std::fmt::Debug for RunningServer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "RunningServer({}, https={})",
            self.local_addr, self.https
        )
    }
}

/// 서버 서비스. 평문 HTTP 또는 TLS 서비스 둘 중 하나.
/// 종류에 닿지 않고 `IntoFuture`로 띄울 수 있게 감쌈(복제는 호출부가 맡음).
pub enum ServerService {
    /// 평문 HTTP 서비스.
    Http(PlainService),

    /// TLS 서비스.
    Https(HttpsService),
}

impl std::fmt::Debug for ServerService {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // 서비스 내부는 표시하지 않음. 종류만 밝힘.
        match self {
            Self::Http(_) => write!(f, "ServerService(Http)"),
            Self::Https(_) => write!(f, "ServerService(Https)"),
        }
    }
}

/// 서비스 종류에 닿지 않고 `IntoFuture`로 띄움. 진입 구동과 시험 재료 모두 이 감쌈을 씀.
impl std::future::IntoFuture for ServerService {
    type Output = ();
    type IntoFuture = std::pin::Pin<Box<dyn std::future::Future<Output = ()> + Send>>;

    fn into_future(self) -> Self::IntoFuture {
        match self {
            Self::Http(service) => Box::pin(async move {
                let _ = service.await;
            }),
            Self::Https(service) => Box::pin(async move {
                let _ = service.await;
            }),
        }
    }
}

/// 설정대로 리스너를 점화함. 정책 확인 실패는 소스를 열기 전에 거부.
/// 비동기: 소스를 호출부 런타임에서 열어 그 런타임이 서비스를 구동한다.
/// 다른 런타임으로 소스를 옮기면 수락이 멈추므로 런타임 안에서의 점화가 필수.
pub async fn start(settings: &BindSettings<'_>) -> Result<RunningServer, BindError> {
    let policy = bind_policy(
        &settings.settings.bind_address,
        settings.settings.allow_external,
    )?;
    require_token_for(policy, settings.token)?;
    // HTTPS인지 먼저 정한 뒤 소스를 연다. 소스는 한 곳만 소유함.
    if matches!(policy, BindPolicy::External) && settings.tls.is_some() {
        let service = https_service(settings).await?;
        let local_addr = service.local_addr().map_err(|_| BindError::ListenFailed)?;
        return Ok(RunningServer {
            service: ServerService::Https(service),
            local_addr: local_addr.to_string(),
            https: true,
        });
    }
    let address = format!(
        "{}:{}",
        settings.settings.bind_address, settings.settings.port
    );
    let listener = TcpListener::bind(&address)
        .await
        .map_err(|_| BindError::ListenFailed)?;
    let local_addr = listener.local_addr().map_err(|_| BindError::ListenFailed)?;
    Ok(RunningServer {
        service: ServerService::Http(axum::serve::serve(listener, stateful_router(settings))),
        local_addr: local_addr.to_string(),
        https: false,
    })
}

/// 외부 바인딩 정책이면 토큰을 강제함(결정 75).
fn require_token_for(policy: BindPolicy, token: &TokenPolicy) -> Result<(), BindError> {
    if requires_token(policy) && !token.has_token() {
        return Err(BindError::TokenMissing);
    }
    Ok(())
}

/// 외부 바인딩용 HTTPS 서비스를 만듦. 로컬 CA 재료를 읽고 소트를 연 뒤 수락기를 붙임.
async fn https_service(settings: &BindSettings<'_>) -> Result<HttpsService, BindError> {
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
        stateful_router(settings),
    ))
}

/// 요청 상태까지 찬 라우터를 만듦. 배선 정본은 `routes`가 맡음.
/// 토큰 정책은 점화 설정에서 그대로 넘겨야 요청 토큰과 비교가 맞음.
/// 승인 창구도 설정에서 받아야 등록한 승인이 라우트에서 보임.
fn stateful_router(settings: &BindSettings<'_>) -> FilledRouter {
    make_router().with_state(AppState {
        token: Arc::new(settings.token.clone()),
        board: Arc::clone(settings.board),
        project: settings.project.to_path_buf(),
    })
}
