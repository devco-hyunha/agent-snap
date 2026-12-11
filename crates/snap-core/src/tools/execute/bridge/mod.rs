//! 스크립트 워커 안의 도구 호출 실행. 승인 판정·대기도 워커 런타임 안에서 비동기로 돌림.
//!
//! 승인 대기는 블록킹 대기가 아니라 `approval_of`의 `Send` future.
//! 스크립트 워커에는 런타임이 없으므로 새 스레드에서 런타임 하나를 만들어 그 future를 돌림.
//! 승인 대상이 아닌 도구는 승인 판정 없이 실행만 이 런타임으로 넘김.

mod run;

pub(crate) use run::approved_call;
pub(crate) use run::run_tool;
