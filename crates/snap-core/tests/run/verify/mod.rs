//! 검증 명령 실행 시험 묶음. 성공·실패·거부 경로를 책임별 파일로 나눔.
#![allow(dead_code)] // 경로나열 재료 중 일부만 쓰는 트리가 있어 허용

mod commands;
mod reject;
mod result;
mod shared_rule;
