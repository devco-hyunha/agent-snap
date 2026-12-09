//! 정의 노드에서 심볼 이름을 읽고 정의 종류인지 확인. 이름 노드 종류 표는 `kinds`가 맡음.

use crate::tools::symbol::parser::scan::kinds;
use tree_sitter::Node;

/// 노드가 정의 종류 표에 있는지 확인.
#[must_use]
pub(super) fn is_definition(node: Node<'_>) -> bool {
    kinds::DEFINITION_KINDS.contains(&node.kind())
}

/// 정의 노드에서 심볼 이름을 읽음. 이름 자식이 없으면 빈 이름.
#[must_use]
pub(super) fn definition_name(node: Node<'_>, text: &str) -> String {
    for index in 0..node.child_count() {
        let Some(child) = node.child(index) else {
            continue;
        };
        if kinds::is_name_node(child)
            && let Ok(value) = child.utf8_text(text.as_bytes())
        {
            return value.to_owned();
        }
    }
    String::new()
}
