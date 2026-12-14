//! 로컬 CA·서버 인증서 캐시 저장소(결정 76). PEM 파일 읽기·쓰기만 맡음.
//! 발급 규칙은 `tls_issue`, 서버 설정 조립은 `tls_config`가 맡음.

use std::path::Path;

use crate::consts::server::TLS_CA_CERT_FILE;
use crate::consts::server::TLS_CA_KEY_FILE;
use crate::consts::server::TLS_SERVER_CERT_FILE;
use crate::consts::server::TLS_SERVER_KEY_FILE;

/// 개인키·인증서 PEM 한 쌍. 파일 하나 책임과 같은 조림 단위.
pub struct PemPair {
    /// 개인키 PEM. 로그에 남기지 않음.
    pub key_pem: String,

    /// 인증서 PEM.
    pub cert_pem: String,
}

/// 캐시에서 로컬 CA를 읽음. 파일이 하나라도 없으면 없음(재발급 신호).
pub fn read_ca(dir: &Path) -> Result<Option<PemPair>, super::TlsError> {
    read_pair(dir, TLS_CA_KEY_FILE, TLS_CA_CERT_FILE)
}

/// 캐시에서 서버 인증서 한 쌍을 읽음. 파일이 하나라도 없으면 없음(재발급 신호).
pub fn read_server(dir: &Path) -> Result<Option<PemPair>, super::TlsError> {
    read_pair(dir, TLS_SERVER_KEY_FILE, TLS_SERVER_CERT_FILE)
}

/// 두 PEM 파일을 읽어 한 쌍으로 만듦. 둘 다 있어야 성공.
fn read_pair(
    dir: &Path,
    key_name: &str,
    cert_name: &str,
) -> Result<Option<PemPair>, super::TlsError> {
    let Ok(key_pem) = std::fs::read_to_string(dir.join(key_name)) else {
        return Ok(None);
    };
    let Ok(cert_pem) = std::fs::read_to_string(dir.join(cert_name)) else {
        return Ok(None);
    };
    Ok(Some(PemPair { key_pem, cert_pem }))
}

/// 캐시 폴더를 만들고 키·인증서를 씀.
pub fn write_pair(
    dir: &Path,
    key_name: &str,
    cert_name: &str,
    pair: &PemPair,
) -> Result<(), super::TlsError> {
    std::fs::create_dir_all(dir).map_err(|_| super::TlsError::FolderFailed)?;
    std::fs::write(dir.join(key_name), pair.key_pem.as_bytes())
        .map_err(|_| super::TlsError::CacheWriteFailed)?;
    std::fs::write(dir.join(cert_name), pair.cert_pem.as_bytes())
        .map_err(|_| super::TlsError::CacheWriteFailed)?;
    Ok(())
}
