//! 런타임 다국어 전환·슬립 방지 옵트인·`sleep_prevent_supported` 응답 통합 시험.

use std::sync::Arc;

use snap_core::locale::Language;
use snap_core::locale::current_language;
use snap_core::locale::run::RUN_USAGE;
use snap_core::locale::set_language;
use snap_core::locale::set_language_code;
use snap_core::server::approval::ApprovalBoard;
use snap_core::server::sleep::SleepGuard;
use snap_core::server::sleep::is_sleep_prevent_supported;
use tempfile::TempDir;

use crate::materials::fixed_token;
use crate::materials::free_port;
use crate::materials::ignite_with_config_dir;
use crate::materials::loopback_settings;

#[test]
fn runtime_locale_switches_between_ko_and_en() {
    set_language(Language::Ko);
    assert_eq!(current_language(), Language::Ko);
    assert!(RUN_USAGE.as_str().contains("사용법"));

    set_language_code("en");
    assert_eq!(current_language(), Language::En);
    assert!(RUN_USAGE.as_str().contains("Usage:"));

    // 다른 시험 영향 방지를 위해 기본 한국어로 복원.
    set_language(Language::Ko);
}

#[test]
fn sleep_guard_acquire_and_drop_is_safe() {
    let _off = SleepGuard::acquire(false);
    let _on = SleepGuard::acquire(true);
    let _nested = SleepGuard::acquire(true);
    let supported = is_sleep_prevent_supported();
    if cfg!(windows) {
        assert!(supported);
    }
}

#[test]
fn settings_route_persists_prevent_sleep_and_exposes_support_flag() {
    let project = TempDir::new().expect("project");
    let config_dir = TempDir::new().expect("config_dir");
    let settings = loopback_settings(free_port());
    let token = fixed_token("t4-tok");
    let board = Arc::new(ApprovalBoard::new());
    let fixture = ignite_with_config_dir(
        &settings,
        &token,
        None,
        project.path(),
        config_dir.path(),
        &board,
    );
    let client = reqwest::blocking::Client::new();
    let base = format!("http://{}", fixture.addr);

    // 초기 조회에 sleep_prevent_supported 불리언이 포함되는지 확인.
    let res = client
        .get(format!("{base}/settings"))
        .header("Authorization", "Bearer t4-tok")
        .send()
        .expect("get settings");
    assert_eq!(res.status().as_u16(), 200);
    let body: serde_json::Value = res.json().expect("json");
    assert!(body["sleep_prevent_supported"].is_boolean());

    // prevent_sleep=true 저장 후 재조회에서 유지되는지 확인.
    let res = client
        .post(format!("{base}/settings"))
        .header("Authorization", "Bearer t4-tok")
        .body(serde_json::json!({ "queue_depth": 5, "prevent_sleep": true }).to_string())
        .send()
        .expect("post settings");
    assert_eq!(res.status().as_u16(), 200);

    let res = client
        .get(format!("{base}/settings"))
        .header("Authorization", "Bearer t4-tok")
        .send()
        .expect("re-get settings");
    let body: serde_json::Value = res.json().expect("json");
    assert_eq!(body["prevent_sleep"].as_bool(), Some(true));
}
