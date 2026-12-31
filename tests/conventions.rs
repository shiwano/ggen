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
        let after_load_reader =
            path == root.join("codec.rs") || path == root.join("codec").join("vorbis.rs");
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
            if after_load_reader && rejects_input {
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
        for group in ["components", "inputs"] {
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

#[test]
fn optional_inputs_without_a_default_describe_the_omission() {
    for operation in ggen::operations::operations()["operations"]
        .as_array()
        .unwrap()
    {
        for (key, input) in operation["inputs"].as_object().unwrap() {
            if key != "seed" && input["required"] == false && input.get("default").is_none() {
                assert!(
                    input["description"]
                        .as_str()
                        .is_some_and(|d| d.starts_with("Omitted") || d.contains(". Omitted")),
                    "{}: inputs.{key} has no default; give one or describe what omitting it does",
                    operation["kind"]
                );
            }
        }
    }
}

/// The keys read as `group["key"]` or, through `src/ffi/fields.rs`, as `group.text("key")`.
fn fields_read(source: &str, group: &str) -> Vec<(usize, String)> {
    let mut fields = Vec::new();
    for prefix in [group.to_owned(), format!("[\"{group}\"]")] {
        for (at, _) in source.match_indices(&prefix) {
            let before = source[..at].chars().next_back();
            if !prefix.starts_with('[')
                && before.is_some_and(|c| c.is_alphanumeric() || matches!(c, '_' | '"' | '.'))
            {
                continue;
            }
            let rest = source[at + prefix.len()..].trim_start();
            let key = rest.strip_prefix("[\"").or_else(|| {
                let (method, arguments) = rest.strip_prefix('.')?.split_once('(')?;
                ["text", "number", "integer", "list", "texts", "first"]
                    .contains(&method)
                    .then(|| arguments.trim_start().strip_prefix('"'))?
            });
            if let Some(key) = key {
                fields.push((at, key[..key.find('"').unwrap()].to_owned()));
            }
        }
    }
    fields
}

#[test]
fn fields_are_found_however_they_are_read() {
    let source = r#"inputs["a"]; body["inputs"]["b"]; inputs.integer("c")?;
        body["inputs"]
            .first("d"); set_inputs["x"]; inputs.get("x"); inputs[key];"#;
    let mut keys: Vec<_> = fields_read(source, "inputs")
        .into_iter()
        .map(|(_, key)| key)
        .collect();
    keys.sort();
    assert_eq!(keys, ["a", "b", "c", "d"]);
}

#[test]
fn ffi_reads_only_fields_its_operations_declare() {
    let operations = ggen::operations::operations();
    let operations = operations["operations"].as_array().unwrap();
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/ffi");
    let mut files = Vec::new();
    sources(&root, &mut files);
    let mut violations = Vec::new();
    for path in files {
        let name = path.strip_prefix(&root).unwrap().display().to_string();
        let serves = |operation: &serde_json::Value| {
            let family = operation["family"].as_str().unwrap();
            match name.as_str() {
                "image/h3.rs" => family == "minimax_h3",
                "image/seedvr2.rs" => family == "seedvr2",
                "image/upscale.rs" => matches!(family, "relay_vsr" | "kandinsky_imagesr"),
                "sound.rs" => operation["operation"]
                    .as_str()
                    .unwrap()
                    .starts_with("audio."),
                _ => true,
            }
        };
        let served: Vec<_> = operations.iter().filter(|o| serves(o)).collect();
        assert!(!served.is_empty(), "src/ffi/{name} serves no operation");
        let source = fs::read_to_string(&path).unwrap();
        for (at, key) in fields_read(&source, "inputs") {
            let line = source[..at].lines().count();
            if !served.iter().any(|o| o["inputs"].get(&key).is_some()) {
                violations.push(format!(
                    "src/ffi/{name}:{line}: inputs.{key} is in no schema this file serves"
                ));
            }
            let statement = &source[at..at + source[at..].find(';').unwrap_or(0)];
            // The text of a voice's items is optional.
            let omittable = served.iter().map(|o| &o["inputs"][&key]).any(|input| {
                (input.get("default").is_some() || input["required"] == false)
                    && !matches!(input["type"].as_str(), Some("reference[]" | "take[]"))
            });
            if omittable && statement.contains(".unwrap_or") {
                violations.push(format!(
                    "src/ffi/{name}:{line}: input default in ffi; put it in the schema's default"
                ));
            }
        }
    }
    assert!(violations.is_empty(), "\n{}", violations.join("\n"));
}
