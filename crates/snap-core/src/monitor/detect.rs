//! 감지 결과 타입. 없음·감지(범주+신호)와 감지 범주만 담는 데이터 파일.

use serde::Deserialize;
use serde::Serialize;

/// 스트림 감시 결과. 감지 없음 또는 범주+신호의 감지 하나.
#[derive(Debug, Clone, PartialEq)]
pub enum Detection {
    /// 감지 없음.
    None,

    /// 감지 하나.
    Found(Box<DetectionHit>),
}

/// 감지 하나. 범주와 신호를 묶음.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DetectionHit {
    /// 감지 범주.
    pub category: DetectionCategory,

    /// 감지 신호. 규격 감시기는 코드 위치를 넣음.
    pub signal: DetectionSignal,

    /// 문제 원문 조각. 문장/줄 단위 원문 그대로, 길면 상수 길이로 제한(05-3 입력·로그용).
    pub evidence: String,

    /// 감지에 쓴 규칙 이름. 정답지·재현에 씀.
    pub rule: String,

    /// 판정 근거 값(비율·횟수·폭 등). 신호에 없는 값은 여기에만 둔다.
    pub measured: Option<String>,
}

/// 감지 범주. 언어 혼합·언어 이탈·글자 반복·도구 호출 반복·기타.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DetectionCategory {
    /// 대상 언어 문장 안의 한자·가나.
    LanguageMix,

    /// 서술 문장의 문자 체계 비율 이탈.
    LanguageDrift,

    /// 글자·접미 반복.
    CharRepetition,

    /// 같은 도구를 같은 인자로 연달아 호출.
    ToolCallRepetition,

    /// 그 밖의 감지.
    Other,
}

/// 감지 신호. 값은 감시기가 채움.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum DetectionSignal {
    /// 대상 언어 밖 문자 구간(범위 포함).
    ForeignScript {
        /// 시작 문자 위치.
        start: usize,

        /// 끝 문자 위치(미만).
        end: usize,

        /// 대상 언어 밖 문자.
        text: String,
    },

    /// 문자 체계 비율.
    ScriptRatio {
        /// 비율을 잰 기준 문자 수.
        measured: usize,

        /// 비율 기준을 넘긴 문자 수.
        outside: usize,
    },

    /// 반복 구간(범위 포함).
    RepeatedSpan {
        /// 반복 시작 문자 위치.
        start: usize,

        /// 반복 끝 문자 위치(미만).
        end: usize,

        /// 반복 단위 문자.
        unit: String,

        /// 반복 횟수.
        count: usize,
    },

    /// 도구 호출 이름과 인자.
    ToolCall {
        /// 호출된 도구 이름.
        name: String,

        /// 호출 인자.
        arguments: String,

        /// 연달아 같은 호출이 반복된 횟수.
        repeats: usize,

        /// 스텝 번호(0부터). 이번 호출 자리.
        streak_step: usize,
    },

    /// 규격 밖 신호. 감시기가 자유롭게 채움.
    Free(String),
}
