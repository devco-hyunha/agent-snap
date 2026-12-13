//! 환경 변수 창구 자식 프로세스. `auth_child` 실행 파일로 토큰을 읽어 출력.
//! 토큰 없음은 `missing`, 빈 값은 `empty`로 밝힘. 값 자체는 출력하지 않음.
use std::path::Path;

/// 자식 프로세스 진입. 인자 1개로 설정 폴더를 받아 토큰을 읽고 한 줄로 출력.
/// 폴더 인자가 없으면 아무 일도 하지 않고 성공으로 끝냄(cargo test가 인자 없이 이 대상을 실행하기 때문).
fn main() {
    let Some(dir) = std::env::args().nth(1) else {
        // 인자 없음: 검증 대상이 아니다. 성공으로 끝낸다.
        return;
    };
    let got = snap_core::server::auth::read_auth_token(Path::new(&dir));
    match got {
        Ok(token) => println!("{}", token.expose()),
        Err(snap_core::server::auth::AuthCredentialError::Missing) => println!("missing"),
        Err(snap_core::server::auth::AuthCredentialError::Empty) => println!("empty"),
        Err(_) => println!("other-error"),
    }
}
