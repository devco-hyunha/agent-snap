//! 규칙 저장 전 비밀 조각 검사. 결정 30: 비밀 조각이 있으면 저장을 거부함.
//! 검사는 세 가지 기준: (1) 글자 16 이상 + 숫자와 영문이 섞인 덩어리, (2) `sk-` 계열 키 접두,
//! (3) 비밀번호를 넣는 명령 표현(`Bearer`·`PGPASSWORD=`·`sshpass -p` 계열).

/// 비밀 조각이 하나라도 있는지 확인. 있으면 참.
pub fn has_secret_fragment(text: &str) -> bool {
    secret_prefix_hit(text) || secret_bearer_hit(text) || secret_long_token(text)
}

/// `sk-` 계열 접두, `PGPASSWORD`(대소문자 가림), `sshpass -p`(대소문자 가림) 확인.
fn secret_prefix_hit(text: &str) -> bool {
    const PREFIXES: [&str; 3] = ["sk-", "pgpassword", "sshpass -p"];
    let lowered = text.to_lowercase();
    PREFIXES.iter().any(|prefix| lowered.contains(prefix))
}

/// `Bearer ` 뒤 토큰 확인. 대소문자 가림.
fn secret_bearer_hit(text: &str) -> bool {
    text.to_lowercase().contains("bearer ")
}

/// 글자 16 이상에 숫자와 영문자가 섞인 덩어리가 하나라도 있는지 확인.
/// 구분 문자(공백·마침표·슬래시 등)에서 덩어리를 자르고 각각 판정한다.
fn secret_long_token(text: &str) -> bool {
    text.split(SEPARATORS).any(is_long_mixed_token)
}

/// 글자 16 이상 + 숫자 1개 이상 + 영문자 1개 이상이면 참.
fn is_long_mixed_token(chunk: &str) -> bool {
    let chars: Vec<char> = chunk.chars().collect();
    if chars.len() < 16 {
        return false;
    }
    let has_digit = chars.iter().any(|c| c.is_ascii_digit());
    let has_alpha = chars.iter().any(|c| c.is_ascii_alphabetic());
    has_digit && has_alpha
}

/// 덩어리를 자르는 구분 문자.
const SEPARATORS: [char; 9] = [' ', '\t', '.', ',', '/', ';', ':', '}', '"'];
