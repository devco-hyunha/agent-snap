//! 외부 `prompts/`·`rules/` 설정 파일 탐색 로더.
//! 탐색 우선순위: 프로젝트 `.snap/` → 사용자 `config_dir` → 내장 기본값 폴백.

use std::path::Path;

use crate::agent::prompt::budget::truncate_utf8_bytes;
use crate::agent::prompt::types::ExternalPromptFiles;
use crate::consts::agent::EXTERNAL_PROMPT_MAX_BYTES;
use crate::consts::agent::PROJECT_SNAP_DIR_NAME;
use crate::consts::agent::PROMPT_BUILD_FILE;
use crate::consts::agent::PROMPT_PLAN_FILE;
use crate::consts::agent::PROMPT_TOOL_GUIDANCE_FILE;
use crate::consts::agent::PROMPTS_DIR_NAME;
use crate::consts::agent::RULE_MONITOR_FILE;
use crate::consts::agent::RULES_DIR_NAME;

/// 프로젝트 `.snap/` → 사용자 `config_dir` 순서로 외부 프롬프트·규칙 파일 로드.
#[must_use]
pub fn load_external_prompt_files(
    working_dir: &Path,
    config_dir: Option<&Path>,
) -> ExternalPromptFiles {
    ExternalPromptFiles {
        system_build: load_layered(working_dir, config_dir, PROMPTS_DIR_NAME, PROMPT_BUILD_FILE),
        system_plan: load_layered(working_dir, config_dir, PROMPTS_DIR_NAME, PROMPT_PLAN_FILE),
        tool_guidance: load_layered(
            working_dir,
            config_dir,
            PROMPTS_DIR_NAME,
            PROMPT_TOOL_GUIDANCE_FILE,
        ),
        monitor_rules: load_layered(working_dir, config_dir, RULES_DIR_NAME, RULE_MONITOR_FILE),
    }
}

/// 두 경로를 순서대로 확인해 첫 번째 비공백 본문을 바이트 상한에 맞춰 반환.
fn load_layered(
    working_dir: &Path,
    config_dir: Option<&Path>,
    sub_dir: &str,
    file_name: &str,
) -> Option<String> {
    let project_path = working_dir
        .join(PROJECT_SNAP_DIR_NAME)
        .join(sub_dir)
        .join(file_name);
    if let Some(text) = read_non_empty(&project_path) {
        return Some(truncate_utf8_bytes(&text, EXTERNAL_PROMPT_MAX_BYTES));
    }
    let user_path = config_dir?.join(sub_dir).join(file_name);
    read_non_empty(&user_path).map(|text| truncate_utf8_bytes(&text, EXTERNAL_PROMPT_MAX_BYTES))
}

/// 파일이 존재하고 공백 외 내용이 있으면 원문 반환. 실패·빈 파일은 None.
fn read_non_empty(path: &Path) -> Option<String> {
    let raw = std::fs::read_to_string(path).ok()?;
    let trimmed = raw.trim();
    (!trimmed.is_empty()).then(|| trimmed.to_owned())
}
