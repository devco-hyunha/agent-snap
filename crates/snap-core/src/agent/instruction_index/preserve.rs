//! 읽기 실패 보존. 새 읽기가 실패하면 마지막 정상본을 그대로 보존하고 실패를 표시.
//! "읽기 실패를 삭제로 취급하지 않는다"(리서치 04-2 질문 4, OpenCode 관행).

use crate::agent::memory::body::BodyRead;

/// 한 지시 파일의 마지막 정상본과 마지막 확인 시각(유닉스 초).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LastGood {
    /// 마지막에 정상적으로 읽은 원문. 한 번도 성공한 적이 없으면 빈 문자열.
    pub text: String,

    /// 마지막 정상 읽기 성공 시각(유닉스 초). 한 번도 성공한 적이 없으면 0.
    pub seconds: u64,
}

impl LastGood {
    /// 아직 정상본이 없는 상태.
    #[must_use]
    pub const fn empty() -> Self {
        Self {
            text: String::new(),
            seconds: 0,
        }
    }

    /// 정상본이 있는지. 한 번도 성공한 적이 없으면 없음.
    #[must_use]
    pub const fn has_text(&self) -> bool {
        !self.text.is_empty()
    }
}

/// 새 읽기 결과를 받아 갱신한 보존 상태를 돌려줌.
/// 성공하면 정상본을 갱신하고, 실패·없음이면 마지막 정상본을 그대로 보존함.
/// `now_seconds`는 호출부가 주입한다(나이 표기와 같은 시계 기준).
#[must_use]
pub fn keep_last_good(
    last_good: &LastGood,
    read: &BodyRead,
    now_seconds: u64,
) -> (LastGood, BodyRead) {
    match read {
        BodyRead::Present { text } => (
            LastGood {
                text: text.clone(),
                seconds: now_seconds,
            },
            read.clone(),
        ),
        // 실패·없음 모두 마지막 정상본은 건드리지 않는다.
        BodyRead::Failed | BodyRead::Missing => (last_good.clone(), read.clone()),
    }
}
