//! 파일 읽기 상수. 읽기 페이지 상한·기본 구간과 이미지 상한·매직 시그니처를 둠.

/// 읽기 한 번의 줄 상한. OpenCode 페이지 상한(2,000줄)을 채택.
pub const READ_MAX_LINES: usize = 2_000;

/// 읽기 한 번의 바이트 상한. OpenCode 페이지 상한(50KiB)을 채택.
pub const READ_MAX_BYTES: usize = 50 * 1024;

/// `limit`을 생략했을 때 쓰는 기본 줄 수. 페이지 상한과 같음.
pub const READ_DEFAULT_LIMIT: usize = READ_MAX_LINES;

/// 이미지 한 장 바이트 상한. 5MiB를 그대로 쓴다.
pub const IMAGE_MAX_BYTES: usize = 5 * 1024 * 1024;

/// png 매직 시그니처 8바이트.
pub const MAGIC_PNG: [u8; 8] = [0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A];

/// jpeg 매직 시그니처 3바이트.
pub const MAGIC_JPEG: [u8; 3] = [0xFF, 0xD8, 0xFF];

/// gif 매직 시그니처 4바이트. 형식 판별에 쓰는 앞 네 칸만.
pub const MAGIC_GIF: [u8; 4] = [0x47, 0x49, 0x46, 0x38];

/// webp 판별 앞 조각. `RIFF` 뒤 8칸을 건너뛰고 `WEBP`를 함께 본다.
pub const MAGIC_RIFF: [u8; 4] = [0x52, 0x49, 0x46, 0x46];

/// webp 판별 꼬리 조각. 파일 앞 12바이트 자리에 옴.
pub const MAGIC_WEBP: [u8; 4] = [0x57, 0x45, 0x42, 0x50];

/// webp 판별에 필요한 최소 앞바이트 개수.
pub const MAGIC_WEBP_HEAD_LEN: usize = 12;
