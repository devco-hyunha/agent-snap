//! 점화 결과와 서버 서비스 종류. 실행할 서비스·실제 주소·전송 방식을 담음.

use tokio::net::TcpListener;
use tokio_util::sync::CancellationToken;

use crate::server::listener::tls::listener::TlsListener;

/// 라우터 서비스 타입. `serve`의 제조기 자리에 붙는 라우터(상태까지 찬 형태).
pub type FilledRouter = axum::Router<()>;

/// 평문 HTTP 서비스 타입. 리스너·제조기·서비스 종류를 한 곳에서만 표기.
/// 제조기는 라우터가 그대로 맡고, 연결 서비스는 라우터가 다시 받음.
pub type PlainService = axum::serve::Serve<TcpListener, axum::Router<()>, axum::Router<()>>;

/// TLS 서비스 타입. 리스너·제조기·서비스 종류를 한 곳에서만 표기.
pub type HttpsService = axum::serve::Serve<TlsListener, axum::Router<()>, axum::Router<()>>;

/// 점화 결과. 실행할 서비스와 실제 바인딩 주소, 전송 방식, 종료 토큰을 담음.
pub struct RunningServer {
    /// 실행할 서비스. 호출부 런타임이 구동함.
    pub service: ServerService,
    /// 실제로 연 수신 주소(포트 포함).
    pub local_addr: String,
    /// HTTPS로 떠 있는지(외부 바인딩+TLS).
    pub https: bool,
    /// 서버와 활성 PTY를 함께 정리할 종료 신호.
    pub shutdown: CancellationToken,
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

impl ServerService {
    /// 종료 신호가 취소될 때까지 서비스를 구동하고 정상 종료함.
    pub async fn serve_until_shutdown(self, shutdown: CancellationToken) {
        match self {
            Self::Http(service) => {
                let _ = service
                    .with_graceful_shutdown(shutdown.cancelled_owned())
                    .await;
            }
            Self::Https(service) => {
                let _ = service
                    .with_graceful_shutdown(shutdown.cancelled_owned())
                    .await;
            }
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
