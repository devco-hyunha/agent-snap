//! 도구 호출 반복 감시 양성 시험. 같은 도구·같은 인자 연속에서 감지를 확인한다.

use super::materials::monitor;
use super::materials::step_hit;
use serde_json::json;

/// 같은 도구·같은 인자가 임계값까지 이어지면 감지한다.
#[test]
fn detects_same_call_run() {
    let mut monitor = monitor();
    let value = json!({"path": "a.txt"});
    assert_eq!(
        step_hit(&mut monitor, "read_file", json!({"path": "b.txt"})),
        None
    );
    assert_eq!(step_hit(&mut monitor, "read_file", value.clone()), None);
    assert_eq!(step_hit(&mut monitor, "read_file", value.clone()), None);
    let hit = step_hit(&mut monitor, "read_file", value);
    let (name, arguments, repeats, streak_step) = hit.expect("3연속은 감지해야 함");
    assert_eq!(name, "read_file");
    assert_eq!(arguments, r#"{"path":"a.txt"}"#);
    assert_eq!(repeats, 3);
    assert_eq!(streak_step, 1, "2번째 스텝부터 이어진 연쇄");
}

/// 인자 키 순서가 달라도 같은 호출이면 감지한다(정규화 효과).
#[test]
fn detects_key_reordered_call() {
    let mut monitor = monitor();
    assert_eq!(
        step_hit(&mut monitor, "run", json!({"cmd": "ls", "dir": "."})),
        None
    );
    assert_eq!(
        step_hit(&mut monitor, "run", json!({"dir": ".", "cmd": "ls"})),
        None
    );
    let hit = step_hit(&mut monitor, "run", json!({"cmd": "ls", "dir": "."}));
    assert!(hit.is_some(), "키 순서가 달라도 정규화 후 같은 호출");
    let (_, _, _, streak_step) = hit.expect("감지함");
    assert_eq!(streak_step, 0, "첫 스텝부터 이어진 연쇄");
}

/// 연쇄가 더 이어지면 반복 횟수가 커진 감지를 돌려준다.
#[test]
fn reports_growing_repeat_count() {
    let mut monitor = monitor();
    let value = json!({"text": "again"});
    step_hit(&mut monitor, "echo", value.clone());
    step_hit(&mut monitor, "echo", value.clone());
    let (_, _, repeats, _) = step_hit(&mut monitor, "echo", value.clone()).expect("3번째는 감지");
    assert_eq!(repeats, 3);
    let (_, _, repeats, _) = step_hit(&mut monitor, "echo", value).expect("4번째도 감지");
    assert_eq!(repeats, 4);
}
