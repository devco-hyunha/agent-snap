//! 웹 본문 판정. 콘텐츠 타입 확인과 바이트 상한 초과 판정만 맡음.

/// 콘텐츠 타입이 텍스트로 다룰 수 있는 응답인지 확인함.
///
/// 헤더가 없으면 본문 바이트로 판단함.
pub(super) fn is_text_response(content_type: Option<&str>, bytes: &[u8]) -> bool {
    let Some(head) = text_head(content_type) else {
        return looks_text(bytes);
    };
    if head.starts_with("text/")
        || head == "application/json"
        || head == "application/xml"
        || head.ends_with("+json")
        || head.ends_with("+xml")
    {
        return true;
    }
    // 이미지·동영상·이진 계열 접두는 거부. 그 외 형식은 바이트로 확인.
    if head.starts_with("image/")
        || head.starts_with("video/")
        || head.starts_with("audio/")
        || head == "application/octet-stream"
    {
        return false;
    }
    looks_text(bytes)
}

/// 콘텐츠 타입에서 세미콜론 앞 형식 이름만 꺼냄. 빈 값은 없음.
fn text_head(content_type: Option<&str>) -> Option<String> {
    let head = content_type?
        .split(';')
        .next()
        .unwrap_or_default()
        .trim()
        .to_ascii_lowercase();
    (!head.is_empty()).then_some(head)
}

/// 본문 바이트가 텍스트로 볼 수 있는지 확인함. 처음 1,024바이트에 0이 있으면 이진으로 봄.
fn looks_text(bytes: &[u8]) -> bool {
    !bytes.iter().take(1024).any(|byte| *byte == 0u8)
}
