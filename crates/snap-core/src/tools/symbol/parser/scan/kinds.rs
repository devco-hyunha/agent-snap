//! 노드 종류 표와 종류 판정. 문법 이름 표와 쉬운 이름 낮추기만 맡음.

use tree_sitter::Node;

/// 정의 노드 종류 표. 언어별 문법 이름을 섞음.
pub(super) const DEFINITION_KINDS: [&str; 15] = [
    "function_definition",
    "function_declaration",
    "method_definition",
    "class_definition",
    "class_declaration",
    "struct_declaration",
    "interface_declaration",
    "enum_declaration",
    "struct_item",
    "trait_item",
    "impl_item",
    "function_item",
    "type_declaration",
    "method_declaration",
    "procedure_declaration",
];

/// 이름 노드 종류 표. 이 종류 노드의 텍스트로 이름을 비교함.
pub(super) const NAME_KINDS: [&str; 6] = [
    "identifier",
    "name",
    "property_identifier",
    "constant",
    "type_identifier",
    "type",
];

/// 정의 종류 인자와 노드 종류 일치 확인. 인자가 없으면 전부 통과.
#[must_use]
pub(super) fn kind_matches(node: Node<'_>, kind: Option<&str>) -> bool {
    kind.is_none_or(|wanted| definition_kind_label(node) == wanted)
}

/// 노드가 이름 종류 표에 있는지 확인.
#[must_use]
pub(super) fn is_name_node(node: Node<'_>) -> bool {
    NAME_KINDS.contains(&node.kind())
}

/// 정의 노드의 종류 라벨. 문법 종류 이름을 쉬운 이름으로 낮춤.
#[must_use]
pub(super) fn definition_kind_label(node: Node<'_>) -> String {
    let kind = node.kind();
    if kind.contains("function") || kind.contains("method") || kind.contains("procedure") {
        return "function".to_owned();
    }
    if kind.contains("class") {
        return "class".to_owned();
    }
    if kind.contains("struct") {
        return "struct".to_owned();
    }
    if kind.contains("interface") {
        return "interface".to_owned();
    }
    if kind.contains("enum") {
        return "enum".to_owned();
    }
    if kind.contains("trait") || kind.contains("impl") {
        return "impl".to_owned();
    }
    if kind.contains("type") {
        return "type".to_owned();
    }
    "symbol".to_owned()
}
