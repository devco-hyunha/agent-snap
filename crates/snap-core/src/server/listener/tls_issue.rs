//! 로컬 CA·서버 인증서 발급(결정 76). mkcert식 자체 서명 발급 규칙만 맡음.
//! 캐시 읽기·쓰기는 `tls_cache`, 서버 설정 조립은 `tls_config`가 맡음.

use std::path::Path;

use rcgen::CertificateParams;
use rcgen::DnType;
use rcgen::Issuer;
use rcgen::KeyPair;

use crate::consts::server::TLS_CA_CERT_FILE;
use crate::consts::server::TLS_CA_DAYS_VALID;
use crate::consts::server::TLS_CA_KEY_FILE;
use crate::consts::server::TLS_CA_ORG;
use crate::consts::server::TLS_SERVER_CERT_FILE;
use crate::consts::server::TLS_SERVER_CN;
use crate::consts::server::TLS_SERVER_DAYS_VALID;
use crate::consts::server::TLS_SERVER_KEY_FILE;
use crate::server::listener::TlsError;
use crate::server::listener::tls_cache::PemPair;
use crate::server::listener::tls_cache::write_pair;

/// 로컬 접속 호스트 이름 목록. 인증서 SAN 관례 상수(하드코딩 주소 금지의 예).
const LOOPBACK_HOST_NAMES: [&str; 2] = ["localhost", "127.0.0.1"];

/// 로컬 접속 와일드카드 호스트 이름 목록.
const WILDCARD_HOST_NAMES: [&str; 2] = ["*.local", "*.127.0.0.1"];

/// 로컬 CA를 새로 만들어 캐시에 씀.
pub fn issue_ca(dir: &Path) -> Result<PemPair, TlsError> {
    let mut params =
        CertificateParams::new(Vec::<String>::new()).map_err(|_| TlsError::IssueFailed)?;
    params.is_ca = rcgen::IsCa::Ca(rcgen::BasicConstraints::Unconstrained);
    params
        .distinguished_name
        .push(DnType::OrganizationName, TLS_CA_ORG);
    params
        .key_usages
        .push(rcgen::KeyUsagePurpose::DigitalSignature);
    params.key_usages.push(rcgen::KeyUsagePurpose::KeyCertSign);
    params.key_usages.push(rcgen::KeyUsagePurpose::CrlSign);
    set_validity(&mut params, TLS_CA_DAYS_VALID)?;
    let key = KeyPair::generate().map_err(|_| TlsError::IssueFailed)?;
    let cert = params
        .self_signed(&key)
        .map_err(|_| TlsError::IssueFailed)?;
    let pair = PemPair {
        key_pem: key.serialize_pem(),
        cert_pem: cert.pem(),
    };
    write_pair(dir, TLS_CA_KEY_FILE, TLS_CA_CERT_FILE, &pair)?;
    Ok(pair)
}

/// 서버 인증서를 로컬 CA로 서명해 캐시에 씀. 호스트 이름 목록은 SAN에 담음.
pub fn issue_server(dir: &Path, ca: &PemPair) -> Result<PemPair, TlsError> {
    let mut params = CertificateParams::new(host_names()).map_err(|_| TlsError::IssueFailed)?;
    params
        .distinguished_name
        .push(DnType::CommonName, TLS_SERVER_CN);
    params
        .key_usages
        .push(rcgen::KeyUsagePurpose::DigitalSignature);
    params
        .extended_key_usages
        .push(rcgen::ExtendedKeyUsagePurpose::ServerAuth);
    params.use_authority_key_identifier_extension = true;
    set_validity(&mut params, TLS_SERVER_DAYS_VALID)?;
    let ca_key = KeyPair::from_pem(&ca.key_pem).map_err(|_| TlsError::CacheUnreadable)?;
    let issuer =
        Issuer::from_ca_cert_pem(&ca.cert_pem, ca_key).map_err(|_| TlsError::CacheUnreadable)?;
    let key = KeyPair::generate().map_err(|_| TlsError::IssueFailed)?;
    let cert = params
        .signed_by(&key, &issuer)
        .map_err(|_| TlsError::IssueFailed)?;
    let pair = PemPair {
        key_pem: key.serialize_pem(),
        cert_pem: cert.pem(),
    };
    write_pair(dir, TLS_SERVER_KEY_FILE, TLS_SERVER_CERT_FILE, &pair)?;
    Ok(pair)
}

/// 인증서에 담을 호스트 이름 목록. 로컬 접속 별칭과 와일드카드를 함께 넣음.
fn host_names() -> Vec<String> {
    LOOPBACK_HOST_NAMES
        .iter()
        .map(|name| (*name).to_owned())
        .chain(WILDCARD_HOST_NAMES.iter().map(|name| (*name).to_owned()))
        .collect()
}

/// 유효 기간을 오늘부터 지정한 일수 뒤까지로 정함.
fn set_validity(params: &mut CertificateParams, days: i64) -> Result<(), TlsError> {
    let now = time::OffsetDateTime::now_utc();
    let span = time::Duration::days(days);
    params.not_before = now;
    params.not_after = now.checked_add(span).ok_or(TlsError::IssueFailed)?;
    Ok(())
}
