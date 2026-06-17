use std::env;
use std::fs;
use std::path::{Path, PathBuf};

fn main() {
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    let protocol_dir = manifest_dir.join("src").join("protocol");
    let mut missing = Vec::new();

    println!("cargo:rerun-if-changed={}", protocol_dir.display());

    for entry in fs::read_dir(&protocol_dir).expect("read src/protocol") {
        let path = entry.expect("protocol entry").path();
        if path.extension().and_then(|ext| ext.to_str()) != Some("rs") {
            continue;
        }

        println!("cargo:rerun-if-changed={}", path.display());
        check_protocol_file(&path, &mut missing);
    }

    if !missing.is_empty() {
        panic!(
            "Serializable protocol types must declare #[serde(rename_all = \"...\")]. Missing:\n{}",
            missing.join("\n")
        );
    }
}

fn check_protocol_file(path: &Path, missing: &mut Vec<String>) {
    let source = fs::read_to_string(path).unwrap_or_else(|err| {
        panic!("read {}: {err}", path.display());
    });
    let lines: Vec<&str> = source.lines().collect();
    let mut index = 0;

    while index < lines.len() {
        let line = lines[index].trim();
        if !is_serde_derive(line) {
            index += 1;
            continue;
        }

        let derive_line = index + 1;
        let mut cursor = index + 1;
        let mut has_rename_all = false;

        while cursor < lines.len() {
            let candidate = lines[cursor].trim();
            if candidate.starts_with("#[") {
                has_rename_all |=
                    candidate.starts_with("#[serde(") && candidate.contains("rename_all");
                cursor += 1;
                continue;
            }

            if candidate.starts_with("pub struct ")
                || candidate.starts_with("pub enum ")
                || candidate.starts_with("struct ")
                || candidate.starts_with("enum ")
            {
                if !has_rename_all {
                    missing.push(format!("{}:{} {}", path.display(), derive_line, candidate));
                }
                break;
            }

            if candidate.is_empty() || candidate.starts_with("//") {
                cursor += 1;
                continue;
            }

            break;
        }

        index = cursor.saturating_add(1);
    }
}

fn is_serde_derive(line: &str) -> bool {
    line.starts_with("#[derive(") && line.contains("Serialize") && line.contains("Deserialize")
}
