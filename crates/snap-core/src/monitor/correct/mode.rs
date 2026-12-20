//! 교정 동작 모드 타입. 모드 3종과 기본값만 담는 데이터 파일.
//! 이름 매핑(`is_mode_name`·`mode_of_setting`)은 `setting_names`가 맡음.

/// 교정 동작 모드 3종. 기본 "감지만"(자동 교정은 켤 때만 도는 별도 동작).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CorrectionMode {
    /// 감지만(기본). 감지와 세션 로그만 남기고 자동 교정은 하지 않음.
    #[default]
    DetectOnly,

    /// 감지+교정(자동). 감지하면 자동 교정 루프(중단→전략→재생성)를 돌림.
    DetectAndCorrect,

    /// 완전 끄기. 감시 자체를 돌리지 않음.
    Off,
}

impl CorrectionMode {
    /// 이 모드에서 자동 교정 루프를 돌리는지 확인. `DetectAndCorrect`만 참.
    #[must_use]
    pub const fn corrects_automatically(&self) -> bool {
        matches!(self, Self::DetectAndCorrect)
    }

    /// 이 모드에서 감시를 돌리는지 확인. `Off`는 거짓.
    #[must_use]
    pub const fn monitors(&self) -> bool {
        !matches!(self, Self::Off)
    }
}
