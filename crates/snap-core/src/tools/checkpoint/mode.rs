//! 체크포인트 복원 모드 정의와 인자 해석.
//! `code`(기본)·`conversation`·`both` 3모드와 선택 턴 인덱스를 해석함.

use serde_json::Value;

use crate::consts::checkpoint::CHECKPOINT_MODE_BOTH;
use crate::consts::checkpoint::CHECKPOINT_MODE_CODE;
use crate::consts::checkpoint::CHECKPOINT_MODE_CONVERSATION;
use crate::consts::checkpoint::CHECKPOINT_MODE_KEY;
use crate::consts::checkpoint::CHECKPOINT_TURN_KEY;
use crate::locale::checkpoint::CHECKPOINT_MODE_INVALID;

/// 체크포인트 복원 모드 3종. 기본값은 기존 동작과 같은 `Code`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RestoreMode {
    /// 파일 스냅샷만 되돌림.
    #[default]
    Code,
    /// 대화 이력만 되돌림(파일은 변경하지 않음).
    Conversation,
    /// 파일 스냅샷과 대화 이력을 함께 되돌림.
    Both,
}

/// 인자 JSON에서 복원 모드를 읽음. 생략되거나 null이면 기본 `Code`.
pub fn parse_restore_mode(arguments: &Value) -> Result<RestoreMode, &'static str> {
    let Some(raw) = arguments.get(CHECKPOINT_MODE_KEY) else {
        return Ok(RestoreMode::Code);
    };
    if raw.is_null() {
        return Ok(RestoreMode::Code);
    }
    match raw.as_str() {
        Some(CHECKPOINT_MODE_CODE) => Ok(RestoreMode::Code),
        Some(CHECKPOINT_MODE_CONVERSATION) => Ok(RestoreMode::Conversation),
        Some(CHECKPOINT_MODE_BOTH) => Ok(RestoreMode::Both),
        _ => Err(CHECKPOINT_MODE_INVALID.as_str()),
    }
}

/// 인자 JSON에서 선택 복원 대상 턴 인덱스를 읽음.
#[must_use]
pub fn parse_turn_index(arguments: &Value) -> Option<u64> {
    arguments.get(CHECKPOINT_TURN_KEY).and_then(Value::as_u64)
}
