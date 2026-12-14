//! 로컬 CA·서버 인증서 관리(결정 76). 외부 바인딩일 때만 씀.
//! 여기서는 재료 준비 흐름만 조립하고, 세부 책임은 옆 파일이 맡음:
//! 종류·실패 이유는 `tls_types`, 캐시 파일 입출력은 `tls_cache`,
//! 발급 규칙은 `tls_issue`, 서버 설정 조립은 `tls_config`.
//! 근거: `.local/research/2026-12-14-04-leak-research.md` 질문 B.
//! 외부 도메인 접속은 리버스 프록시가 담당하고 snap은 프록시 뒤 평문으로 대기(프록시 분리).

use std::path::Path;
use std::path::PathBuf;

use crate::server::listener::TlsError;
use crate::server::listener::TlsMaterial;
use crate::server::listener::TlsSettings;
use crate::server::listener::tls_cache::read_ca;
use crate::server::listener::tls_cache::read_server;
use crate::server::listener::tls_config::server_config_of;
use crate::server::listener::tls_issue::issue_ca;
use crate::server::listener::tls_issue::issue_server;

/// 캐시된 재료를 읽거나, 없으면 로컬 CA를 만들어 발급·캐시함.
pub fn load_or_issue(dir: Option<&Path>, settings: &TlsSettings) -> Result<TlsMaterial, TlsError> {
    let dir = resolve_dir(dir, settings);
    let ca = match read_ca(&dir)? {
        Some(cached) => cached,
        None => issue_ca(&dir)?,
    };
    let server = match read_server(&dir)? {
        Some(cached) => cached,
        None => issue_server(&dir, &ca)?,
    };
    let server_config = server_config_of(&server.key_pem, &server.cert_pem)?;
    Ok(TlsMaterial {
        server_config,
        ca_cert_pem: ca.cert_pem,
    })
}

/// 캐시 폴더 경로를 정함. 설정 경로를 우선하고, 없으면 설정 폴더 아래 `tls/`.
fn resolve_dir(explicit: Option<&Path>, settings: &TlsSettings) -> PathBuf {
    explicit
        .map(PathBuf::from)
        .or_else(|| settings.dir.clone())
        .unwrap_or_else(default_tls_dir)
}

/// 기본 캐시 폴더. 설정 폴더 아래 `tls/`(결정 2의 설정 폴더 관례).
fn default_tls_dir() -> PathBuf {
    crate::config::config_dir().join(TLS_DIR_NAME)
}

/// 기본 캐시 폴더 이름. 설정 폴더 아래 `tls/`.
const TLS_DIR_NAME: &str = "tls";
