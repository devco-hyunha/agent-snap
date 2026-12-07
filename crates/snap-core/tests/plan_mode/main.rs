//! 계획 모드 시험 묶음. 도구 거부·통과와 상태 왕복을 책임별 파일로 둔다.
//! 재료는 `tools` 시험 트리의 가짜 도구 재료를 경로나열로 재사용함.
#![allow(dead_code)]

#[path = "../tools/fake_tool.rs"]
mod tools_fake_tool;

mod materials;
mod reject;
mod state_round_trip;
