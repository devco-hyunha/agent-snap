//! 런타임 시스템 프롬프트·외부 파일 로더·세션 동결·AGENTS.md 계층 배선 시험.

use snap_core::agent::PromptFreezeBoard;
use snap_core::agent::RuntimePromptInput;
use snap_core::agent::build_runtime_norms;
use snap_core::agent::load_external_prompt_files;
use snap_core::agent::truncate_utf8_bytes;
use snap_core::consts::agent::PROJECT_RULES_FILE_NAME;
use snap_core::consts::agent::PROJECT_SNAP_DIR_NAME;
use snap_core::consts::agent::PROMPT_BUILD_FILE;
use snap_core::consts::agent::PROMPT_PLAN_FILE;
use snap_core::consts::agent::PROMPTS_DIR_NAME;
use snap_core::consts::agent::RULE_MONITOR_FILE;
use snap_core::consts::agent::RULES_DIR_NAME;
use snap_core::locale::agent::SYSTEM_NORMS;
use snap_core::locale::agent::SYSTEM_NORMS_PLAN;
use snap_core::locale::agent::SYSTEM_PROMPT_TRUNCATED_MARK;
use snap_core::run::build_runtime_request;

#[test]
fn runtime_norms_differ_between_build_and_plan_modes() {
    let dir = tempfile::tempdir().expect("tempdir");
    let build = build_runtime_norms(RuntimePromptInput {
        working_dir: dir.path(),
        config_dir: None,
        plan_mode: false,
    });
    let plan = build_runtime_norms(RuntimePromptInput {
        working_dir: dir.path(),
        config_dir: None,
        plan_mode: true,
    });

    assert!(build.contains(SYSTEM_NORMS.as_str()));
    assert!(build.contains("- mode: build"));
    assert!(plan.contains(SYSTEM_NORMS_PLAN.as_str()));
    assert!(plan.contains("- mode: plan"));
    assert_ne!(build, plan);
}

#[test]
fn external_prompt_loader_prefers_project_over_config_over_builtin() {
    let project = tempfile::tempdir().expect("project");
    let config = tempfile::tempdir().expect("config");

    let cfg_prompts = config.path().join(PROMPTS_DIR_NAME);
    std::fs::create_dir_all(&cfg_prompts).expect("cfg prompts");
    std::fs::write(cfg_prompts.join(PROMPT_BUILD_FILE), "user build prompt").expect("write");
    std::fs::write(cfg_prompts.join(PROMPT_PLAN_FILE), "user plan prompt").expect("write");

    let proj_prompts = project
        .path()
        .join(PROJECT_SNAP_DIR_NAME)
        .join(PROMPTS_DIR_NAME);
    let proj_rules = project
        .path()
        .join(PROJECT_SNAP_DIR_NAME)
        .join(RULES_DIR_NAME);
    std::fs::create_dir_all(&proj_prompts).expect("proj prompts");
    std::fs::create_dir_all(&proj_rules).expect("proj rules");
    std::fs::write(proj_prompts.join(PROMPT_BUILD_FILE), "project build prompt").expect("write");
    std::fs::write(proj_rules.join(RULE_MONITOR_FILE), "custom monitor rule").expect("write");

    let loaded = load_external_prompt_files(project.path(), Some(config.path()));
    assert_eq!(loaded.system_build.as_deref(), Some("project build prompt"));
    assert_eq!(loaded.system_plan.as_deref(), Some("user plan prompt"));
    assert_eq!(loaded.monitor_rules.as_deref(), Some("custom monitor rule"));
}

#[test]
fn truncate_utf8_bytes_preserves_char_boundary() {
    let text = "가나다라마바사아자차카타파하".repeat(20);
    let cut = truncate_utf8_bytes(&text, 64);
    assert!(cut.len() <= 64);
    assert!(cut.contains(SYSTEM_PROMPT_TRUNCATED_MARK.as_str()));
}

#[test]
fn prompt_freeze_board_keeps_first_turn_until_mode_changes() {
    let board = PromptFreezeBoard::new();
    let first = board.get_or_freeze("s1", false, || "turn-1-build".to_owned());
    let second = board.get_or_freeze("s1", false, || "turn-2-changed".to_owned());
    let switched = board.get_or_freeze("s1", true, || "turn-3-plan".to_owned());

    assert_eq!(first, "turn-1-build");
    assert_eq!(second, "turn-1-build");
    assert_eq!(switched, "turn-3-plan");
}

#[test]
fn build_runtime_request_gathers_ancestor_agents_md() {
    let root = tempfile::tempdir().expect("root");
    let child = root.path().join("sub");
    std::fs::create_dir_all(&child).expect("child");
    std::fs::write(root.path().join(PROJECT_RULES_FILE_NAME), "parent rule").expect("parent");
    std::fs::write(child.join(PROJECT_RULES_FILE_NAME), "child rule").expect("child rule");

    let req = build_runtime_request("작업", &child, None, false, None);
    let rules = req.project_rules.expect("assembled rules");
    assert!(rules.contains("child rule"));
    assert!(rules.contains("parent rule"));
    assert!(
        rules.find("child rule").expect("child pos")
            < rules.find("parent rule").expect("parent pos")
    );
}
