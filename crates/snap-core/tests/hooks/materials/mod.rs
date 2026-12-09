//! 훅 시험 재료 선언. 가짜 승인자·임시 폴더·컨텍스트는 `approver`·`setup`,
//! 선언 원문 조립은 `rules_text`, 가짜 도구 등록은 `tool_setup`이 맡음.

mod approver;
pub use approver::AlwaysApproveAsync;
pub use approver::AlwaysRejectAsync;
// 컨텍스트 조립이 쓰는 동기 승인자 칸 채움용. 시험에서 직접 부르지 않음.
#[allow(unused_imports)]
pub use approver::NeverApprove;
// 타임아웃 거부 확인용 가짜 승인자. 현재 시험 묶음에서 부르는 곳이 없음.
#[allow(unused_imports)]
pub use approver::NoReplyAsync;

mod rules_text;
pub use rules_text::rules_text_with;
pub use rules_text::rules_text_with_hooks;
pub use rules_text::rules_text_with_script;

mod setup;
pub use setup::Workspace;
pub use setup::config;
pub use setup::context_with_async;
// 승인자 미주입 컨텍스트 재료. 현재 훅 시험에서 부르는 곳이 없음.
#[allow(unused_imports)]
pub use setup::context_without_approver;

mod tool_setup;
pub use tool_setup::registry_with_tool;
