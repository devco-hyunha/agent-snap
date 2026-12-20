//! TLS 재료 종류와 준비 실패 이유만 정의함. 문구는 로케일 상수만 씀.

/// TLS 설정. 인증서 캐시 폴더 경로를 담음.
#[derive(Clone)]
pub struct TlsSettings {
    /// 인증서·CA를 둘 폴더 경로. 없으면 설정 폴더 아래 `tls/`를 씀.
    pub dir: Option<std::path::PathBuf>,
}

/// 발급·읽은 TLS 재료. 서버 설정과 접속 기기 설치 안내에 씀.
pub struct TlsMaterial {
    /// 서버용 rustls 설정(인증서+개인키).
    pub server_config: rustls::ServerConfig,

    /// 로컬 CA 인증서 PEM(접속 기기에서 한 번 설치함).
    pub ca_cert_pem: String,
}

/// TLS 재료 준비 실패 이유. 키 값은 밝히지 않음.
#[derive(Debug, PartialEq, Eq)]
pub enum TlsError {
    /// 캐시 폴더를 만들지 못함.
    FolderFailed,

    /// 캐시 파일을 읽지 못했거나 해석하지 못함.
    CacheUnreadable,

    /// 개인키·인증서를 쓰지 못함.
    CacheWriteFailed,

    /// 새 인증서를 발급하지 못함.
    IssueFailed,
}

impl std::fmt::Display for TlsError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::FolderFailed => write!(f, "{}", crate::locale::server::TLS_FOLDER_FAILED),
            Self::CacheUnreadable => write!(f, "{}", crate::locale::server::TLS_CACHE_UNREADABLE),
            Self::CacheWriteFailed => {
                write!(f, "{}", crate::locale::server::TLS_CACHE_WRITE_FAILED)
            }
            Self::IssueFailed => write!(f, "{}", crate::locale::server::TLS_ISSUE_FAILED),
        }
    }
}

/// 표준 오류 구현. 문구는 로케일 상수만 씀.
impl std::error::Error for TlsError {}
