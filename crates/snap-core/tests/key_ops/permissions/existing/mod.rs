//! 기존 자격 파일 권한 보존 시험. OS별 파일로 나눔.

#[cfg(all(unix, not(windows)))]
mod unix;
#[cfg(windows)]
mod windows;
