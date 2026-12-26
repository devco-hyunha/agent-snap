//! 서버 첨부 창구 시험. 본문 해석, base64·매직바이트·상한 검증, 이미지 블록 조립,
//! 미첨부 안내 조립, 본문 `content` 배열 반영까지 한 파일에서 본다.

use snap_core::agent::RecordedMessage;
use snap_core::agent::Role;
use snap_core::config::types::Sampling;
use snap_core::consts::read::IMAGE_MAX_BYTES;
use snap_core::consts::read::MAGIC_GIF;
use snap_core::consts::read::MAGIC_JPEG;
use snap_core::consts::read::MAGIC_PNG;
use snap_core::consts::read::MAGIC_RIFF;
use snap_core::consts::read::MAGIC_WEBP;
use snap_core::llm::ChatMessage;
use snap_core::llm::ChatRequest;
use snap_core::llm::EndpointKind;
use snap_core::llm::build_body;
use snap_core::server::session::turn_attachment::decode_base64;
use snap_core::server::session::turn_attachment::encode_base64;
use snap_core::server::session::turn_attachment::image_blocks;
use snap_core::server::session::turn_attachment::media_type_of;
use snap_core::server::session::turn_attachment::split_attachments;
use snap_core::server::session::turn_attachment_types::AttachmentBody;
use snap_core::server::session::turn_attachment_types::AttachmentIssue;
use snap_core::server::session::turn_attachment_types::DecodedAttachment;
use snap_core::server::session::turn_body::parse_turn_body;
use snap_core::server::session::turn_run::with_attachment_notice;

/// png 매직 바이트를 살린 짧은 이미지 원문.
const PNG_1PX: &str = "iVBORw0KGgoAAAANSUhEUgAAAA==";

/// 시험용 첨부 항목 만들기.
fn item(data: &str) -> AttachmentBody {
    AttachmentBody {
        name: "shot.png".to_owned(),
        media_type: "image/png".to_owned(),
        data: data.to_owned(),
    }
}

/// 상한을 넘는 png 첨부 원문.
fn over_limit_item() -> AttachmentBody {
    let mut bytes = MAGIC_PNG.to_vec();
    bytes.resize(IMAGE_MAX_BYTES + 1, 0);
    item(&encode_base64(&bytes))
}

/// 첨부가 있는 채팅 요청 골격. 메시지 하나만 채움.
fn chat_request_of(message: &ChatMessage) -> ChatRequest {
    ChatRequest {
        model_id: "m1".to_owned(),
        messages: vec![message.clone()],
        tools: Vec::new(),
        sampling: Sampling {
            temperature: None,
            top_p: None,
            max_tokens: None,
        },
        reasoning: None,
        extra: None,
    }
}

/// png 첨부가 통과하고 이미지 블록 한 개가 붙음.
#[test]
fn split_accepts_png_and_blocks_it() {
    let outcome = split_attachments(&[item(PNG_1PX)]);

    assert_eq!(outcome.accepted.len(), 1, "png passes checks");
    assert!(outcome.issues.is_empty(), "no issue expected");
    assert_eq!(outcome.accepted[0].media_type, "image/png");

    let blocks = image_blocks(&outcome.accepted).expect("one block");
    let block = &blocks[0];
    assert_eq!(block["type"], "image_url", "block type is image_url");
    let url = block["image_url"]["url"].as_str().expect("url present");
    assert!(
        url.starts_with("data:image/png;base64,") && url.ends_with(PNG_1PX),
        "data url carries the media type and base64 value"
    );
}

/// base64 실패·미지원 형식·상한 초과 순서대로 문제를 남김. 입력 순서를 지킴.
#[test]
fn split_records_issues_in_input_order() {
    let items = [
        item("not base64!!"),
        item(&encode_base64(b"plain text")),
        over_limit_item(),
    ];
    let outcome = split_attachments(&items);

    assert!(outcome.accepted.is_empty(), "nothing accepted");
    assert_eq!(
        outcome.issues,
        vec![
            AttachmentIssue::Undecodable,
            AttachmentIssue::Unsupported,
            AttachmentIssue::OverLimit,
        ],
        "issues follow the input order"
    );
    let notice = outcome.notice().expect("notice present");
    assert!(
        notice.starts_with("[첨부]"),
        "notice starts with the locale mark"
    );
}

/// 미첨부 사유가 없으면 안내도 없음.
#[test]
fn notice_is_none_without_issues() {
    let outcome = split_attachments(&[]);

    assert!(outcome.notice().is_none(), "no notice for empty input");
    assert!(image_blocks(&outcome.accepted).is_none(), "no blocks");
}

/// 첨부 안내를 과제 끝에 붙이고, 안내가 없으면 원문을 그대로 둠.
#[test]
fn notice_appends_after_task() {
    let outcome = split_attachments(&[item("not base64!!")]);
    let joined = with_attachment_notice("과제", &outcome.notice());

    assert!(joined.starts_with("과제\n"), "task stays first");
    assert!(joined.contains("base64"), "notice text follows the task");
    assert_eq!(
        with_attachment_notice("과제", &None),
        "과제",
        "no notice keeps the task"
    );
}

/// base64 왕복: 인코딩한 값을 다시 디코딩하면 원본과 같음.
#[test]
fn base64_round_trip() {
    let bytes = [0u8, 1, 254, 255, 127, 8, 0];
    let encoded = encode_base64(&bytes);
    let decoded = decode_base64(&encoded).expect("round trip decodes");

    assert_eq!(decoded, bytes.to_vec(), "decoded bytes match the source");
}

