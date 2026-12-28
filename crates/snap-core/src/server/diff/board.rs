//! 인라인 코멘트 인메모리 보관. 세션별 목록으로 들고 있고 서버 수명 동안만 보관한다(06-4 T4 결정).

use std::sync::Mutex;

use crate::server::diff::types::CommentView;

/// 코멘트 보관소. 잠금으로 감싼 스레드 안전 목록이다.
#[derive(Default)]
pub struct CommentBoard {
    comments: Mutex<Vec<CommentView>>,
}

impl CommentBoard {
    /// 빈 보관소를 만든다.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// 코멘트 한 건을 등록한다.
    pub fn add(&self, comment: CommentView) {
        if let Ok(mut guard) = self.comments.lock() {
            guard.push(comment);
        }
    }

    /// 지정한 세션의 코멘트만 목록으로 내보낸다.
    #[must_use]
    pub fn list_of(&self, session_id: &str) -> Vec<CommentView> {
        self.comments
            .lock()
            .map(|guard| {
                guard
                    .iter()
                    .filter(|comment| comment.session_id == session_id)
                    .cloned()
                    .collect()
            })
            .unwrap_or_default()
    }
}
