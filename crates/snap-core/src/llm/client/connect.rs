//! reqwest 연결 오류를 헤더 전 연결 오류 여섯 종류로 나눔.
//! 오류 사슬 원문은 넣지 않고 종류만 가림.

use std::error::Error;
use std::io::ErrorKind;

use crate::llm::PreHeaderConnectKind;
use crate::llm::client::error::TransportError;

use reqwest::Error as ReqwestError;

/// reqwest가 문구로만 밝히는 연결 단계 표시.
const TLS_MARKS: [&str; 3] = ["tls", "certificate", "handshake"];
const PROXY_MARKS: [&str; 2] = ["proxy", "tunnel"];
const RESET_MARKS: [&str; 5] = [
    "connection closed",
    "connection reset",
    "broken pipe",
    "forcibly closed",
    "aborted",
];

/// reqwest 연결 오류를 헤더 전 연결 오류로 옮김.
/// 주소 문자열은 넣지 않고 종류와 설정 초만.
pub(super) fn connect_error(error: &ReqwestError, connect_seconds: f64) -> TransportError {
    TransportError::connect(classify(error), connect_seconds)
}

/// 공개 판정·표준 입출력·사슬 문구 순으로 연결 종류를 가림.
/// TLS·프록시는 문구로만. 마지막 미상은 프록시 계통.
fn classify(error: &ReqwestError) -> PreHeaderConnectKind {
    if error.is_timeout() {
        return PreHeaderConnectKind::ConnectTimeout;
    }
    if error.is_dns() {
        return PreHeaderConnectKind::Dns;
    }
    let marks = source_marks(error);
    if has_mark(&marks, &TLS_MARKS) {
        return PreHeaderConnectKind::Tls;
    }
    if has_mark(&marks, &PROXY_MARKS) {
        return PreHeaderConnectKind::Proxy;
    }
    if has_mark(&marks, &RESET_MARKS) {
        return PreHeaderConnectKind::Reset;
    }
    if let Some(kind) = io_kind(error) {
        return kind;
    }
    PreHeaderConnectKind::Proxy
}

/// 오류 사슬의 표준 입출력 종류를 헤더 전 연결 종류로 옮김.
/// 거부·재설정·파이프 절림·시간 초과만 알고 나머지는 무시.
fn io_kind(error: &ReqwestError) -> Option<PreHeaderConnectKind> {
    let mut source = Some(error as &dyn Error);
    while let Some(current) = source {
        if let Some(io) = current.downcast_ref::<std::io::Error>() {
            let kind = match io.kind() {
                ErrorKind::ConnectionRefused => PreHeaderConnectKind::Refused,
                ErrorKind::ConnectionReset
                | ErrorKind::ConnectionAborted
                | ErrorKind::BrokenPipe => PreHeaderConnectKind::Reset,
                ErrorKind::TimedOut => PreHeaderConnectKind::ConnectTimeout,
                _ => return None,
            };
            return Some(kind);
        }
        source = current.source();
    }
    None
}

/// 오류 사슬 각 단계의 표시 문구를 소문자로 모음.
fn source_marks(error: &ReqwestError) -> Vec<String> {
    let mut marks = Vec::new();
    let mut source = Some(error as &dyn Error);
    while let Some(current) = source {
        marks.push(current.to_string().to_ascii_lowercase());
        source = current.source();
    }
    marks
}

/// 모은 문구 중 하나가 표시를 포함했는지.
fn has_mark(marks: &[String], needles: &[&str]) -> bool {
    marks
        .iter()
        .any(|mark| needles.iter().any(|needle| mark.contains(needle)))
}
