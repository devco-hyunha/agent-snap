//! 예시 파일 시험. 키 칸과 키 값이 없는 자리표시자 유지.
use crate::example_file;

#[test]
fn example_file_keeps_placeholders_only() {
    let text = std::fs::read_to_string(example_file()).expect("test reads example file");

    // 실제 키 칸·키 값 없이 안내 주석의 칸 이름만 유지.
    let has_key_field = text.contains(r#""api_key"#);
    let has_real_key = text.contains("sk-");
    assert!(!has_key_field, "example file has no key fields");
    assert!(!has_real_key, "example file has no key value");
}
