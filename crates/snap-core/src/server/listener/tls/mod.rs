//! TLS 재료 묶음. 캐시 읽기·쓰기 `cache`, 발급 규칙 `issue`, 서버 설정 조립 `config`,
//! 재료 종류 `types`, TLS 수신 리스너 `listener`가 맡고, 준비 흐름 `mod.rs`만 조립함.

pub mod cache;
pub mod config;
pub mod issue;
pub mod listener;
pub mod types;

pub use cache::PemPair;
pub use types::TlsError;
pub use types::TlsMaterial;
pub use types::TlsSettings;

use std::path::Path;
use std::path::PathBuf;

use cache::read_ca;
use cache::read_server;
use config::server_config_of;
use issue::issue_ca;
use issue::issue_server;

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

/// 기본 캐시 폴더. 설정 폴더 아래 `tls/`.
fn default_tls_dir() -> PathBuf {
    crate::config::config_dir().join(TLS_DIR_NAME)
}

/// 기본 캐시 폴더 이름. 설정 폴더 아래 `tls/`.
const TLS_DIR_NAME: &str = "tls";
