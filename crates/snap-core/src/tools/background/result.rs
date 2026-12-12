//! 점검 종료 결과 조립. 종료 코드·마지막 출력·표준 오류를 결과 하나로 합침.
//! 파이프 읽기는 `probe`가 맡고, 이 파일은 합침만 맡음.

/// 종료+완결 판단을 컨텍스트에 넘길 결과 본문으로 만듦.
///
/// 형식: 명령 문자열 + 종료 코드 + 마지막 출력(표준 출력+표준 오류 합본).
pub fn compose(command: &str, exit_code: i32, stdout: &str, stderr: &str) -> String {
    format!("{command}: {exit_code}\n{stdout}{stderr}")
}
