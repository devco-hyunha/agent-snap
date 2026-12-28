//! 사이드 채팅 모듈 선언과 재수출.
//! 같은 세션의 별도 스레드 저장·단발 모델 실행·HTTP 라우트 신호 변환을 각각 맡김.
pub mod exchange;
pub mod routes;
pub mod run;
pub mod store;
pub mod types;

pub use routes::side_get_route;
pub use routes::side_post_route;
pub use run::SideRunMaterials;
pub use store::append_side_message;
pub use store::read_side_messages;
pub use store::side_file_in;
