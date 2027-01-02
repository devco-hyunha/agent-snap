//! 판정 결과의 사유 문구. 승인 상태별 locale 키를 고름.
//! 승인·거부는 계열이 다른 문구를 씀(통과 사유와 거부 사유 구분).

use crate::locale::run::APPROVAL_APPROVED;
use crate::locale::run::APPROVAL_CANCELLED;
use crate::locale::run::APPROVAL_EXPIRED;
use crate::locale::run::APPROVAL_MISSING;
use crate::locale::run::APPROVAL_REJECTED;
use crate::tools::approval::result::Approval;

/// 판정 결과의 사유 문구. 승인·거부 계열을 나누고, 거부에는 만료·미주입·취소를 밝힘.
pub(crate) fn reason_of(approval: Approval) -> &'static str {
    match approval {
        Approval::Approved => APPROVAL_APPROVED.as_str(),
        Approval::Rejected => APPROVAL_REJECTED.as_str(),
        Approval::Expired => APPROVAL_EXPIRED.as_str(),
        Approval::Missing => APPROVAL_MISSING.as_str(),
        Approval::Cancelled => APPROVAL_CANCELLED.as_str(),
    }
}
