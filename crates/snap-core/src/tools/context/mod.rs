//! 도구 실행에 주입하는 컨텍스트 선언과 재수출.
//! 필드 정의(`fields`), 생성자 조합(`constructors`), 상태 전이(`state`)로 나뉜다.
//! 생성자가 쓰는 코드 변환은 `state`에 함께 둔다.

mod constructors;
mod fields;
mod state;

pub use fields::ToolContext;
