//! 계층 조립 우선순위·중복 시험. 구체적 우선 배치와 중복 지시 한 곳만 싣기만 확인.

use snap_core::agent::LayerRead;
use snap_core::agent::LayeredRules;
use snap_core::agent::assemble_rules;

/// 작업 폴더(구체적) 지시가 조상 지시 앞에 오는지 확인.
#[test]
fn more_specific_folder_comes_first() {
    let layers = LayeredRules::new(vec![
        LayerRead::Present {
            text: "작업 폴더 지시".to_owned(),
        },
        LayerRead::Present {
            text: "조상 지시".to_owned(),
        },
    ]);

    let got = assemble_rules(&layers).unwrap_or_default();

    let near = got.find("작업 폴더 지시").unwrap_or(usize::MAX);
    let far = got.find("조상 지시").unwrap_or(usize::MAX);
    assert!(
        near < far,
        "the closer folder instruction stays ahead of the ancestor one: {got}"
    );
}

/// 같은 지시가 여러 층에 있으면 한 곳만 싣는지 확인.
#[test]
fn duplicated_instruction_carries_once() {
    let shared = "모든 폴더에 같은 지시";
    let layers = LayeredRules::new(vec![
        LayerRead::Present {
            text: shared.to_owned(),
        },
        LayerRead::Present {
            text: shared.to_owned(),
        },
        LayerRead::Present {
            text: "조상 전용 지시".to_owned(),
        },
    ]);

    let got = assemble_rules(&layers).unwrap_or_default();

    let count = got.matches(shared).count();
    assert_eq!(
        count, 1,
        "the same instruction across layers is carried once: {got}"
    );
    assert!(
        got.contains("조상 전용 지시"),
        "unique ancestor instruction stays: {got}"
    );
}
