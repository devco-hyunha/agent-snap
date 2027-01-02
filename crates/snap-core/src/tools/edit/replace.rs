//! `edit_file` 치환 로직. 정확 매칭·들여쓰기 완화 유일 매칭·`replace_all`·다중 편집 원자 적용.

use serde_json::Value;
use similar::TextDiff;

use crate::consts::arguments::NEW_KEY;
use crate::consts::arguments::OLD_KEY;
use crate::locale::file::FILE_EDIT_MULTIPLE;
use crate::locale::file::FILE_EDIT_NOT_FOUND;
use crate::tools::ToolOutcome;
use crate::tools::failure;
use crate::tools::support::texts::empty_argument_failure;
use crate::tools::support::texts::missing_argument_failure;

/// 단일 편집 또는 `edits` 배열을 메모리에서 원자적으로 적용.
pub(super) fn apply_all(before: &str, arguments: &Value) -> Result<String, ToolOutcome> {
    if let Some(edits) = arguments.get("edits").and_then(Value::as_array) {
        if edits.is_empty() {
            return Err(empty_argument_failure("edits"));
        }
        let mut current = before.to_owned();
        for item in edits {
            current = apply_single(&current, item)?;
        }
        return Ok(current);
    }
    apply_single(before, arguments)
}

/// 객체 하나에서 `old_string`/`new_string`/`replace_all`을 읽어 치환.
fn apply_single(text: &str, obj: &Value) -> Result<String, ToolOutcome> {
    let old = obj
        .get(OLD_KEY)
        .and_then(Value::as_str)
        .ok_or_else(|| missing_argument_failure(OLD_KEY))?;
    if old.is_empty() {
        return Err(empty_argument_failure(OLD_KEY));
    }
    let new = obj
        .get(NEW_KEY)
        .and_then(Value::as_str)
        .ok_or_else(|| missing_argument_failure(NEW_KEY))?;
    let all = obj
        .get("replace_all")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    replace_text(text, old, new, all)
}

/// 단일 치환(`replace_all` 또는 정확 1회 → 들여쓰기 완화 유일 매칭).
pub(super) fn replace_text(
    text: &str,
    old_string: &str,
    new_string: &str,
    replace_all: bool,
) -> Result<String, ToolOutcome> {
    if replace_all {
        if !text.contains(old_string) {
            return Err(failure(FILE_EDIT_NOT_FOUND.to_owned()));
        }
        return Ok(text.replace(old_string, new_string));
    }
    if let Some(exact) = replace_once(text, old_string, new_string) {
        return Ok(exact);
    }
    if text.contains(old_string) {
        return Err(failure(FILE_EDIT_MULTIPLE.to_owned()));
    }
    replace_relaxed_once(text, old_string, new_string)
        .ok_or_else(|| failure(FILE_EDIT_NOT_FOUND.to_owned()))
}

/// 정확히 한 번만 일치할 때 치환.
pub(super) fn replace_once(text: &str, old_string: &str, new_string: &str) -> Option<String> {
    let mut found = text.match_indices(old_string);
    if found.next().is_none() || found.next().is_some() {
        return None;
    }
    Some(text.replacen(old_string, new_string, 1))
}

/// 줄 앞뒤 공백 차이만 완화해 유일하게 일치하는 줄 구간 1곳 치환.
fn replace_relaxed_once(text: &str, old_string: &str, new_string: &str) -> Option<String> {
    let src: Vec<&str> = text.lines().collect();
    let pat: Vec<&str> = old_string.lines().map(str::trim).collect();
    if pat.is_empty() || src.len() < pat.len() {
        return None;
    }
    let mut hits = Vec::new();
    for start in 0..=(src.len() - pat.len()) {
        if (0..pat.len()).all(|i| src[start + i].trim() == pat[i]) {
            hits.push(start);
        }
    }
    if hits.len() != 1 {
        return None;
    }
    let at = hits[0];
    let mut out: Vec<String> = src[..at].iter().map(|s| (*s).to_owned()).collect();
    out.push(new_string.to_owned());
    out.extend(src[at + pat.len()..].iter().map(|s| (*s).to_owned()));
    let mut joined = out.join("\n");
    if text.ends_with('\n') && !joined.ends_with('\n') {
        joined.push('\n');
    }
    Some(joined)
}

/// 편집 전·후 짧은 unified diff 미리보기 생성(최대 40줄).
pub(super) fn preview_diff(before: &str, after: &str) -> String {
    let diff = TextDiff::from_lines(before, after);
    let unified = diff.unified_diff().context_radius(2).to_string();
    unified.lines().take(40).collect::<Vec<_>>().join("\n")
}
