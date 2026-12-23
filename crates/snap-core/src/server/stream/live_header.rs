//! 세션 커서(`after`)만 다루는 자리. 재연결 기준 헤더 값을 읽고, 쌓인 이벤트에서 그 이후만 고름.
//! 커서 권위는 `after` 번호 하나로만 둔다(다른 순서 기준을 추가하지 않음).
//! 헤더 문자열 해석만 맡고, 이벤트 고르기는 `live_cursor.rs`가 맡음.

/// `Last-Event-ID` 헤더 값에서 재연결 기준 커서를 읽음.
/// 헤더가 없거나 숫자가 아니면 `None`. `None`이면 쌓인 이벤트를 처음부터 전부 보냄.
/// 커서가 있으면 클라이언트가 이미 그 번호까지 받았다는 뜻이라 그 번호는 다시 보내지 않음.
#[must_use]
pub fn last_event_id(header_value: Option<&str>) -> Option<u64> {
    header_value
        .and_then(|value| value.trim().parse::<u64>().ok())
        .filter(|cursor| *cursor > 0)
}
