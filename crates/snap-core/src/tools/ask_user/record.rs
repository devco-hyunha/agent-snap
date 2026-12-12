//! 대기 중인 사용자 질문 한 건. 배치(비대화형)에서는 이 기록이 남고 루프는 임의로 진행하지 않음.

/// 사용자 질문 대기 상태. 답이 도착할 때까지 대기로만 씀.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum QuestionState {
    /// 사용자 응답을 기다림. 임의 진행 없음.
    #[default]
    Awaiting,
}

/// 대기 중인 사용자 질문 한 건. 질문 문구와 대기 상태를 함께 담음.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuestionRecord {
    /// 사용자에게 물을 질문 문구.
    pub question: String,

    /// 대기 상태.
    pub state: QuestionState,
}

impl QuestionRecord {
    /// 대기 상태로 질문 기록을 만듦.
    pub fn awaiting(question: impl Into<String>) -> Self {
        Self {
            question: question.into(),
            state: QuestionState::Awaiting,
        }
    }
}
