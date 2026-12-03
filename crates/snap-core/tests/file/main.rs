//! 파일 도구 시험 묶음. 읽기 / 쓰기 / 편집을 책임별 폴더·파일로 나눔.
#![allow(dead_code)]

#[path = "../common/approver.rs"]
mod approver;
#[path = "../common/materials.rs"]
mod shared;

mod edit;
mod git;
mod materials;
mod read;
mod write;
