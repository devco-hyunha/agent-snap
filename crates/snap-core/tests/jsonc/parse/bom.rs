//! 공용 JSONC 해석기 BOM 시험. 첫 글자 BOM 거름과 깨진 텍스트 거부.
use snap_core::jsonc::parse_jsonc;

const BOM: char = '\u{FEFF}';

#[test]
fn parses_text_with_bom() {
    let text = format!("{BOM}{{ \"api_keys\": {{ \"primary\": \"primary-value\" }} }}");

    let value = parse_jsonc(&text).expect("test builds bom-prefixed jsonc");

    let keys = value.get("api_keys").expect("test reads api_keys");
    assert_eq!(keys["primary"].as_str(), Some("primary-value"));
}

#[test]
fn parses_text_without_bom() {
    let text = "{ \"api_keys\": { \"primary\": \"primary-value\" } }";

    let value = parse_jsonc(text).expect("test builds plain jsonc");

    let keys = value.get("api_keys").expect("test reads api_keys");
    assert_eq!(keys["primary"].as_str(), Some("primary-value"));
}

#[test]
fn rejects_broken_text_with_bom() {
    let text = format!("{BOM}{{ \"api_keys\": }}");

    let result = parse_jsonc(&text);

    assert!(result.is_err(), "broken text fails even with bom");
}
