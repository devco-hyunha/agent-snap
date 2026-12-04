//! 프로세스 트리 종료 시험 묶음. 트리 종료·breakaway·핸들 드롭·구조를 책임별 파일로 나눔.
#![allow(dead_code)]

#[path = "../common/approver.rs"]
mod approver;
#[path = "../common/materials.rs"]
mod shared;

mod commands;
mod materials;

mod breakaway;
mod cancel;
mod drop;
mod structure;
mod tree;
