//! 목록·검색 시험 묶음. 목록·패턴·검색 상한을 책임별 폴더·파일로 나눔.
#![allow(dead_code)]

#[path = "../common/approver.rs"]
mod approver;
#[path = "../common/materials.rs"]
mod shared;

mod glob;
mod grep;
mod list;
mod materials;
