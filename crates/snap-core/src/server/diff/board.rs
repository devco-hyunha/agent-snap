//! 인라인 코멘트 인메모리 저장소. 세션별 목록으로 서버 실행 동안만 유지.

use std::sync::Mutex;

use crate::server::diff::types::CommentView;

/// 코멘트 보관소. 잠금으로 감싼 스레드 안전 목록이다.
#[derive(Default)]
pub struct CommentBoard {
    comments: Mutex<Vec<CommentView>>,
}

impl CommentBoard {
    /// 빈 보관소를 만듦.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// 코멘트 한 건을 등록함.
    pub fn add(&self, comment: CommentView) {
        if let Ok(mut guard) = self.comments.lock() {
            guard.push(comment);
        }
    }

    /// 지정한 세션의 코멘트만 목록으로 내보냄.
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
