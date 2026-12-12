//! 훅 승인 판정 결과. 통과·거부와 함께 판정 사유 한 줄을 담음.

/// 훅 승인 게이트 판정 한 번의 결과.
pub struct HookGateVerdict {
    /// 승인 여부. `Approved`일 때만 참.
    pub allowed: bool,

    /// 판정 사유 문구. 표식 승인은 표식 사유, 나머지는 `reason_of` 사유.
    pub reason: &'static str,
}
