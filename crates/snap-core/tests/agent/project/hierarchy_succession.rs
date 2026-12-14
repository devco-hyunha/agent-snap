//! 계층 창구와 03 최소 읽기 창구의 계승 확인 시험.
//! 작업 폴더 루트 파일이 계층 합본에서 같은 원문으로 담기고,
//! 03의 `read_project_rules` 결과가 계층 첫 층과 같은지 확인.

use snap_core::agent::LayerRead;
use snap_core::agent::ProjectRulesRead;
use snap_core::agent::assemble_rules;
use snap_core::agent::gather_project_rules;
use snap_core::agent::over_limit_notice;
use snap_core::agent::read_project_rules;
use snap_core::consts::agent::PROJECT_RULES_MAX_BYTES;

use crate::project::materials::working_folder;
use crate::project::materials::write_bytes;

/// 03 최소 읽기가 본 원문이 계층 합본 첫 원문과 같은지 확인.
#[test]
fn root_file_text_survives_as_hierarchy_first_block() {
    let (temp, dir) = working_folder();
    write_bytes(temp.path(), "AGENTS.md", "조상 지시".as_bytes());
    let rules = "작업 폴더 지시\n둘째 줄";
    write_bytes(dir.as_path(), "AGENTS.md", rules.as_bytes());

    let single = read_project_rules(dir.as_path());
    let layered = gather_project_rules(dir.as_path());

    assert_eq!(
        single.rules_text().as_deref(),
        Some(rules),
        "03 minimal read still returns the root file text"
    );
    let assembled = assemble_rules(&layered).unwrap_or_default();
    assert!(
        assembled.starts_with(rules),
        "hierarchy assembly keeps the working folder file text first: {assembled}"
    );
}

/// 계층 첫 원문 층이 03 최소 읽기 결과와 같은지 확인.
#[test]
fn first_layer_matches_minimal_read_result() {
    let (_temp, dir) = working_folder();
    write_bytes(dir.as_path(), "AGENTS.md", "지시 한 줄".as_bytes());

    let single = read_project_rules(dir.as_path());
    let layered = gather_project_rules(dir.as_path());

    let first = layered.layers().first().expect("hierarchy has layers");
    match (&single, first) {
        (ProjectRulesRead::Present { text }, LayerRead::Present { text: layer }) => {
            assert_eq!(text, layer, "first layer equals the minimal read text")
        }
        (ProjectRulesRead::Missing, LayerRead::Missing) => {}
        (ProjectRulesRead::Failed, LayerRead::Failed) => {}
        other => panic!("first layer diverges from the minimal read: {other:?}"),
    }
}

/// 계층 전체 상한 초과 표시가 03 상한 상수를 그대로 쓰는지 확인.
#[test]
fn over_limit_notice_uses_shared_limit_constant() {
    let (temp, dir) = working_folder();
    let long = "a".repeat(PROJECT_RULES_MAX_BYTES);
    write_bytes(temp.path(), "AGENTS.md", long.as_bytes());
    write_bytes(dir.as_path(), "AGENTS.md", "지시".as_bytes());

    let layered = gather_project_rules(dir.as_path());

    assert!(
        over_limit_notice(&layered).is_some(),
        "hierarchy total over the shared limit carries the notice"
    );
}
