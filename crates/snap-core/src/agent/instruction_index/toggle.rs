//! 2층 토글. 파일(설정) 층이 기본값이고 세션 층이 강제한다.
//! 토글 결과에 출처(어느 층에서 왔는지)를 함께 남긴다(리서치 04-2 질문 4, tars 관행).

use crate::consts::instruction_index::toggle::TOGGLE_FILE_DEFAULT;
use crate::consts::instruction_index::toggle::TOGGLE_SOURCE_FILE;
use crate::consts::instruction_index::toggle::TOGGLE_SOURCE_SESSION;

/// 토글 판정 결과. 켜짐 여부와 출처 층을 함께 담음.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToggleVerdict {
    /// 색인이 켜져 있는지.
    pub enabled: bool,

    /// 출처 층. `"file"`(파일 기본값) 또는 `"session"`(세션 강제).
    pub source: &'static str,
}

/// 세션 강세 값. `None`이면 세션이 개입하지 않고 파일 기본값을 씀.
pub type SessionOverride = Option<bool>;

/// 2층 토글을 판정함. 세션 강세가 있으면 그것을, 없으면 파일 기본값을 쓰고
/// 어느 층에서 왔는지를 출처로 남김.
#[must_use]
pub const fn resolve_toggle(session_override: SessionOverride) -> ToggleVerdict {
    match session_override {
        Some(enabled) => ToggleVerdict {
            enabled,
            source: TOGGLE_SOURCE_SESSION,
        },
        None => ToggleVerdict {
            enabled: TOGGLE_FILE_DEFAULT,
            source: TOGGLE_SOURCE_FILE,
        },
    }
}
