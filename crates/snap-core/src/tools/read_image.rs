//! `read_file` 이미지 매직 바이트 판별과 멀티모달 이미지 블록 조립.

use std::path::Path;

use serde_json::json;

use crate::consts::read::IMAGE_MAX_BYTES;
use crate::locale::file::FILE_IMAGE_OVER_LIMIT;
use crate::server::session::turn_attachment_base64::encode_base64;
use crate::server::session::turn_attachment_media::media_type_of;
use crate::tools::ToolOutcome;
use crate::tools::success;

/// 파일 앞 바이트로 이미지 형식을 판별해 5MiB 이하는 멀티모달 블록으로 반환.
/// 이미지가 아니면 `None`을 돌려 일반 텍스트 읽기 경로로 넘김.
pub(crate) fn try_read_image(path: &Path) -> Option<ToolOutcome> {
    let bytes = std::fs::read(path).ok()?;
    let mime = media_type_of(&bytes)?;
    if bytes.len() > IMAGE_MAX_BYTES {
        return Some(success(format!(
            "{FILE_IMAGE_OVER_LIMIT} ({} bytes, {mime})",
            bytes.len()
        )));
    }
    let encoded = encode_base64(&bytes);
    let block = json!({
        "type": "image_url",
        "image_url": {
            "url": format!("data:{mime};base64,{encoded}")
        }
    });
    Some(success(block.to_string()))
}
