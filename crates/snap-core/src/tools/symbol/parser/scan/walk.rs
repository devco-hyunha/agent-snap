//! 본문을 파싱하고 심볼 정의·이름 참조 노드를 모음.
//! 노드 종류 표는 `kinds`, 결과 타입은 `definition`, 이름 읽기는 `extract`가 맡음.

use crate::tools::symbol::parser::scan::definition::DefinitionHit;
use crate::tools::symbol::parser::scan::extract::definition_name;
use crate::tools::symbol::parser::scan::extract::is_definition;
use crate::tools::symbol::parser::scan::kinds;
use tree_sitter::Node;
use tree_sitter::Parser;
use tree_sitter::Point;
use tree_sitter::Tree;

/// 본문과 언어로 구문 트리 만듦. 파서 설정 실패면 없음.
#[must_use]
pub fn parse_tree(text: &str, language: tree_sitter::Language) -> Option<Tree> {
    let mut parser = Parser::new();
    parser.set_language(&language).ok()?;
    parser.parse(text, None)
}

/// 이름과 일치하는 정의 노드 목록. 종류 인자가 다르면 건너뜀.
#[must_use]
pub fn find_definitions(
    tree: &Tree,
    text: &str,
    name: &str,
    kind: Option<&str>,
) -> Vec<DefinitionHit> {
    let mut found = Vec::new();
    visit(tree.root_node(), &mut |node| {
        if !is_definition(node) {
            return;
        }
        let hit_name = definition_name(node, text);
        if hit_name != name || !kinds::kind_matches(node, kind) {
            return;
        }
        found.push(DefinitionHit::of(node, hit_name));
    });
    found
}

/// 파일 전체 심볼 정의 목록. 종류 필터 없이 전부 모음.
#[must_use]
pub fn collect_definitions(tree: &Tree, text: &str) -> Vec<DefinitionHit> {
    let mut found = Vec::new();
    visit(tree.root_node(), &mut |node| {
        if !is_definition(node) {
            return;
        }
        let hit_name = definition_name(node, text);
        if hit_name.is_empty() {
            return;
        }
        found.push(DefinitionHit::of(node, hit_name));
    });
    found
}

/// 이름과 일치하는 참조 위치 목록. 정의 노드 자체도 포함.
#[must_use]
pub fn find_reference_points(tree: &Tree, text: &str, name: &str) -> Vec<Point> {
    let mut found = Vec::new();
    visit(tree.root_node(), &mut |node| {
        if kinds::is_name_node(node)
            && node
                .utf8_text(text.as_bytes())
                .is_ok_and(|value| value == name)
        {
            found.push(node.start_position());
        }
    });
    found
}

/// 노드를 깊이 우선으로 하나씩 훑음.
fn visit(node: Node<'_>, callback: &mut impl FnMut(Node<'_>)) {
    callback(node);
    for index in 0..node.child_count() {
        if let Some(child) = node.child(index) {
            visit(child, callback);
        }
    }
}
