//! 파일 도구 인자를 읽고 작업 폴더 기준으로 경로를 품.
//! 경로 경계 확인은 다른 곳.

use std::path::PathBuf;

use serde_json::Value;

use crate::consts::arguments::PATH_KEY;
use crate::tools::ToolContext;

/// `path` 인자를 작업 폴더 기준으로 풀어 절대 경로로 만듦. 인자가 없거나 문자열이 아니면 없음.
pub(crate) fn resolve_path(context: &ToolContext<'_>, arguments: &Value) -> Option<PathBuf> {
    let raw = arguments.get(PATH_KEY)?.as_str()?;
    Some(context.working_dir.join(raw))
}

/// 목록·검색 도구의 시작 폴더. `path` 인자가 없거나 비면 작업 폴더.
pub(crate) fn search_root(context: &ToolContext<'_>, arguments: &Value) -> PathBuf {
    let raw = arguments
        .get(PATH_KEY)
        .and_then(Value::as_str)
        .unwrap_or("");
    if raw.is_empty() {
        return context.working_dir.to_path_buf();
    }
    context.working_dir.join(raw)
}

/// 1 이상의 정수 인자 값. 값이 없으면 기본값, 형식이 틀리면 없음.
///
/// 모델이 숫자·문자열 둘 중 하나로 보내는 인자를 같은 규칙으로 읽음.
pub(crate) fn positive_number(arguments: &Value, key: &str, default: usize) -> Option<usize> {
    let Some(value) = arguments.get(key) else {
        return Some(default);
    };
    if let Some(number) = value.as_u64() {
        return (number > 0).then_some(number as usize);
    }
    let parsed: u64 = value.as_str()?.trim().parse().ok()?;
    (parsed > 0).then_some(parsed as usize)
}

/// 선택 문자열 인자 값. 키가 없으면 없음.
pub(crate) fn optional_string<'a>(arguments: &'a Value, key: &str) -> Option<&'a str> {
    arguments.get(key)?.as_str()
}

/// 참 여부 인자 값. 키가 없거나 참이 아니면 거짓.
pub(crate) fn has_true_flag(arguments: &Value, key: &str) -> bool {
    arguments.get(key).and_then(Value::as_bool) == Some(true)
}
