//! 사용자 지시 최상위 배치 시험. 대화 중 사용자가 준 지시가 파일 지시보다
//! 최상위(맥락 앞)에 놓임을 확인한다(04-1 T4 이관, T4 완료 조건).

use snap_core::agent::chat::InstructionBlock;
use snap_core::agent::chat::InstructionKind;
use snap_core::agent::chat::assemble_top_first;

#[test]
fn user_direct_instruction_comes_before_file_based() {
    let blocks = vec![
        InstructionBlock {
            kind: InstructionKind::FileBased,
            text: "파일 지시".to_owned(),
        },
        InstructionBlock {
            kind: InstructionKind::UserDirect,
            text: "사용자 직접 지시".to_owned(),
        },
    ];

    let text = assemble_top_first(&blocks);

    let user_pos = text.find("사용자 직접 지시").expect("user text present");
    let file_pos = text.find("파일 지시").expect("file text present");
    assert!(
        user_pos < file_pos,
        "the user-direct instruction is placed at the top"
    );
}

#[test]
fn empty_blocks_are_skipped() {
    let blocks = vec![
        InstructionBlock {
            kind: InstructionKind::UserDirect,
            text: "  ".to_owned(),
        },
        InstructionBlock {
            kind: InstructionKind::FileBased,
            text: "파일 지시".to_owned(),
        },
    ];

    let text = assemble_top_first(&blocks);
    assert_eq!(text, "파일 지시", "an empty block is skipped");
}

#[test]
fn same_kind_keeps_the_original_order() {
    let blocks = vec![
        InstructionBlock {
            kind: InstructionKind::FileBased,
            text: "파일 지시 가".to_owned(),
        },
        InstructionBlock {
            kind: InstructionKind::FileBased,
            text: "파일 지시 나".to_owned(),
        },
    ];

    let text = assemble_top_first(&blocks);
    let first = text.find("파일 지시 가").expect("first present");
    let second = text.find("파일 지시 나").expect("second present");
    assert!(first < second, "same kind keeps the original order");
}
