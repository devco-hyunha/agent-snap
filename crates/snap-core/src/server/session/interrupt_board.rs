//! 실행 중 턴을 멈추는 interrupt 표시 자리. 세션 ID 단위로 멈춤 요청을 남김.
//! interrupt 라우트가 세우고 턴 실행이 읽고, 턴이 끝날 때 비움.

use std::collections::HashSet;
use std::sync::Mutex;

/// 세션별 interrupt 표시 자리. 실행 중인 세션만 표시를 들고, 목록 자체는 이 파일이 맡음.
#[derive(Default)]
pub struct InterruptBoard {
    /// 멈춤 요청이 온 세션 ID 목록. 잠금 실패는 표시 없음으로만 받음.
    halted: Mutex<HashSet<String>>,
}

impl InterruptBoard {
    /// 빈 interrupt 표시 자리.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// 세션에 interrupt 표시를 세움. 이미 있어도 그대로 둠.
    pub fn hold(&self, session_id: &str) {
        if let Ok(mut halted) = self.halted.lock() {
            halted.insert(session_id.to_owned());
        }
    }

    /// 세션에 interrupt 표시가 있는지. 잠금 실패는 없음으로 받음.
    #[must_use]
    pub fn halted_of(&self, session_id: &str) -> bool {
        self.halted
            .lock()
            .is_ok_and(|halted| halted.contains(session_id))
    }

    /// 세션의 interrupt 표시를 지움. 턴이 끝날 때 부름.
    pub fn release(&self, session_id: &str) {
        if let Ok(mut halted) = self.halted.lock() {
            halted.remove(session_id);
        }
    }
}
