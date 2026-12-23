//! 리스너 점화 왕복 시험. 루프백 평문 HTTP, 외부 바인딩 거부·토큰 강제,
//! 외부 바인딩+TLS 설정이면 HTTPS 점화까지 확인.

use snap_core::consts::server::TLS_CA_CERT_FILE;
use snap_core::consts::server::TLS_CA_KEY_FILE;
use snap_core::consts::server::TLS_SERVER_CERT_FILE;
use snap_core::consts::server::TLS_SERVER_KEY_FILE;
use std::sync::Arc;

use snap_core::server::approval::ApprovalBoard;
use snap_core::server::listener::BindError;
use snap_core::server::listener::BindSettings;
use snap_core::server::listener::TlsSettings;
use snap_core::server::listener::load_or_issue;
use snap_core::server::listener::start;

use crate::materials::EXTERNAL_BIND_ADDRESS;
use crate::materials::config_dir;
use crate::materials::empty_token;
use crate::materials::external_settings;
use crate::materials::fixed_token;
use crate::materials::free_port;
use crate::materials::ignite;
use crate::materials::loopback_settings;
use crate::materials::start_error;

/// 루프백 기본 점화: 평문 HTTP로 뜨고 HTTPS가 아님.
#[test]
fn loopback_ignites_plain_http() {
    let fixture = ignite(
        &loopback_settings(free_port()),
        &empty_token(),
        None,
        std::path::Path::new("."),
        &Arc::new(ApprovalBoard::new()),
    );

    assert!(!fixture.https);
}

/// 외부 바인딩인데 켜기 설정이 꺼짐: 소스를 열기 전에 거부.
#[test]
fn external_without_allow_flag_is_refused() {
    let settings = snap_core::config::ServerSettings {
        allow_external: false,
        ..external_settings(free_port(), EXTERNAL_BIND_ADDRESS)
    };

    let got = start_error(&settings, &fixed_token("tok"), None).expect_err("test expects refusal");

    assert_eq!(got, BindError::ExternalNotAllowed);
}

/// 외부 바인딩인데 토큰 없음: 시작 거부.
#[test]
fn external_without_token_is_refused() {
    let got = start_error(
        &external_settings(free_port(), EXTERNAL_BIND_ADDRESS),
        &empty_token(),
        None,
    )
    .expect_err("test expects refusal");

    assert_eq!(got, BindError::TokenMissing);
}

/// 외부 바인딩+토큰: 평문 HTTP로 뜸(프록시 뒤 평문 대기).
#[test]
fn external_with_token_ignites_plain_http() {
    let fixture = ignite(
        &external_settings(free_port(), EXTERNAL_BIND_ADDRESS),
        &fixed_token("tok"),
        None,
        std::path::Path::new("."),
        &Arc::new(ApprovalBoard::new()),
    );

    assert!(!fixture.https);
}

/// 외부 바인딩+TLS 설정: HTTPS로 뜨고 로컬 CA 재료가 캐시에 생김.
#[test]
fn external_with_tls_ignites_https() {
    let cache = config_dir();
    let tls = TlsSettings {
        dir: Some(cache.path().join("tls-cache")),
    };
    let settings = external_settings(free_port(), EXTERNAL_BIND_ADDRESS);
    // 점화만 확인하고 서비스는 구동하지 않음: 이 시험의 책임은 점화·캐시 확인.
    // 소스는 런타임 안에서 열어야 하므로 런타임에서 점화함.
    let runtime = tokio::runtime::Runtime::new().expect("test creates runtime");
    let board = Arc::new(ApprovalBoard::new());
    let live = Arc::new(snap_core::server::stream::LiveBoard::new());
    let interrupts = Arc::new(snap_core::server::session::InterruptBoard::new());
    let queues = Arc::new(snap_core::server::session::QueueBoard::new());
    let server = runtime
        .block_on(start(&BindSettings {
            settings: &settings,
            token: &fixed_token("tok"),
            tls: Some(&tls),
            project: std::path::Path::new("."),
            board: &board,
            config: &Arc::new(crate::materials::test_config()),
            config_dir: std::path::Path::new("."),
            live: &live,
            interrupts: &interrupts,
            queues: &queues,
        }))
        .expect("test ignites https listener");

    assert!(server.https);
    assert!(
        cache
            .path()
            .join("tls-cache")
            .join(TLS_CA_CERT_FILE)
            .exists()
    );
    assert!(
        cache
            .path()
            .join("tls-cache")
            .join(TLS_CA_KEY_FILE)
            .exists()
    );
    assert!(
        cache
            .path()
            .join("tls-cache")
            .join(TLS_SERVER_CERT_FILE)
            .exists()
    );
    assert!(
        cache
            .path()
            .join("tls-cache")
            .join(TLS_SERVER_KEY_FILE)
            .exists()
    );
}

/// 같은 캐시 폴더에 재점화: 파일이 있어 재발급하지 않고 그대로 읽음.
#[test]
fn tls_cache_is_reused_on_next_start() {
    let cache = config_dir();
    let dir = cache.path().join("tls-cache");
    let tls = TlsSettings {
        dir: Some(dir.clone()),
    };
    let settings = external_settings(free_port(), EXTERNAL_BIND_ADDRESS);
    ignite(
        &settings,
        &fixed_token("tok"),
        Some(&tls),
        std::path::Path::new("."),
        &Arc::new(ApprovalBoard::new()),
    );

    let first = load_or_issue(Some(&dir), &tls).expect("test reads cached material");
    let second = load_or_issue(Some(&dir), &tls).expect("test reads cached material");

    // 캐시된 재료를 그대로 읽으므로 CA 인증서가 같음.
    assert_eq!(first.ca_cert_pem, second.ca_cert_pem);
}
