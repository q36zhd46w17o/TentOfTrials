use std::env;
use std::fs;
use std::path::PathBuf;

const PROTOCOL_FILES: &[&str] = &[
    "src/protocol/mod.rs",
    "src/protocol/events.rs",
    "src/protocol/messages.rs",
    "src/protocol/serialize.rs",
];

fn main() {
    let manifest_dir =
        PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("missing CARGO_MANIFEST_DIR"));

    for rel_path in PROTOCOL_FILES {
        println!("cargo:rerun-if-changed={rel_path}");

        let path = manifest_dir.join(rel_path);
        let source = fs::read_to_string(&path)
            .unwrap_or_else(|err| panic!("failed to read {}: {err}", path.display()));

        validate_serde_rename_all(&path, &source);
    }
}

fn validate_serde_rename_all(path: &PathBuf, source: &str) {
    let lines: Vec<&str> = source.lines().collect();

    for (idx, line) in lines.iter().enumerate() {
        if !line.contains("#[derive(")
            || !line.contains("Serialize")
            || !line.contains("Deserialize")
        {
            continue;
        }

        let window_end = (idx + 11).min(lines.len());
        let window = &lines[idx + 1..window_end];
        let has_rename_all = window
            .iter()
            .take_while(|candidate| candidate.trim_start().starts_with("#[serde("))
            .any(|candidate| candidate.contains("rename_all ="));

        if !has_rename_all {
            panic!(
                "{}:{} is missing #[serde(rename_all = \"snake_case\")] or another explicit rename_all",
                path.display(),
                idx + 1
            );
        }
    }
}
