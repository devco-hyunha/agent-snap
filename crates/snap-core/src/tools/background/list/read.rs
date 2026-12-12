//! 목록 열람 창구. 사본·개수·비어 있음·점검 시각 도달 항목 조회만 맡음.

use crate::tools::background::list::BackgroundList;
use crate::tools::background::state::BackgroundEntry;

impl BackgroundList {
    /// 목록 사본을 등록 순서대로 돌려줌.
    pub fn snapshot(&self) -> Vec<BackgroundEntry> {
        let Ok(rows) = self.rows.lock() else {
            return Vec::new();
        };
        rows.iter().filter_map(|row| row.entry.clone()).collect()
    }

    /// 모인 항목 수.
    pub fn len(&self) -> usize {
        self.rows.lock().map(|rows| rows.len()).unwrap_or_default()
    }

    /// 비어 있는지.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// 점검 시각에 도달한 항목 인덱스와 점검 시각을 돌려줌. 세션 유무는 세지 않음.
    ///
    /// 판별은 `is_due`(점검 시각 기준) 하나고, 주기는 항목에 이미 반영된 값이라 여기서 더하지 않음.
    pub fn due_indexes(&self, now_seconds: u64) -> Vec<(usize, u64)> {
        let Ok(rows) = self.rows.lock() else {
            return Vec::new();
        };
        rows.iter()
            .enumerate()
            .filter_map(|(index, row)| {
                let entry = row.entry.as_ref()?;
                crate::tools::background::tick::is_due(entry.check_at, now_seconds)
                    .then_some((index, entry.check_at))
            })
            .collect()
    }
}
