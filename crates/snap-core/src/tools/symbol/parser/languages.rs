//! 언어 이름과 tree-sitter 파서 연결. 확장자→언어→파서 순으로 이어지는 한곳 정본.

use std::path::Path;
use std::sync::OnceLock;

use tree_sitter::Language;

use crate::consts::symbol::LANGUAGE_FILE_EXTENSIONS;
use crate::consts::symbol::LANGUAGE_FILE_EXTENSIONS_EXTRA;

/// 확장자→언어 표 전체. 두 표를 이어 보는 한곳 정본.
fn extension_pairs() -> impl Iterator<Item = (&'static str, &'static str)> {
    LANGUAGE_FILE_EXTENSIONS
        .iter()
        .chain(LANGUAGE_FILE_EXTENSIONS_EXTRA.iter())
        .copied()
}

/// 파일 확장자로 언어 이름을 얻음. 표 밖 확장이면 없음.
#[must_use]
pub fn language_of_extension(extension: &str) -> Option<&'static str> {
    extension_pairs()
        .find(|(ext, _)| *ext == extension)
        .map(|(_, language)| language)
}

/// 파일 경로 확장자로 언어 이름을 얻음.
#[must_use]
pub fn language_of_path(path: &Path) -> Option<&'static str> {
    let extension = path.extension()?.to_str()?.to_ascii_lowercase();
    language_of_extension(&extension)
}

/// 언어 이름으로 파서 언어 하나를 얻음. 파서 표 밖이면 없음.
#[must_use]
pub fn language_parser(language: &str) -> Option<Language> {
    match language {
        "php" => Some(tree_sitter_php::LANGUAGE_PHP.into()),
        "csharp" => Some(tree_sitter_c_sharp::LANGUAGE.into()),
        "swift" => Some(tree_sitter_swift::LANGUAGE.into()),
        "c" => Some(tree_sitter_c::LANGUAGE.into()),
        "rust" => Some(tree_sitter_rust::LANGUAGE.into()),
        "lua" => Some(tree_sitter_lua::LANGUAGE.into()),
        "python" => Some(tree_sitter_python::LANGUAGE.into()),
        "javascript" => Some(tree_sitter_javascript::LANGUAGE.into()),
        "go" => Some(tree_sitter_go::LANGUAGE.into()),
        "java" => Some(tree_sitter_java::LANGUAGE.into()),
        "cpp" => Some(tree_sitter_cpp::LANGUAGE.into()),
        "typescript" => Some(tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into()),
        "tsx" => Some(tree_sitter_typescript::LANGUAGE_TSX.into()),
        "ruby" => Some(tree_sitter_ruby::LANGUAGE.into()),
        _ => None,
    }
}

/// 언어별 파서를 한 번만 만들어 보관. 반복 로딩 비용을 없임.
#[must_use]
pub fn cached_language(language: &str) -> Option<Language> {
    static CACHE: OnceLock<std::sync::Mutex<Vec<(String, Language)>>> = OnceLock::new();
    let cache = CACHE.get_or_init(|| std::sync::Mutex::new(Vec::new()));
    let Ok(mut guard) = cache.lock() else {
        return language_parser(language);
    };
    if let Some((_, found)) = guard.iter().find(|(name, _)| name == language) {
        return Some(found.clone());
    }
    let created = language_parser(language)?;
    guard.push((language.to_owned(), created.clone()));
    Some(created)
}
