//! 설정 저장 실패 값을 조립함.
//! 선택 규칙은 `select`.

use std::path::Path;

use crate::config::save::error::ConfigSaveError;

/// `endpoints`가 배열이 아닐 때 오류.
pub(super) fn endpoints_not_array(path: &Path) -> ConfigSaveError {
    ConfigSaveError::EndpointsNotArray {
        path: path.display().to_string(),
    }
}

/// `models`가 배열이 아닐 때 오류.
pub(super) fn models_not_array(endpoint_name: &str) -> ConfigSaveError {
    ConfigSaveError::ModelsNotArray {
        endpoint: endpoint_name.trim().to_owned(),
    }
}

/// 같은 이름 엔드포인트를 찾지 못했을 때 오류.
pub(super) fn endpoint_not_found(name: &str) -> ConfigSaveError {
    ConfigSaveError::EndpointNotFound {
        endpoint: name.trim().to_owned(),
    }
}

/// 같은 이름 모델을 찾지 못했을 때 오류.
pub(super) fn model_not_found(name: &str) -> ConfigSaveError {
    ConfigSaveError::ModelNotFound {
        model: name.trim().to_owned(),
    }
}

/// `api_keys`가 객체가 아닐 때 오류.
pub(super) fn api_keys_not_object(path: &Path) -> ConfigSaveError {
    ConfigSaveError::ApiKeysNotObject {
        path: path.display().to_string(),
    }
}