/// `data:` 접두 첨부는 값 부분만 디코딩함.
#[test]
fn decode_accepts_data_url_prefix() {
    let from_value =
        decode_base64(&format!("data:image/png;base64,{PNG_1PX}")).expect("value part");

    assert_eq!(
        from_value,
        decode_base64(PNG_1PX).expect("bare value decodes"),
        "prefixed and bare values decode the same"
    );
}

/// 매직 시그니처 4형식만 판별함. webp는 RIFF·WEBP를 함께 봄.
#[test]
fn media_type_follows_magic_bytes() {
    assert_eq!(media_type_of(&MAGIC_PNG), Some("image/png"));
    assert_eq!(media_type_of(&MAGIC_JPEG), Some("image/jpeg"));
    assert_eq!(media_type_of(&MAGIC_GIF), Some("image/gif"));

    // webp 레이아웃: RIFF(4)+크기(4)+WEBP(12번째 자리부터).
    let mut webp = MAGIC_RIFF.to_vec();
    webp.extend_from_slice(b"24 0");
    webp.extend_from_slice(&MAGIC_WEBP);
    assert_eq!(media_type_of(&webp), Some("image/webp"));
    assert_eq!(media_type_of(b"RIFFshort"), None, "short RIFF is not webp");
    assert_eq!(media_type_of(b"pdf"), None, "unknown head is not an image");
}

/// 첨부 목록이 본문 해석에 그대로 읽고, 없으면 빈 목록.
#[test]
fn turn_body_reads_attachments() {
    let json = format!(
        "{{\"prompt\":\"과제\",\"attachments\":[{{\"name\":\"a.png\",\"media_type\":\"image/png\",\"data\":\"{PNG_1PX}\"}}]}}",
    );
    let body = parse_turn_body(&json).expect("body with attachments parses");

    assert_eq!(body.attachments.len(), 1, "one attachment read");
    assert_eq!(body.attachments[0].name, "a.png");

    let plain = parse_turn_body(r#"{"prompt":"과제"}"#).expect("body without attachments parses");
    assert!(
        plain.attachments.is_empty(),
        "missing field reads as empty list"
    );
}

/// 첨부가 있는 사용자 메시지는 본문 `content`가 배열이고 글자 항목 뒤에 이미지 항목이 옴.
#[test]
fn body_content_array_carries_text_then_image() {
    let outcome = split_attachments(&[item(PNG_1PX)]);
    let blocks = image_blocks(&outcome.accepted).expect("blocks");
    let record = RecordedMessage::with_attachments(
        Role::User,
        "과제",
        Some(serde_json::Value::Array(blocks)),
    );
    let chat = chat_request_of(&record.chat_message());
    let body = build_body(&chat, EndpointKind::Openai);

    let content = body["messages"][0]["content"]
        .as_array()
        .expect("content becomes an array");
    assert_eq!(content.len(), 2, "text part then image part");
    assert_eq!(content[0]["type"], "text", "first part is text");
    assert_eq!(content[0]["text"], "과제", "text keeps the task");
    assert_eq!(content[1]["type"], "image_url", "second part is image_url");
}

/// 첨부가 없으면 본문 `content`는 지금까지처럼 글자 하나.
#[test]
fn body_content_stays_string_without_attachments() {
    let record = RecordedMessage::new(Role::User, "과제", &[]);
    let chat = chat_request_of(&record.chat_message());
    let body = build_body(&chat, EndpointKind::Openai);

    assert_eq!(
        body["messages"][0]["content"], "과제",
        "plain message keeps a string content"
    );
}

/// 기록 메시지→채팅 메시지 옮기기에서 첨부가 그대로 감.
#[test]
fn chat_message_carries_attachments() {
    let outcome = split_attachments(&[item(PNG_1PX)]);
    let blocks = serde_json::Value::Array(image_blocks(&outcome.accepted).expect("blocks"));
    let record = RecordedMessage::with_attachments(Role::User, "과제", Some(blocks));
    let chat = record.chat_message();

    let carried = chat.attachments.expect("attachments carried over");
    assert_eq!(carried.as_array().expect("array").len(), 1);
    assert!(
        RecordedMessage::new(Role::User, "과제", &[])
            .chat_message()
            .attachments
            .is_none(),
        "no attachment stays none"
    );
}

/// 통과 첨부만 이미지 블록으로 조립함.
#[test]
fn accepted_only_builds_blocks() {
    let outcome = split_attachments(&[item(PNG_1PX), item("not base64!!")]);

    assert_eq!(outcome.accepted.len(), 1, "only the png passes");
    assert_eq!(outcome.issues, vec![AttachmentIssue::Undecodable]);
}

/// `DecodedAttachment` 조립 확인용. 통과 첨부의 data url 모양.
#[test]
fn decoded_attachment_builds_data_url() {
    let attachment = DecodedAttachment::new("image/gif", MAGIC_GIF.to_vec());

    assert_eq!(
        attachment.data_url(),
        format!("data:image/gif;base64,{}", encode_base64(&MAGIC_GIF)),
        "data url pairs the media type with the encoded bytes"
    );
}

/// 첨부 칸 기본값은 없음.
#[test]
fn chat_message_builder_has_no_attachments() {
    assert!(ChatMessage::new("user", "과제").attachments.is_none());
}
