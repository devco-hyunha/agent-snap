//! 스캔 결과로 얻은 정의 하나. 이름·위치·종류 라벨만 담는 타입 정의 파일.

use tree_sitter::Node;

use crate::tools::symbol::parser::scan::kinds;

/// 스캔 결과로 얻은 정의 하나. 이름·위치·종류 라벨만 담음.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DefinitionHit {
    /// 심볼 이름.
    pub name: String,

    /// 시작 줄 번호.
    pub start_line: usize,

    /// 끝 줄 번호.
    pub end_line: usize,

    /// 종류 라벨. 함수·클래스처럼 쉬운 이름으로 낮춤.
    pub kind: String,
}

impl DefinitionHit {
    /// 트리 노드로 정의 하나 만듦.
    pub(crate) fn of(node: Node<'_>, name: String) -> Self {
        Self {
            name,
            start_line: node.start_position().row,
            end_line: node.end_position().row,
            kind: kinds::definition_kind_label(node),
        }
    }
}
