//! 웹 읽기 도구 모의 서버 조립.
//!
//! 웹 도구는 동기 실행이라 도구를 부르는 쪽은 별도 런타임이 없다. 모의 서버는
//! 다른 스레드 런타임에서 띄워야 도구가 자기 런타임으로 다시 부를 수 있다.
//!
//! 모의 서버 기본 스크립트는 콘텐츠 타입을 정하지 않으면 `text/event-stream`을 붙이므로,
//! 웹 시험은 콘텐츠 타입을 항상 명시한다. 없는 경우를 의도할 때는 빈 값을 넘긴다(헤더 미전송).

use crate::server::MockServer;

/// 모의 서버를 띄우고 스크립트를 하나 추가함.
///
/// `content_type`이 `None`이면 빈 값을 실어 콘텐츠 타입 헤더 없이 나간다.
#[allow(clippy::expect_used)]
async fn server_with(body: &[u8], content_type: Option<&str>) -> MockServer {
    let server = MockServer::start().await.expect("test starts mock server");
    let script = crate::script::MockScript::ok()
        .with_body(vec![crate::script::StreamStep::chunk(body.to_vec())])
        .with_header("content-type", content_type.unwrap_or_default());
    server.enqueue(script);
    server
}

/// 웹 도구 실행용 모의 서버를 별도 스레드 런타임에서 띄움.
///
/// 도구가 동기 실행이라 도구를 부르는 쪽 런타임과 모의 서버 런타임은 따로여야 한다.
/// 모의 서버는 스레드가 끝나도 살아 있어야 하므로 런타임도 함께 들고 있음.
#[allow(clippy::expect_used)]
pub fn server_with_sync(body: Vec<u8>, content_type: Option<String>) -> MockHandle {
    let handle = std::thread::spawn(move || {
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .expect("test builds runtime");
        let server = runtime.block_on(server_with(&body, content_type.as_deref()));
        let base_url = server.base_url();
        (server, runtime, base_url)
    });
    let (server, runtime, base_url) = handle.join().expect("test joins server thread");
    MockHandle {
        server,
        runtime: Some(runtime),
        base_url,
    }
}

/// 모의 서버와 런타임을 함께 들고 있는 묶음.
pub struct MockHandle {
    /// 모의 서버.
    pub server: MockServer,
    /// 서버를 띄운 런타임. 비동기 시험에서 드롭하면 안 되므로 `Option`으로 감쌈.
    runtime: Option<tokio::runtime::Runtime>,
    /// 서버가 붙은 기본 주소. 스레드가 끝나도 유지됨.
    pub(crate) base_url: String,
}

impl MockHandle {
    /// 서버가 붙은 기본 주소.
    pub fn base_url(&self) -> String {
        self.base_url.clone()
    }

    /// 모의 서버를 끝냄.
    pub fn stop(&self) {
        self.server.stop();
    }
}

/// 비동기 컨텍스트에서는 런타임을 그대로 드롭할 수 없다.
/// 그래서 드롭 대신 런타임을 버리는 전용 끝내기를 쓴다(스레드는 스스로 마감).
impl Drop for MockHandle {
    fn drop(&mut self) {
        let _ = self.runtime.take().map(|runtime| {
            std::thread::Builder::new()
                .spawn(move || drop(runtime))
                .map(|_| ())
        });
    }
}
