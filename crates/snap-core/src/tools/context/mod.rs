//! 도구 실행에 주입하는 컨텍스트 선언과 재수출.
//! 필드 정의(`fields`), 생성자 조합(`constructors`), 상태 전이(`state`)로 나뉨.

mod constructors;
mod fields;
mod state;

pub use fields::ToolContext;
