//! 훅 지점 모듈 선언과 재수출. 이벤트→핸들러 구조.
//! 훅 동작은 도구 실행과 같은 승인 게이트를 지나고, 타임아웃 초과 시 그 호출만 거부.
mod decl;
mod decl_parse;
mod gate;
mod input;
mod load;
mod result;
mod runner;
mod script;
mod table;
mod verdict;

pub use decl::HookDecl;
pub use decl::HookEntry;
pub use load::hooks_from_rules;
pub use result::HookDenialKind;
pub use result::HookOutcomeRecord;
pub use result::HookRun;
pub use runner::HookRunContext;
pub use runner::run_hooks_for;
pub use script::run_hook_script;
