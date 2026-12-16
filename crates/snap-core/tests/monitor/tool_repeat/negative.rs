//! 도구 호출 반복 감시 음성 시험. 다른 인자·다른 도구 미감지와 끊김 리셋을 확인한다.

use super::materials::monitor;
use super::materials::step_hit;
use serde_json::json;

/// 다른 인자 호출은 감지하지 않는다(임계값까지 이어도).
#[test]
fn passes_different_arguments() {
    let mut monitor = monitor();
    assert_eq!(
        step_hit(&mut monitor, "read_file", json!({"path": "a.txt"})),
        None
    );
    assert_eq!(
        step_hit(&mut monitor, "read_file", json!({"path": "b.txt"})),
        None
    );
    assert_eq!(
        step_hit(&mut monitor, "read_file", json!({"path": "c.txt"})),
        None
    );
}

/// 다른 도구 호출은 인자가 같아도 감지하지 않는다.
#[test]
fn passes_different_tool_name() {
    let mut monitor = monitor();
    assert_eq!(step_hit(&mut monitor, "read_file", json!({})), None);
    assert_eq!(step_hit(&mut monitor, "write_file", json!({})), None);
    assert_eq!(step_hit(&mut monitor, "search", json!({})), None);
}

/// 다른 호출이 끼면 연쇄가 끊겨 다시 세므로 임계값 전에 감지하지 않는다.
#[test]
fn resets_streak_on_break() {
    let mut monitor = monitor();
    let value = json!({"path": "a.txt"});
    step_hit(&mut monitor, "read_file", value.clone());
    step_hit(&mut monitor, "read_file", value.clone());
    // 다른 호출이 끼어 연쇄가 끊긴 뒤, 이어진 호출은 다시 1부터 센다.
    assert_eq!(
        step_hit(&mut monitor, "read_file", json!({"path": "z.txt"})),
        None
    );
    assert_eq!(step_hit(&mut monitor, "read_file", value.clone()), None);
    assert_eq!(step_hit(&mut monitor, "read_file", value.clone()), None);
    assert!(
        step_hit(&mut monitor, "read_file", value).is_some(),
        "리셋 뒤 3연속에서 다시 감지"
    );
}

/// 빈 인자 객체도 정규화 후 같은 호출이면 이어 세므로 리셋 규칙만 맞으면 된다.
#[test]
fn passes_below_threshold_only() {
    let mut monitor = monitor();
    let value = json!({"n": 1});
    // 임계값(3) 미만인 2회까지는 감지 없음.
    assert_eq!(step_hit(&mut monitor, "run", value.clone()), None);
    assert_eq!(step_hit(&mut monitor, "run", value), None);
}
