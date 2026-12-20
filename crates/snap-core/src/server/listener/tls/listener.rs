//! TLS 수신 리스너. 평문 TCP 수락을 TLS 핸드셰이크로 감쌈.
//! 수락 실패는 소리를 버리고 다음 수락으로 넘어감.

use std::sync::Arc;

use axum::serve::Listener;
use tokio::net::TcpListener;
use tokio::net::TcpStream;
use tokio_rustls::TlsAcceptor;

/// TLS 수락 끝난 스트림 별칭.
pub type TlsStream = tokio_rustls::server::TlsStream<TcpStream>;

/// TLS 수신 리스너. 평문 TCP 수락을 TLS 핸드셰이크로 감쌈.
pub struct TlsListener {
    /// 평문 수신 소스.
    tcp: TcpListener,

    /// TLS 수락기. 공유 잠금이라 복제가 됨.
    acceptor: Arc<TlsAcceptor>,
}

impl std::fmt::Debug for TlsListener {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "TlsListener")
    }
}

impl TlsListener {
    /// 평문 소스와 수락기로 TLS 리스너를 만듦.
    #[must_use]
    pub const fn new(tcp: TcpListener, acceptor: Arc<TlsAcceptor>) -> Self {
        Self { tcp, acceptor }
    }
}

/// TLS 리스너 배선. 평문 TCP를 받아 TLS 스트림으로 감싼 뒤 주소와 함께 돌려줌.
impl Listener for TlsListener {
    type Io = TlsStream;
    type Addr = std::net::SocketAddr;

    async fn accept(&mut self) -> (Self::Io, Self::Addr) {
        // 핸드셰이크 실패는 소리를 버리고 다음 수락으로 넘어감.
        loop {
            let accepted = self.tcp.accept().await;
            let Ok((stream, addr)) = accepted else {
                continue;
            };
            match self.acceptor.accept(stream).await {
                Ok(tls) => return (tls, addr),
                Err(_) => continue,
            }
        }
    }

    fn local_addr(&self) -> std::io::Result<Self::Addr> {
        self.tcp.local_addr()
    }
}
