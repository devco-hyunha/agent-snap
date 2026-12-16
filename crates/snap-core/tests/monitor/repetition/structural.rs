//! 글자 반복 감시 구조적 반복 시험. 코드·JSON 구조 반복을 자체 감지로 확인한다.

use super::materials::first_hit;
use super::materials::monitor;

/// 코드 안의 같은 식 반복이면 감지한다.
#[test]
fn detects_repeated_code_line() {
    let mut monitor = monitor();
    let text =
        "    self.count += 1;\n    self.count += 1;\n    self.count += 1;\n    self.count += 1;\n";
    let hit = first_hit(&mut monitor, text);
    assert!(hit.is_some(), "같은 코드 줄 4연속은 감지해야 함");
}

/// JSON 구조가 반복되면 감지한다.
#[test]
fn detects_repeated_json_block() {
    let mut monitor = monitor();
    let block = "{\"key\": \"value\"}";
    let text = format!("{block}{block}{block}{block}");
    let hit = first_hit(&mut monitor, &text);
    assert!(hit.is_some(), "같은 JSON 조각 4연속은 감지해야 함");
}

/// 구조가 조금씩 달라지는 반복은 감지하지 않는다.
#[test]
fn passes_diverse_structures() {
    let mut monitor = monitor();
    let text = "{\n  \"name\": \"first\",\n  \"path\": \"a.txt\",\n  \"count\": 3,\n}\n";
    assert_eq!(
        first_hit(&mut monitor, text),
        None,
        "서로 다른 구조는 감지 없음"
    );
}
