//! 토큰 수명 정책 시험. 고정 토큰 읽기, 시작마다 재발급, 전 세션 무효화 판정.

use snap_core::consts::auth::AUTH_TOKEN_KEY;
use snap_core::server::auth::policy::BindPolicy;
use snap_core::server::listener::TokenPolicy;

use crate::materials::config_dir;

/// 고정 모드: 자격 파일에서 읽어온 그대로 씀.
#[test]
fn fixed_mode_reads_token_from_credentials() {
    let dir = config_dir();
    dir.write_credentials(&format!(r#"{{ "{AUTH_TOKEN_KEY}" : "tok-1" }}"#));

    let policy =
        TokenPolicy::new(BindPolicy::Loopback, false, dir.path()).expect("test reads fixed token");

    assert!(policy.has_token());
}

/// 루프백 정책: 토큰이 없으면 정책 확인에서 거부.
/// 부모 프로세스의 환경 변수 잔여가 시험을 오염시키지 않게 자식 프로세스로 돌린다
/// (자식 실행 파일 찾는 방식은 credential 시험과 같음).
#[test]
fn missing_token_is_refused_by_checked() {
    let dir = tempfile::tempdir().expect("test creates temp dir");

    let got = run_child_without_env(dir.path());

    assert_eq!(got.trim(), "missing");
}

/// 자식 프로세스로 토큰 읽기를 돌림. 부모 환경 변수 잔여가 시험을 오염시키지 않게
/// 변수를 지운 환경으로 실행(자식 실행 파일 찾는 방식은 credential 시험과 같음).
#[allow(clippy::expect_used)] // 시험 재료 준비. 실패하면 그 자체가 결함이다.
fn run_child_without_env(dir: &std::path::Path) -> String {
    let mut command = std::process::Command::new(child_binary());
    command
        .arg(dir)
        .env_remove(snap_core::consts::auth::AUTH_TOKEN_ENV_KEY);
    let output = command.output().expect("test runs child process");
    String::from_utf8_lossy(&output.stdout).to_string()
}

/// 자식 프로세스 실행 파일(`auth_child` 시험 타깃) 경로. 실행 파일만 고름.
#[allow(clippy::expect_used)] // 시험 재료 준비. 실패하면 그 자체가 결함이다.
fn child_binary() -> std::path::PathBuf {
    let current = std::env::current_exe().expect("test finds its own binary");
    let parent = current.parent().expect("test binary lives in a folder");
    let found = std::fs::read_dir(parent)
        .expect("test reads its binary folder")
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.path())
        .find(|path| is_auth_child_exe(path));
    found.expect("auth_child binary must exist next to this test")
}

/// `auth_child` 타깃 실행 파일인지. 해시가 붙은 이름(`auth_child-<해시>`)만 맞음.
fn is_auth_child_exe(path: &std::path::Path) -> bool {
    let ext = path
        .extension()
        .map(|ext| ext.to_string_lossy().to_string());
    let is_executable = match ext.as_deref() {
        Some("exe") => cfg!(windows),
        None => cfg!(not(windows)),
        _ => false,
    };
    let stem = path
        .file_stem()
        .map(|stem| stem.to_string_lossy().to_string())
        .unwrap_or_default();
    is_executable && stem.starts_with("auth_child")
}

/// 재발급 모드: 자격 파일 없이도 시작마다 새 난수 토큰.
#[test]
fn rotate_mode_ignores_credentials() {
    let dir = config_dir();

    let policy =
        TokenPolicy::new(BindPolicy::Loopback, true, dir.path()).expect("test rotates token");

    assert!(policy.has_token());
    assert_eq!(
        policy.token().expose().len(),
        snap_core::server::listener::token::TOKEN_HEX_BYTES * 2
    );
}

/// 시작마다 토큰이 다름: 재발급 모드 두 번 점화는 서로 다른 토큰.
#[test]
fn rotate_mode_makes_different_tokens_each_start() {
    let first = TokenPolicy::new(BindPolicy::Loopback, true, config_dir().path())
        .expect("test rotates token");
    let second = TokenPolicy::new(BindPolicy::Loopback, true, config_dir().path())
        .expect("test rotates token");

    assert_ne!(first.token(), second.token(), "each start gets a new token");
}

/// 토큰을 바꾸면 전 세션 무효화: 예전 토큰은 새 정책에서 거부됨.
#[test]
fn changing_token_invalidates_old_sessions() {
    let new = TokenPolicy::with_token(snap_core::config::SecretString::new("new".to_owned()));

    // 새 토큰으로 판정하면 예전 토큰 값은 거부다.
    let old_refused = snap_core::server::auth::check::token_decision("old", new.token().expose());

    assert_eq!(
        old_refused,
        snap_core::server::auth::check::TokenDecision::Reject
    );
}

/// 외부 바인딩+재발급 모드: 토큰이 항상 있어 시작 거부되지 않음.
#[test]
fn external_with_rotate_mode_starts() {
    let policy = TokenPolicy::new(BindPolicy::External, true, config_dir().path())
        .expect("test rotates token for external bind");

    assert!(policy.has_token());
}
