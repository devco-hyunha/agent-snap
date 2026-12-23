//! 중간 지시 과제 문장 만들기(`join_queued`) 단위 시험. 이어 붙임·순서·빈 큐 확인.

use snap_core::server::session::queued_prompt::join_queued;

/// 큐가 비어 있으면 원본 과제가 그대로 감.
#[test]
fn empty_queue_keeps_the_original_prompt() {
    let task = join_queued("첫 과제", &[]);

    assert_eq!(task, "첫 과제", "빈 큐는 원본 그대로");
}

/// 쌓인 지시가 있으면 표시 문구와 함께 앞부터 붙고 원본이 끝에 감.
#[test]
fn queued_messages_go_before_the_prompt() {
    let queued = vec!["지시 가".to_owned(), "지시 나".to_owned()];

    let task = join_queued("둘째 과제", &queued);

    assert!(task.contains("중간 지시"), "표시 문구가 들어감: {task}");
    assert!(task.contains("둘째 과제"), "원본 과제도 들어감: {task}");
    let first_at = task.find("지시 가").expect("first message present");
    let second_at = task.find("지시 나").expect("second message present");
    let prompt_at = task.find("둘째 과제").expect("original prompt present");
    assert!(
        first_at < second_at && second_at < prompt_at,
        "지시가 순서대로 과제 앞에 붙음: {task}"
    );
}

/// 한 건만 있어도 같은 모양으로 붙음.
#[test]
fn single_message_joins_the_same_way() {
    let queued = vec!["중간 지시".to_owned()];

    let task = join_queued("과제", &queued);

    assert!(task.contains("중간 지시"), "지시가 실림");
    assert!(task.contains("과제"), "과제도 실림");
}
