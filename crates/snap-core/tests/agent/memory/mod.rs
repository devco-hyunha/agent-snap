//! 메모리 계층 시험 묶음. 상시 층·나이 표기·상한·색인 매번·본문 온디맨드·경로를 책임별 파일로 나눔.
#![allow(dead_code)]

pub(crate) mod body_load;
pub(crate) mod index_load;
pub(crate) mod paths;
pub(crate) mod standing_line;
pub(crate) mod topic_age;
