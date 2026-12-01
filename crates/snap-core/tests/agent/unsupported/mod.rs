//! 미지원 감지 시험 골격 선언. 상태 코드 판별과 루프 정지 책임을 파일로 나눔.
//! `tests/agent/main.rs`의 `mod unsupported;`가 아래 파일까지 함께 컴파일.

mod status;
mod stop;
