//! Tauri 코드 생성 진입점. 컨텍스트·권한을 만들고 셸 조립은 `src/setup.rs`가 맡음.

fn main() {
    tauri_build::build()
}
