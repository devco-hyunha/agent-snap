//! 턴 요청 첨부 타입. json 첨부 항목과 검증 결과 모양만 정의.

use serde::Deserialize;

use crate::locale::server::ATTACHMENT_BASE64_FAILED;
use crate::locale::server::ATTACHMENT_MARK;
use crate::locale::server::ATTACHMENT_OVER_LIMIT;
use crate::locale::server::ATTACHMENT_UNSUPPORTED_TYPE;
use crate::server::session::turn_attachment_base64::encode_base64;

const ISSUE_JOIN: &str = "; ";

/// 첨부 요청 항목 원문 한 칸. 모양은 `{name, media_type, data(base64)}`.
#[derive(Debug, Clone, Deserialize)]
pub struct AttachmentBody {
    /// 첨부 파일 이름. 표시 재료로만 씀.
    pub name: String,

    /// 클라이언트가 보낸 매체 이름. 서버는 매직바이트로 판별한 값만 씀.
    pub media_type: String,

    /// base64로 인코딩한 이미지 바이트.
    pub data: String,
}

/// 디코딩·검증이 끝난 첨부 하나.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecodedAttachment {
    /// 매직바이트로 판별한 이미지 매체 이름.
    pub media_type: &'static str,

    /// 디코딩한 이미지 바이트.
    pub bytes: Vec<u8>,
}

impl DecodedAttachment {
    /// 판별 매체와 이미지 바이트로 첨부를 만듦.
    #[must_use]
    pub const fn new(media_type: &'static str, bytes: Vec<u8>) -> Self {
        Self { media_type, bytes }
    }

    /// OpenAI 호환 요청이 받는 `data:` 첨부 문자열.
    #[must_use]
    pub fn data_url(&self) -> String {
        format!(
            "data:{};base64,{}",
            self.media_type,
            encode_base64(&self.bytes)
        )
    }
}

/// 첨부가 미첨부가 된 이유.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AttachmentIssue {
    /// base64로 디코딩하지 못함.
    Undecodable,

    /// png·jpeg·gif·webp가 아님.
    Unsupported,

    /// 이미지 상한을 넘김.
    OverLimit,
}

impl std::fmt::Display for AttachmentIssue {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let text = match self {
            Self::Undecodable => ATTACHMENT_BASE64_FAILED,
            Self::Unsupported => ATTACHMENT_UNSUPPORTED_TYPE,
            Self::OverLimit => ATTACHMENT_OVER_LIMIT,
        };
        write!(f, "{text}")
    }
}

/// 표준 오류 구현. 문구는 로케일 상수만 씀.
impl std::error::Error for AttachmentIssue {}

/// 첨부를 나눈 결과. 통과 첨부와 미첨부 문제를 함께 담음.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AttachmentOutcome {
    /// 상한까지 통과한 이미지 첨부.
    pub accepted: Vec<DecodedAttachment>,

    /// 첨부 한 장이 미첨부가 된 이유 목록.
    pub issues: Vec<AttachmentIssue>,
}

impl AttachmentOutcome {
    /// 미첨부 사유를 합친 안내 문구. 사유가 없으면 없음.
    #[must_use]
    pub fn notice(&self) -> Option<String> {
        let joined = self
            .issues
            .iter()
            .map(AttachmentIssue::to_string)
            .collect::<Vec<String>>()
            .join(ISSUE_JOIN);
        (!joined.is_empty()).then(|| format!("{ATTACHMENT_MARK} {joined}"))
    }
}
