//! 서버용 rustls 설정 조립. 개인키·인증서 PEM 한 쌍으로 접속용 설정을 만듦.
//! 캐시 읽기·쓰기는 `tls_cache`, 발급 규칙은 `tls_issue`가 맡음.

use std::sync::Arc;

use rcgen::KeyPair;
use rustls::ServerConfig;

use crate::server::listener::TlsError;

/// 개인키·인증서 PEM 한 쌍으로 서버용 rustls 설정을 만듦.
pub fn server_config_of(key_pem: &str, cert_pem: &str) -> Result<ServerConfig, TlsError> {
    let key = KeyPair::from_pem(key_pem).map_err(|_| TlsError::CacheUnreadable)?;
    let key_der = rustls::pki_types::PrivateKeyDer::Pkcs8(
        rustls::pki_types::PrivatePkcs8KeyDer::from(key.serialize_der()),
    );
    let cert_der = cert_chain_of(cert_pem)?;
    let provider = rustls::crypto::ring::default_provider();
    let config = ServerConfig::builder_with_provider(Arc::new(provider))
        .with_safe_default_protocol_versions()
        .map_err(|_| TlsError::IssueFailed)?
        .with_no_client_auth()
        .with_single_cert(cert_der, key_der)
        .map_err(|_| TlsError::IssueFailed)?;
    Ok(config)
}

/// 인증서 PEM 한 부를 체인 목록으로 바꿈. 형식이 맞지 않으면 실패.
fn cert_chain_of(
    cert_pem: &str,
) -> Result<Vec<rustls::pki_types::CertificateDer<'static>>, TlsError> {
    let block = pem::parse(cert_pem).map_err(|_| TlsError::CacheUnreadable)?;
    Ok(vec![rustls::pki_types::CertificateDer::from(
        block.contents().to_vec(),
    )])
}
