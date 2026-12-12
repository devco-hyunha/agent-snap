//! 목록 등록 창구. 등록을 하나 모으고 세션을 함께 보유.

use crate::tools::background::list::BackgroundList;
use crate::tools::background::list::Row;
use crate::tools::background::state::BackgroundEntry;
use crate::tools::spawn::Spawned;

impl BackgroundList {
    /// 빈 목록으로 시작.
    pub fn new() -> Self {
        Self::default()
    }

    /// 등록을 하나 모음. 잠금이 풀린 경우에도 등록은 조용히 건너뜀(호출부가 원인을 밝힘).
    pub fn register(&self, entry: BackgroundEntry) {
        let Ok(mut rows) = self.rows.lock() else {
            return;
        };
        rows.push(Row {
            entry: Some(entry),
            session: None,
        });
    }

    /// 등록을 하나 모음. 목록 인덱스를 돌려주고 자식·트리 수명을 함께 보유.
    /// 잠금이 풀린 경우 등록을 건너뛰고 없음.
    pub(crate) fn register_with_session(
        &self,
        entry: BackgroundEntry,
        session: Spawned,
    ) -> Option<usize> {
        let mut rows = self.rows.lock().ok()?;
        let index = rows.len();
        rows.push(Row {
            entry: Some(entry),
            session: Some(session),
        });
        Some(index)
    }
}
