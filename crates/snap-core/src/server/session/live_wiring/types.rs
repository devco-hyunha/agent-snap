//! 턴 실행 실시간 배선 재료. 델타 관찰 자리·실시간 쌓임 자리·승인 대기 목록·감사 자리만 담음.
//! 배선 동작(구독자 달기)은 `tool.rs`·`approval.rs`가 맡는다.

use std::sync::Arc;

use crate::server::approval::ApprovalBoard;
use crate::server::audit::AuditRecorder;
use crate::server::stream::live_board::LiveBoard;

/// 턴 실행에 실시간 관찰을 이어 붙인 재료. 델타 관찰자와 쌓을 자리, 승인 대기 목록을 담음.
pub struct LiveTurnWiring<'a> {
    /// 실행 중 이벤트를 쌓을 자리.
    pub board: &'a Arc<LiveBoard>,

    /// 확인 요청을 올릴 대기 목록. 요청 발생 알림을 여기에 단다.
    pub approval: &'a Arc<ApprovalBoard>,

    /// 단계·상태 변화를 감사 파일에 남기는 자리. 감시 이벤트도 함께 남음.
    pub audit: &'a Arc<AuditRecorder>,
}
