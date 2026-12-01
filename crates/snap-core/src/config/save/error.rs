//! 설정 저장 실패 상태. 경로·엔드포인트 이름만 두고 키·주소·파일 내용은 빼 둠.

use thiserror::Error;

use crate::config::credentials::CredentialsError;
use crate::config::validate::ValidationError;
use crate::jsonc::JsoncError;
use crate::jsonc::SaveError;
use crate::locale::save::CONFIG_SAVE_API_KEYS_NOT_OBJECT;
use crate::locale::save::CONFIG_SAVE_ENDPOINT_NOT_FOUND;
use crate::locale::save::CONFIG_SAVE_ENDPOINTS_NOT_ARRAY;
use crate::locale::save::CONFIG_SAVE_MODEL_NOT_FOUND;
use crate::locale::save::CONFIG_SAVE_MODELS_NOT_ARRAY;
use crate::locale::save::CONFIG_SAVE_READ_FAILED;

/// 설정 저장 실패 상태. 검증 거부는 기존 검증 오류를 그대로 씀.
#[derive(Debug, Error)]
pub enum ConfigSaveError {
    /// 설정 파일 읽기 실패. 경로만 밝힘.
    #[error("{CONFIG_SAVE_READ_FAILED}: {path}")]
    Read {
        /// 읽지 못한 설정 파일 경로.
        path: String,
    },

    /// 편집 결과 해석 문법 오류. 줄 번호만 밝힘.
    #[error(transparent)]
    Jsonc(
        /// JSONC 해석이 낸 오류. 값·줄 내용은 빼 둠.
        #[from]
        Box<JsoncError>,
    ),

    /// 저장 직전 설정 검증 거부. 이름만 포함.
    #[error(transparent)]
    Validation(
        /// `check_config`가 낸 오류. 키·주소는 빼 둠.
        #[from]
        Box<ValidationError>,
    ),

    /// 저장 직전 자격 구조 검사 거부. 경로만 포함.
    #[error(transparent)]
    Credentials(
        /// `api_keys_from_value`가 낸 오류. 키 값은 빼 둠.
        #[from]
        Box<CredentialsError>,
    ),

    /// 원자 저장 실패. 경로만 밝힘.
    #[error(transparent)]
    Save(
        /// 저장 골격이 낸 오류. 경로만 포함.
        #[from]
        Box<SaveError>,
    ),

    /// `endpoints` 칸이 배열이 아니라 편집 불가. 경로만 밝힘.
    #[error("{CONFIG_SAVE_ENDPOINTS_NOT_ARRAY}: {path}")]
    EndpointsNotArray {
        /// 설정 파일 경로.
        path: String,
    },

    /// 같은 이름 엔드포인트 없음. 이름만 밝힘.
    #[error("{CONFIG_SAVE_ENDPOINT_NOT_FOUND}: {endpoint}")]
    EndpointNotFound {
        /// 찾지 못한 엔드포인트 이름.
        endpoint: String,
    },

    /// 같은 엔드포인트 안 `models` 칸이 배열이 아니라 편집 불가.
    /// 엔드포인트 이름만 밝힘.
    #[error("{CONFIG_SAVE_MODELS_NOT_ARRAY}: {endpoint}")]
    ModelsNotArray {
        /// `models` 칸을 가진 엔드포인트 이름.
        endpoint: String,
    },

    /// 같은 엔드포인트 안 같은 이름 모델 없음. 모델 이름만 밝힘.
    #[error("{CONFIG_SAVE_MODEL_NOT_FOUND}: {model}")]
    ModelNotFound {
        /// 찾지 못한 모델 이름.
        model: String,
    },

    /// 자격 파일의 `api_keys` 칸이 객체가 아니라 편집 불가. 경로만 밝힘.
    #[error("{CONFIG_SAVE_API_KEYS_NOT_OBJECT}: {path}")]
    ApiKeysNotObject {
        /// 자격 파일 경로.
        path: String,
    },
}
