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

/// 기존 JSONC 주석·다른 필드를 유지한 채 `agent.queue_depth`와 선택 `language`만 원자 저장함.
pub(super) fn save_settings_jsonc(
    config_path: &Path,
    queue_depth: usize,
    language: Option<&str>,
) -> Result<(), ()> {
    let text = match std::fs::read_to_string(config_path) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => "{}\n".to_owned(),
        Err(_) => return Err(()),
    };
    let mut non_object_agent = false;
    let edited = edit_jsonc(&text, |root| {
        if let Some(lang) = language {
            let lang_val = CstInputValue::String(lang.to_owned());
            if let Some(prop) = root.get("language") {
                prop.replace_with("language", lang_val);
            } else {
                root.append("language", lang_val);
            }
        }
        let Some(agent) = root.object_value_or_create("agent") else {
            non_object_agent = true;
            return;
        };
        let value = CstInputValue::Number(queue_depth.to_string());
        if let Some(prop) = agent.get("queue_depth") {
            prop.replace_with("queue_depth", value);
        } else {
            agent.append("queue_depth", value);
        }
    })
    .map_err(|_| ())?;
    if non_object_agent {
        return Err(());
    }
    write_text_atomic(config_path, &edited).map_err(|_| ())
}
