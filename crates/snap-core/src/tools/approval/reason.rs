//! 거부 결과의 사유 문구. 승인 상태별 locale 키를 고름.

use crate::locale::run::APPROVAL_CANCELLED;
use crate::locale::run::APPROVAL_EXPIRED;
use crate::locale::run::APPROVAL_MISSING;
use crate::locale::run::APPROVAL_REJECTED;
use crate::tools::approval::result::Approval;

/// 거부 결과의 사유 문구. locale 키로 만료·미주입·취소를 밝힘.
pub(crate) fn reason_of(approval: Approval) -> &'static str {
    match approval {
        Approval::Expired => APPROVAL_EXPIRED,
        Approval::Missing => APPROVAL_MISSING,
        Approval::Cancelled => APPROVAL_CANCELLED,
        Approval::Rejected | Approval::Approved => APPROVAL_REJECTED,
    }
}
