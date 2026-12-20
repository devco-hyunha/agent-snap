//! 표준 입력 한 줄 읽기. 입력 순환과 슬래시 처리가 같은 손을 씀.

/// 표준 입력 한 줄을 읽음. 개행은 떼고 보내고, 스트림 끝이면 없음.
pub fn read_line() -> Option<String> {
    let mut line = String::new();
    match std::io::stdin().read_line(&mut line) {
        Ok(0) | Err(_) => None,
        Ok(_) => Some(line.trim_end_matches(['\r', '\n']).to_owned()),
    }
}
