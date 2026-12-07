//! 웹 검색 모듈 선언과 재수출.
//! 백엔드 선택(`backend`)·호출 상한(`limit`)·실행 흐름(`run`)·요청 전송(`query`)·
//! 결과 조립(`format`)·결과 타입(`types`)을 파일로 나눔.

mod backend;
mod format;
mod limit;
mod query;
mod run;
mod types;

pub(crate) use limit::CallLimit;
pub(crate) use run::run_search;
