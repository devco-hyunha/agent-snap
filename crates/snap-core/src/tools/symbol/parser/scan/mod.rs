//! 구문 트리 스캔 선언. 파싱·종류 표·결과 타입·이름 읽기는 형식별 파일이 각각 맡음.

pub(crate) mod definition;
pub(crate) mod extract;
pub(crate) mod kinds;
pub(crate) mod walk;

pub(crate) use definition::DefinitionHit;
pub(crate) use walk::collect_definitions;
pub(crate) use walk::find_definitions;
pub(crate) use walk::find_reference_points;
pub(crate) use walk::parse_tree;
