//! BM25+MMR 원문 회수 및 `ctx_search`/`ctx_resume` 단위 시험.

use snap_core::context::JournalKind;
use snap_core::context::JournalRow;
use snap_core::context::recall::search_journal;
use snap_core::context::recall::tokenize;

#[test]
fn tokenizer_splits_camel_snake_path_and_hangul_bigrams() {
    let tokens = tokenize("crates/snap_core/TurnRequestBody 설정을 확인");
    assert!(tokens.contains(&"crates".to_owned()));
    assert!(tokens.contains(&"turn".to_owned()));
    assert!(tokens.contains(&"request".to_owned()));
    assert!(tokens.contains(&"body".to_owned()));
    assert!(tokens.contains(&"설정".to_owned()));
    assert!(tokens.contains(&"확인".to_owned()));
}

#[test]
fn bm25_mmr_recalls_relevant_korean_and_code_rows() {
    let rows = vec![
        JournalRow {
            seq: 1,
            turn: 1,
            kind: JournalKind::ToolError,
            key: Some("crates/snap-core/src/llm/client/body.rs".to_owned()),
            resolved: false,
            body: "TurnRequestBody 직렬화 오류 E0382 발생".to_owned(),
        },
        JournalRow {
            seq: 2,
            turn: 2,
            kind: JournalKind::Prompt,
            key: None,
            resolved: false,
            body: "오늘 날씨가 아주 좋습니다".to_owned(),
        },
        JournalRow {
            seq: 3,
            turn: 3,
            kind: JournalKind::Decision,
            key: Some("crates/snap-core/src/llm/client/body.rs".to_owned()),
            resolved: false,
            body: "TurnRequestBody 오류 E0382 수정 완료".to_owned(),
        },
    ];
    let hits = search_journal(&rows, "TurnRequestBody E0382 오류");
    assert!(!hits.is_empty());
    assert!(hits.iter().all(|h| h.row.seq != 2));
}
