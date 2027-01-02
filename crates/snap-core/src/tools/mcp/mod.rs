//! MCP 확장 모듈 선언과 재수출.
//! 외부 도구 서버의 도구를 `Tool` 등록으로 루프에 붙이고 승인 규칙과 결합한다(승인 모드 3종 + 와일드카드 규칙 병행).

pub mod approval_mode;
pub mod decl;
pub mod decl_parse;
pub mod export;
pub mod load;
pub mod mode_rules;
pub mod register;
pub mod result_render;
pub mod session;
pub mod session_bridge;
pub mod tool;

pub use approval_mode::ServerApprovalMode;
pub use approval_mode::mode_of_name;
pub use decl::McpServerDecl;
pub use export::export_shareable_decls;
pub use export::project_mcp_path;
pub use load::load_decls;
pub use load::load_merged_decls;
pub use load::servers_path;
pub use mode_rules::approval_required;
pub use mode_rules::tool_verdict;
pub use register::register_decls;
pub use register::register_decls_sync;
pub use session::McpSession;
pub use session_bridge::BridgeSession;
pub use tool::McpTool;
