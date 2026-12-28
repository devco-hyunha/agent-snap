//! 대화형 터미널 승인자. 표준 입력이 터미널일 때만 묻고 비대화형·EOF·만료·미확인 입력은 거부함.

use std::collections::HashSet;
use std::io::IsTerminal;
use std::sync::Arc;
use std::sync::Mutex;

use snap_core::agent::chat::approval_prompt_of;
use snap_core::agent::chat::approval_prompt_text;
use snap_core::tools::Approval;
use snap_core::tools::ApprovalAction;
use snap_core::tools::ApprovalFuture;
use snap_core::tools::AsyncApprover;

use super::choice::ApprovalChoice;
use super::prompt::ask_stdin;

/// 터미널 표준 입력으로 확인을 받는 대화형 승인자.
pub struct TerminalApprover {
    /// 이번 세션 동안 허용하기로 한 `(도구 이름, 동작 키)` 목록.
    session_allows: Arc<Mutex<HashSet<(String, String)>>>,
    /// 표준 입력이 실제 대화형 터미널인지 여부(시험에서는 거짓으로 주입 가능).
    interactive: bool,
}

impl Default for TerminalApprover {
    fn default() -> Self {
        Self::new()
    }
}

impl TerminalApprover {
    /// 현재 표준 입력 터미널 여부를 감지해 승인자를 만듦.
    #[must_use]
    pub fn new() -> Self {
        Self::with_interactive(std::io::stdin().is_terminal())
    }

    /// 대화형 여부를 명시해 승인자를 만듦.
    #[must_use]
    pub fn with_interactive(interactive: bool) -> Self {
        Self {
            session_allows: Arc::new(Mutex::new(HashSet::new())),
            interactive,
        }
    }

    /// `(도구 이름, 동작 키)`가 세션 허용 목록에 있는지 확인.
    #[must_use]
    pub fn is_session_allowed(&self, tool_name: &str, action_key: &str) -> bool {
        self.session_allows
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .contains(&(tool_name.to_owned(), action_key.to_owned()))
    }
}

impl AsyncApprover for TerminalApprover {
    fn request(&self, action: ApprovalAction) -> ApprovalFuture<'_> {
        let key = (action.tool_name.clone(), action.action_key.clone());
        if self.is_session_allowed(&key.0, &key.1) {
            return Box::pin(async { Approval::Approved });
        }
        if !self.interactive {
            return Box::pin(async { Approval::Rejected });
        }
        let allows = Arc::clone(&self.session_allows);
        let prompt = approval_prompt_text(&approval_prompt_of(&action));
        Box::pin(async move {
            let joined = tokio::task::spawn_blocking(move || ask_stdin(&prompt)).await;
            match joined.unwrap_or(ApprovalChoice::Reject) {
                ApprovalChoice::Once => Approval::Approved,
                ApprovalChoice::Session => {
                    allows.lock().unwrap_or_else(|e| e.into_inner()).insert(key);
                    Approval::Approved
                }
                ApprovalChoice::Reject => Approval::Rejected,
            }
        })
    }
}
