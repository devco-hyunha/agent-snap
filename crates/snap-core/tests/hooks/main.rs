//! 훅 시험 묶음. 전·후 실행·승인 게이트·표식 분리·타임아웃·재귀 방지·선언 파싱을 파일로 나눔.
//! 재료는 `tools` 시험 트리의 가짜 도구 재료를 경로나열로 재사용함.
#![allow(dead_code)]

#[path = "../tools/fake_tool.rs"]
mod tools_fake_tool;

mod mark_isolation;
mod materials;
mod parse;
mod post_observations;
mod post_timeout;
mod pre_post;
mod recursion_flag;
mod timeout;
