//! 설정 파일(`snap.jsonc`) 읽기·JSONC 주석 보존 원자 저장 헬퍼.

use std::path::Path;

use crate::jsonc::CstInputValue;
use crate::jsonc::edit_jsonc;
use crate::jsonc::parse_jsonc;
use crate::jsonc::write_text_atomic;

/// 설정 파일에서 큐 깊이만 꺼냄. 파일이 없거나 해석되지 않으면 없음.
pub(super) fn read_queue_depth_file(config_path: &Path) -> Option<usize> {
    let text = std::fs::read_to_string(config_path).ok()?;
    let value = parse_jsonc(&text).ok()?;
    value
        .get("agent")?
        .get("queue_depth")?
        .as_u64()
        .map(|v| v as usize)
}

/// 설정 파일에서 언어 코드(`ko`·`en`)만 꺼냄.
pub(super) fn read_language_file(config_path: &Path) -> Option<String> {
    let text = std::fs::read_to_string(config_path).ok()?;
    let value = parse_jsonc(&text).ok()?;
    let lang = value.get("language")?.as_str()?;
    matches!(lang, "ko" | "en").then(|| lang.to_owned())
}

/// 설정 파일에서 `agent` 하위 불리언 키 읽기.
pub(super) fn read_agent_bool_file(config_path: &Path, key: &str) -> Option<bool> {
    let text = std::fs::read_to_string(config_path).ok()?;
    let value = parse_jsonc(&text).ok()?;
    value.get("agent")?.get(key)?.as_bool()
}

/// 설정 파일에서 `monitor.mode` 문자열 읽기.
pub(super) fn read_monitor_mode_file(config_path: &Path) -> Option<String> {
    let text = std::fs::read_to_string(config_path).ok()?;
    let value = parse_jsonc(&text).ok()?;
    let mode = value.get("monitor")?.get("mode")?.as_str()?;
    matches!(mode, "off" | "detect_only" | "correct").then(|| mode.to_owned())
}

/// 기존 JSONC 주석·다른 필드를 유지한 채 설정 항목을 원자 저장함.
pub(super) fn save_settings_jsonc(
    config_path: &Path,
    body: &crate::server::session::body_types::SettingsBody,
) -> Result<(), ()> {
    let text = match std::fs::read_to_string(config_path) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => "{}\n".to_owned(),
        Err(_) => return Err(()),
    };
    let mut invalid_container = false;
    let edited = edit_jsonc(&text, |root| {
        if let Some(lang) = &body.language {
            set_prop(root, "language", CstInputValue::String(lang.clone()));
        }
        let Some(agent) = root.object_value_or_create("agent") else {
            invalid_container = true;
            return;
        };
        set_prop(
            &agent,
            "queue_depth",
            CstInputValue::Number(body.queue_depth.to_string()),
        );
        if let Some(v) = body.enable_symbol_tools {
            set_prop(&agent, "enable_symbol_tools", CstInputValue::Bool(v));
        }
        if let Some(v) = body.enable_web_tools {
            set_prop(&agent, "enable_web_tools", CstInputValue::Bool(v));
        }
        if let Some(v) = body.enable_execute_tool {
            set_prop(&agent, "enable_execute_tool", CstInputValue::Bool(v));
        }
        if let Some(v) = body.prevent_sleep {
            set_prop(&agent, "prevent_sleep", CstInputValue::Bool(v));
        }
        if let Some(mode) = &body.monitor_mode {
            let Some(monitor) = root.object_value_or_create("monitor") else {
                invalid_container = true;
                return;
            };
            set_prop(&monitor, "mode", CstInputValue::String(mode.clone()));
        }
    })
    .map_err(|_| ())?;
    if invalid_container {
        return Err(());
    }
    write_text_atomic(config_path, &edited).map_err(|_| ())
}

/// JSONC 객체에 키를 덮어쓰거나 추가.
fn set_prop(obj: &jsonc_parser::cst::CstObject, key: &str, value: CstInputValue) {
    if let Some(prop) = obj.get(key) {
        prop.replace_with(key, value);
    } else {
        obj.append(key, value);
    }
}
