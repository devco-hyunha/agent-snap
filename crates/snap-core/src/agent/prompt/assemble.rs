//! Build/Plan 모드별 런타임 시스템 프롬프트 조립과 예산 적용.

use std::path::Path;

use crate::agent::chat::instruction::InstructionBlock;
use crate::agent::chat::instruction::InstructionKind;
use crate::agent::chat::instruction::assemble_top_first;
use crate::agent::prompt::budget::truncate_utf8_bytes;
use crate::agent::prompt::loader::load_external_prompt_files;
use crate::agent::prompt::types::RuntimePromptInput;
use crate::consts::agent::SYSTEM_NORMS_MAX_BYTES;
use crate::consts::agent::SYSTEM_PROMPT_MAX_BYTES;
use crate::locale::agent::SYSTEM_ENV_MARK;
use crate::locale::agent::SYSTEM_EXTERNAL_RULES_MARK;
use crate::locale::agent::SYSTEM_NORMS;
use crate::locale::agent::SYSTEM_NORMS_PLAN;
use crate::locale::agent::SYSTEM_PROJECT_RULES_MARK;
use crate::locale::agent::SYSTEM_TOOL_GUIDANCE_MARK;

/// 규범 뒤에 AGENTS.md 원문을 붙인 시스템 프롬프트 본문.
#[must_use]
pub fn system_text(norms: &str, project_rules: Option<&str>) -> String {
    system_text_with_direct(norms, None, project_rules)
}

/// 사용자 직접 지시를 파일 지시(`AGENTS.md`)보다 최상위에 배치해 시스템 프롬프트 조립.
#[must_use]
pub fn system_text_with_direct(
    norms: &str,
    user_direct: Option<&str>,
    project_rules: Option<&str>,
) -> String {
    let mut blocks = Vec::new();
    if let Some(direct) = user_direct.map(str::trim).filter(|s| !s.is_empty()) {
        blocks.push(InstructionBlock {
            kind: InstructionKind::UserDirect,
            text: direct.to_owned(),
        });
    }
    if let Some(rules) = project_rules.map(str::trim).filter(|s| !s.is_empty()) {
        blocks.push(InstructionBlock {
            kind: InstructionKind::FileBased,
            text: format!("{SYSTEM_PROJECT_RULES_MARK}\n{rules}"),
        });
    }
    let ordered = assemble_top_first(&blocks);
    if ordered.is_empty() {
        norms.to_owned()
    } else {
        format!("{norms}\n\n{ordered}")
    }
}

/// 모드별 기본 규범·외부 파일·실행 환경을 바이트 예산 안에서 조립.
#[must_use]
pub fn build_runtime_norms(input: RuntimePromptInput<'_>) -> String {
    let external = load_external_prompt_files(input.working_dir, input.config_dir);
    let base_raw = if input.plan_mode {
        external
            .system_plan
            .as_deref()
            .unwrap_or(SYSTEM_NORMS_PLAN.as_str())
    } else {
        external
            .system_build
            .as_deref()
            .unwrap_or(SYSTEM_NORMS.as_str())
    };
    let mut sections = vec![truncate_utf8_bytes(base_raw, SYSTEM_NORMS_MAX_BYTES)];
    sections.push(runtime_env_section(input.working_dir, input.plan_mode));
    if let Some(guidance) = external.tool_guidance {
        sections.push(format!("{SYSTEM_TOOL_GUIDANCE_MARK}\n{guidance}"));
    }
    if let Some(rules) = external.monitor_rules {
        sections.push(format!("{SYSTEM_EXTERNAL_RULES_MARK}\n{rules}"));
    }
    truncate_utf8_bytes(&sections.join("\n\n"), SYSTEM_PROMPT_MAX_BYTES)
}

/// OS·아키텍처·작업 폴더·모드 메타 블록 생성.
fn runtime_env_section(working_dir: &Path, plan_mode: bool) -> String {
    let mode = if plan_mode { "plan" } else { "build" };
    format!(
        "{SYSTEM_ENV_MARK}\n- os: {}\n- arch: {}\n- workspace: {}\n- mode: {mode}",
        std::env::consts::OS,
        std::env::consts::ARCH,
        working_dir.display(),
    )
}
