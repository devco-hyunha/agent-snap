//! 턴 요청 첨부 검증·이미지 블록 조립 창구.

use serde_json::Map;
use serde_json::Value;

use crate::consts::read::IMAGE_MAX_BYTES;
pub use crate::server::session::turn_attachment_base64::decode_base64;
pub use crate::server::session::turn_attachment_base64::encode_base64;
pub use crate::server::session::turn_attachment_media::media_type_of;
use crate::server::session::turn_attachment_types::AttachmentBody;
use crate::server::session::turn_attachment_types::AttachmentIssue;
use crate::server::session::turn_attachment_types::AttachmentOutcome;
use crate::server::session::turn_attachment_types::DecodedAttachment;

const BLOCK_TYPE_KEY: &str = "type";
const BLOCK_TYPE_IMAGE: &str = "image_url";
const BLOCK_IMAGE_KEY: &str = "image_url";
const BLOCK_URL_KEY: &str = "url";

/// 첨부 원문 목록을 통과 첨부와 미첨부 문제로 나눔. 입력 순서를 지킴.
#[must_use]
pub fn split_attachments(items: &[AttachmentBody]) -> AttachmentOutcome {
    let mut accepted = Vec::new();
    let mut issues = Vec::new();
    for item in items {
        let Some(bytes) = decode_base64(&item.data) else {
            issues.push(AttachmentIssue::Undecodable);
            continue;
        };
        let Some(media_type) = media_type_of(&bytes) else {
            issues.push(AttachmentIssue::Unsupported);
            continue;
        };
        if bytes.len() > IMAGE_MAX_BYTES {
            issues.push(AttachmentIssue::OverLimit);
            continue;
        }
        accepted.push(DecodedAttachment::new(media_type, bytes));
    }
    AttachmentOutcome { accepted, issues }
}

/// 통과 첨부를 `content` 배열에 얹는 이미지 블록으로 조립함. 첨부가 없으면 없음.
#[must_use]
pub fn image_blocks(accepted: &[DecodedAttachment]) -> Option<Vec<Value>> {
    if accepted.is_empty() {
        return None;
    }
    let blocks = accepted
        .iter()
        .map(|attachment| {
            let mut image = Map::new();
            image.insert(
                BLOCK_URL_KEY.to_owned(),
                Value::String(attachment.data_url()),
            );
            let mut block = Map::new();
            block.insert(
                BLOCK_TYPE_KEY.to_owned(),
                Value::String(BLOCK_TYPE_IMAGE.to_owned()),
            );
            block.insert(BLOCK_IMAGE_KEY.to_owned(), Value::Object(image));
            Value::Object(block)
        })
        .collect();
    Some(blocks)
}
