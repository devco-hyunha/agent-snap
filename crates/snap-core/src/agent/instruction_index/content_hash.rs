//! 내용 해시. 파일 바이트를 읽어 64비트 해시를 만듦.
//! 계산 방식은 체크포인트 경로 해시(`config/checkpoint_paths::hash_path`)와 같은
//! 손 계산 관례를 따른다(새 해시 의존을 더하지 않음, 같은 입력이면 같은 값).

use std::path::Path;

/// 파일 내용을 읽어 내용 해시를 만듦. 읽기 실패는 `None`.
#[must_use]
pub fn content_hash(path: &Path) -> Option<u64> {
    let bytes = std::fs::read(path).ok()?;
    Some(hash_bytes(&bytes))
}

/// 바이트 슬라이스의 64비트 해시(FNV-1a). 경로 해시와 같은 상수를 씀.
#[must_use]
pub fn hash_bytes(bytes: &[u8]) -> u64 {
    const OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
    const PRIME: u64 = 0x0000_0100_0000_01b3;
    let mut hash = OFFSET;
    for byte in bytes {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(PRIME);
    }
    hash
}
