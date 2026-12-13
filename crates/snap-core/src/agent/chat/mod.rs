//! 대화형 모드 표시 모듈 선언과 재수출.
//! 표시 조립은 `display`, 승인 프롬프트 조립은 `prompt`, 턴 취소는 `cancel`,
//! 슬래시 커맨드 해석은 `command`, 모델 목록 조립은 `models`, 엔드포인트 조회는 `discovery`,
//! 모델 교체는 `switch`.

mod cancel;
mod command;
pub mod compact;
mod discovery;
mod display;
mod models;
mod prompt;
mod switch;
mod switch_assemble;
mod switch_window;

pub use cancel::TurnCancel;
pub use command::CommandKind;
pub use command::SlashCommand;
pub use command::parse_slash_command;
pub use discovery::DiscoveredModels;
pub use discovery::discover_all;
pub use display::DisplayKind;
pub use display::DisplayLine;
pub use display::display_lines_of;
pub use display::reasoning_marked;
pub use models::ConfigModelEntry;
pub use models::ModelListing;
pub use models::config_entries;
pub use models::listing_of;
pub use prompt::ApprovalPrompt;
pub use prompt::approval_prompt_of;
pub use prompt::approval_prompt_text;
pub use switch::ModelSwitch;
pub use switch::selection_keys;
pub use switch::switch_failed_text;
pub use switch_assemble::SwitchHandle;
pub use switch_assemble::handle_model_switch;
pub use switch_assemble::state_of;
pub use switch_assemble::switch_notices;
pub use switch_window::SwitchVerdict;
pub use switch_window::precompact_needed;
pub use switch_window::verdict_for;
