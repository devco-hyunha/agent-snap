//! `locale/ko/*.rs`의 도메인 `pub const` 목록을 스캔해 런타임 `LocaleKey`·`LocaleSlice` 래퍼를 생성.

use std::env;
use std::fs;
use std::path::Path;

fn main() {
    let Ok(manifest_dir) = env::var("CARGO_MANIFEST_DIR") else {
        return;
    };
    let ko_dir = Path::new(&manifest_dir).join("src/locale/ko");
    println!("cargo:rerun-if-changed={}", ko_dir.display());

    let Ok(entries) = fs::read_dir(&ko_dir) else {
        return;
    };
    let mut domains: Vec<String> = entries
        .filter_map(Result::ok)
        .filter_map(|entry| {
            let name = entry.file_name().into_string().ok()?;
            if name == "mod.rs" || !name.ends_with(".rs") {
                return None;
            }
            Some(name.trim_end_matches(".rs").to_owned())
        })
        .collect();
    domains.sort();

    let mut out = String::new();
    for domain in &domains {
        let path = ko_dir.join(format!("{domain}.rs"));
        println!("cargo:rerun-if-changed={}", path.display());
        let Ok(text) = fs::read_to_string(&path) else {
            continue;
        };
        out.push_str(&format!("/// 런타임 언어 전환 도메인(`{domain}`).\n"));
        out.push_str(&format!("pub mod {domain} {{\n"));
        out.push_str("    #[allow(unused_imports)]\n");
        out.push_str("    use super::runtime::LocaleKey;\n");
        out.push_str("    #[allow(unused_imports)]\n");
        out.push_str("    use super::slice::LocaleSlice;\n");
        for line in text.lines() {
            if let Some(rest) = line.strip_prefix("pub const ")
                && let Some((name, ty_part)) = rest.split_once(':')
            {
                let key = name.trim();
                if ty_part.trim_start().starts_with("[&str;") {
                    out.push_str(&format!(
                        "    /// 런타임 로케일 슬라이스(`{key}`).\n    pub const {key}: LocaleSlice = LocaleSlice::new(&super::ko::{domain}::{key}, &super::en::{domain}::{key});\n"
                    ));
                } else {
                    out.push_str(&format!(
                        "    /// 런타임 로케일 키(`{key}`).\n    pub const {key}: LocaleKey = LocaleKey::new(super::ko::{domain}::{key}, super::en::{domain}::{key});\n"
                    ));
                }
            }
        }
        out.push_str("}\n");
    }

    if let Ok(out_dir) = env::var("OUT_DIR") {
        let _ = fs::write(Path::new(&out_dir).join("locale_domains.rs"), out);
    }
}
