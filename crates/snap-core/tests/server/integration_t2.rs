//! 루프백 포트 충돌 동적 폴백과 graceful shutdown 정상 종료 통합 시험.

use std::net::TcpListener as StdTcpListener;
use std::sync::Arc;
use std::time::Duration;

use snap_core::config::Config;
use snap_core::server::approval::ApprovalBoard;
use snap_core::server::listener::BindSettings;
use snap_core::server::listener::start;
use snap_core::server::session::InterruptBoard;
use snap_core::server::session::QueueBoard;
use snap_core::server::stream::LiveBoard;
use tempfile::TempDir;

use crate::materials::fixed_token;
use crate::materials::loopback_settings;

#[test]
fn loopback_port_conflict_falls_back_and_graceful_shutdown_stops_cleanly() {
    let occupied = StdTcpListener::bind("127.0.0.1:0").expect("occupy port");
    let busy_port = occupied.local_addr().expect("addr").port();

    let project = TempDir::new().expect("project");
    let config_dir = TempDir::new().expect("config dir");
    let settings = loopback_settings(busy_port);
    let token = fixed_token("t2-tok");
    let board = Arc::new(ApprovalBoard::new());
    let config = Arc::new(
        serde_json::from_str::<Config>(r#"{"endpoints":[],"models":[]}"#).expect("empty config"),
    );
    let live = Arc::new(LiveBoard::new());
    let interrupts = Arc::new(InterruptBoard::new());
    let queues = Arc::new(QueueBoard::new());

    let rt = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("runtime");

    rt.block_on(async move {
        let running = start(&BindSettings {
            settings: &settings,
            token: &token,
            tls: None,
            project: project.path(),
            board: &board,
            config: &config,
            config_dir: config_dir.path(),
            live: &live,
            interrupts: &interrupts,
            queues: &queues,
        })
        .await
        .expect("fallback bind succeeds");

        // 점유된 포트가 아닌 동적 포트로 바인딩되었는지 확인.
        let bound_port: u16 = running
            .local_addr
            .rsplit(':')
            .next()
            .expect("port")
            .parse()
            .expect("u16");
        assert_ne!(bound_port, busy_port);

        let shutdown = running.shutdown.clone();
        let handle = tokio::spawn(running.service.serve_until_shutdown(running.shutdown));
        shutdown.cancel();

        tokio::time::timeout(Duration::from_secs(3), handle)
            .await
            .expect("graceful shutdown completes within 3s")
            .expect("task join ok");
    });

    drop(occupied);
}
