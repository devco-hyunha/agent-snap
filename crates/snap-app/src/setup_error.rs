//! Tauri setup 단계 실패 이유. 설정 읽기 실패와 서버 점화 실패를 나눠 담음.

use std::error::Error;
use std::fmt;

/// setup 단계 실패 이유. 단계 이름만 밝히고 내부 값은 숨김.
#[derive(Debug)]
pub enum SetupError {
    /// 설정 읽기 실패.
    Config(String),
    /// 서버 점화 실패.
    Ignite(String),
}

impl fmt::Display for SetupError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Config(reason) => write!(f, "설정 읽기 실패: {reason}"),
            Self::Ignite(reason) => write!(f, "서버 점화 실패: {reason}"),
        }
    }
}

impl Error for SetupError {}
