use ggen::error::Code;
use std::{
    fs,
    path::{Path, PathBuf},
};

fn sources(dir: &Path, files: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            sources(&path, files);
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            files.push(path);
        }
    }
}

#[test]
fn sources_keep_errors_and_family_rules_in_their_modules() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    sources(&root, &mut files);
    let mut violations = Vec::new();
    for path in files {
        if path == root.join("error.rs") {
            continue;
        }
        let name = path.strip_prefix(&root).unwrap().display().to_string();
        for (index, line) in fs::read_to_string(&path).unwrap().lines().enumerate() {
            let line_number = index + 1;
            let compact: String = line.chars().filter(|c| !c.is_whitespace()).collect();
            if ["{\"error\":", "{\"code\":", "\"type\":\"error\""]
                .iter()
                .any(|built| compact.contains(built))
            {
                violations.push(format!(
                    "src/{name}:{line_number}: error built by hand; use Error::to_json, Error::detail or Error::event"
                ));
            }
            let rejects_input =
                compact.contains("Error::invalid") || compact.contains("Code::InputInvalid");
            if name.starts_with("ffi") && rejects_input {
                violations.push(format!(
                    "src/{name}:{line_number}: input rejected after load; validate at submission"
                ));
            }
            if name == "codec.rs" && rejects_input {
                violations.push(format!(
                    "src/{name}:{line_number}: codec reader also runs after load; return io::Error"
                ));
            }
            if (name.starts_with("ffi") || name.starts_with("operations"))
                && compact.contains("server::")
            {
                violations.push(format!(
                    "src/{name}:{line_number}: depends on the server layer"
                ));
            }
            if name != "raw.rs" && compact.contains("from_raw_parts") {
                violations.push(format!(
                    "src/{name}:{line_number}: raw slice; use crate::raw::slice, which takes a null pointer of length 0"
                ));
            }
            if name.starts_with("server") && compact.contains("[\"family\"]==") {
                violations.push(format!(
                    "src/{name}:{line_number}: family branch; use src/operations/rules.rs or src/ffi"
                ));
            }
            for code in Code::ALL {
                if compact.contains(&format!("\"{}\"", code.as_str())) {
                    violations.push(format!(
                        "src/{name}:{line_number}: error code literal; use Code::{code:?}"
                    ));
                }
            }
        }
    }
    assert!(violations.is_empty(), "\n{}", violations.join("\n"));
}

#[test]
fn registry_keys_are_camel_case() {
    for operation in ggen::operations::operations()["operations"]
        .as_array()
        .unwrap()
    {
        for group in ["components", "inputs", "params"] {
            for key in operation[group].as_object().unwrap().keys() {
                let mut chars = key.chars();
                assert!(
                    chars.next().is_some_and(|c| c.is_ascii_lowercase())
                        && chars.all(|c| c.is_ascii_alphanumeric()),
                    "{}: {group}.{key}",
                    operation["kind"]
                );
            }
        }
    }
}
