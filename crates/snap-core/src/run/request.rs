//! 실행 루프 입력 조립. 과제 원문·모드별 규범·계층 AGENTS.md·선택 컨텍스트를 채움.

use std::path::Path;

use crate::agent::LoopRequest;
use crate::agent::RuntimePromptInput;
use crate::agent::build_runtime_norms;
use crate::agent::gather_project_rules;
use crate::agent::read_project_rules;
use crate::locale::agent::SYSTEM_NORMS;
use crate::run::context_layers::load_context_supplement;

/// 단발·기본 루프 입력 조립. 내장 규범 본문과 프로젝트 규칙·선택 컨텍스트를 채움.
#[must_use]
pub fn build_request(task: &str, working_dir: &Path) -> LoopRequest {
    let mut request = LoopRequest::new("", task, SYSTEM_NORMS.as_str(), working_dir);
    let read = read_project_rules(working_dir);
    request.fill_project_rules(&read);
    request.set_context_supplement(load_context_supplement(working_dir));
    request
}

/// 런타임 루프 입력 조립. 모드별·외부 프롬프트·조상 계층 AGENTS.md·선택 컨텍스트를 채움.
#[must_use]
pub fn build_runtime_request(
    task: &str,
    working_dir: &Path,
    config_dir: Option<&Path>,
    plan_mode: bool,
    frozen_norms: Option<&str>,
) -> LoopRequest {
    let norms = match frozen_norms {
        Some(text) => text.to_owned(),
        None => build_runtime_norms(RuntimePromptInput {
            working_dir,
            config_dir,
            plan_mode,
        }),
    };
    let mut request = LoopRequest::new("", task, &norms, working_dir);
    let layers = gather_project_rules(working_dir);
    request.fill_layered_rules(&layers);
    request.set_context_supplement(load_context_supplement(working_dir));
    request
}
