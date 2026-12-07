//! 배치(비대화형) 질문 대기 목록. 잠금 칸으로 감싼 목록 한곳 정본.
//! 관례는 백그라운드 목록(`tools::background::list`)을 따른다.

use std::sync::Mutex;

use crate::tools::ask_user::record::QuestionRecord;

/// 대기 중인 사용자 질문 목록. 스레드 사이에서 함께 쓰이므로 잠금 칸으로 감쌈.
#[derive(Default)]
pub struct QuestionList {
    /// 대기 순서대로 모인 질문.
    records: Mutex<Vec<QuestionRecord>>,
}

impl QuestionList {
    /// 빈 목록으로 시작.
    pub const fn new() -> Self {
        Self {
            records: Mutex::new(Vec::new()),
        }
    }

    /// 질문 하나를 기록함. 잠금이 풀린 경우에도 기록은 조용히 건너뜀(호출부가 원인을 밝힘).
    pub fn record(&self, entry: QuestionRecord) {
        let Ok(mut records) = self.records.lock() else {
            return;
        };
        records.push(entry);
    }

    /// 기록한 질문 목록 사본. 등록 순서대로 읽음.
    pub fn snapshot(&self) -> Vec<QuestionRecord> {
        let Ok(records) = self.records.lock() else {
            return Vec::new();
        };
        records.clone()
    }

    /// 기록한 질문 수.
    pub fn len(&self) -> usize {
        self.records
            .lock()
            .map(|records| records.len())
            .unwrap_or_default()
    }

    /// 기록한 질문이 하나도 없는지.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}
