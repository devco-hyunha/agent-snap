//! 파일 내용 읽기. 표시 상한까지만 읽고 초과분은 잘라냄.
//! 잘라냈다는 사실을 호출부가 알 수 있도록 함께 반환함.

use std::fs::File;
use std::io::Read;
use std::path::Path;

use crate::consts::server::FILES_CONTENT_LIMIT_BYTES;

/// 파일 내용과 잘라냄 여부.
pub struct FileContents {
    /// 잘라낸 뒤의 텍스트 내용.
    pub text: String,

    /// 상한을 넘겨 잘라냈는지.
    pub truncated: bool,
}

/// 파일 내용을 상한까지 읽음. 초과 판정을 위해 상한 + 1바이트까지 읽고 초과분을 버림.
pub fn read_capped(path: &Path) -> Option<FileContents> {
    let mut file = File::open(path).ok()?;
    let mut buffer = vec![0u8; FILES_CONTENT_LIMIT_BYTES + 1];
    let read = fill_buffer(&mut file, &mut buffer)?;
    let truncated = read > FILES_CONTENT_LIMIT_BYTES;
    let kept = if truncated {
        &buffer[..FILES_CONTENT_LIMIT_BYTES]
    } else {
        &buffer[..read]
    };
    Some(FileContents {
        text: cut_at_char_boundary(kept),
        truncated,
    })
}

/// 버퍼가 가득 차거나 파일 끝날 때까지 채움. 읽은 바이트 수를 반환.
fn fill_buffer(file: &mut File, buffer: &mut [u8]) -> Option<usize> {
    let mut total = 0;
    while total < buffer.len() {
        match file.read(&mut buffer[total..]) {
            Ok(0) | Err(_) => break,
            Ok(read) => total += read,
        }
    }
    Some(total)
}

/// 바이트 끝에서 유효한 UTF-8 문자 경계까지 잘라 텍스트로 바꿈.
fn cut_at_char_boundary(bytes: &[u8]) -> String {
    let mut end = bytes.len();
    while end > 0 && end < bytes.len() && !is_char_start(bytes, end) {
        end -= 1;
    }
    String::from_utf8_lossy(&bytes[..end]).into_owned()
}

/// 인덱스가 UTF-8 문자의 시작 바이트인지 확인.
fn is_char_start(bytes: &[u8], index: usize) -> bool {
    bytes[index] & 0b1100_0000 != 0b1000_0000
}
