//! 교정 콜백 데이터 타입. 전략 적용 콜백·이벤트·끊기 표시 손 별칭과 이벤트 만들기만 담음.
//! 끊기 표시 판정은 `limit/break_flag`가 맡음.

use crate::monitor::correct::category_key;
use crate::monitor::detect::DetectionCategory;

/// 감지 결과를 받았을 때 부르는 교정 콜백.
/// 감지 결과와 시도 회차를 받아 성공 여부(교정 결과가 적용됐는지)를 반환.
pub type CorrectionHandler = std::sync::Arc<dyn Fn(&CorrectionEvent) -> bool + Send + Sync>;

/// 교정 루프가 콜백에 넘기는 이벤트 하나. 감지 결과와 시도 회차를 담음.
#[derive(Debug, Clone, PartialEq)]
pub struct CorrectionEvent {
    /// 이번 교정 시도 회차(1부터 시작).
    pub attempt: u32,

    /// 교정할 감지 범주 이름 소문자 표기(사람 문구가 아님).
    pub category: String,
}

/// 감지 결과에서 교정 이벤트를 만듦. 범주 이름은 소문자 표기 정본을 씀.
/// 이벤트 타입과 같은 변경 이유가 많아 한 파일에 둔다(단일 함수 파일 분리는 과도해서 합침).
#[must_use]
pub fn correction_event(category: DetectionCategory, attempt: u32) -> CorrectionEvent {
    CorrectionEvent {
        attempt,
        category: category_key(category).to_owned(),
    }
}

/// 감지 끊기 표시 공유 손. 감시-교정 배선이 세우고 재요청 감싼기가 읽음.
pub type BreakFlagHandle = std::sync::Arc<crate::monitor::correction::limit::BreakFlag>;
