//! Every option an engine takes per request is a field of ggen or listed in `engine_options.json`
//! under the reason it is not one.

use serde_json::Value;
use std::{collections::BTreeSet, fs, path::Path};

type Names = BTreeSet<String>;

fn read(path: &str) -> String {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(path))
        .unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn between<'a>(source: &'a str, start: &str, end: &str) -> &'a str {
    let from = source
        .find(start)
        .unwrap_or_else(|| panic!("no {start} in the engine's source"));
    let rest = &source[from..];
    &rest[..rest
        .find(end)
        .unwrap_or_else(|| panic!("no {end} after {start}"))]
}

fn quoted_after(source: &str, prefix: &str) -> Names {
    let compact: String = source.chars().filter(|c| !c.is_whitespace()).collect();
    compact
        .match_indices(&format!("{prefix}\""))
        .map(|(at, found)| {
            let rest = &compact[at + found.len()..];
            rest[..rest.find('"').unwrap()].to_owned()
        })
        .filter(|name| {
            !name.is_empty()
                && name
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || "_.+".contains(c))
        })
        .collect()
}

/// `exposed` are the names a field reaches, `ffi` the source that sets options. An option under a
/// reason that starts with `Set by ggen` is in that source; any other is not exposed.
fn check(
    section: &str,
    declared: &Names,
    exposed: &Names,
    ffi: &str,
    violations: &mut Vec<String>,
) {
    let listed: Value = serde_json::from_str(include_str!("engine_options.json")).unwrap();
    let mut listed_names = Names::new();
    for (reason, names) in listed[section].as_object().into_iter().flatten() {
        for name in names.as_array().unwrap() {
            let name = name.as_str().unwrap();
            if !listed_names.insert(name.to_owned()) {
                violations.push(format!("{section}: {name} is listed twice"));
            }
            if !declared.contains(name) {
                violations.push(format!("{section}: {name} is no longer an engine option"));
            }
            if reason.starts_with("Set by ggen") {
                if !ffi.contains(&format!("\"{name}\"")) {
                    violations.push(format!("{section}: {name} is not set in src/ffi"));
                }
            } else if exposed.contains(name) {
                violations.push(format!("{section}: {name} is exposed; remove it"));
            }
        }
    }
    for name in declared {
        if !exposed.contains(name) && !listed_names.contains(name) {
            violations.push(format!("{section}: {name} is neither exposed nor listed"));
        }
    }
}

fn report(violations: &[String]) {
    assert!(
        violations.is_empty(),
        "\n{}\nExpose the option, or list it in tests/engine_options.json",
        violations.join("\n")
    );
}

fn operations() -> Vec<Value> {
    ggen::operations::operations()["operations"]
        .as_array()
        .unwrap()
        .clone()
}

#[test]
fn audio_options_are_exposed_or_listed() {
    let ffi = read("src/ffi/sound.rs");
    let compact: String = ffi.chars().filter(|c| !c.is_whitespace()).collect();
    let operations = operations();
    let families: Names = operations
        .iter()
        .filter(|o| o["operation"].as_str().unwrap().starts_with("audio."))
        .map(|o| o["family"].as_str().unwrap().to_owned())
        .collect();
    let mut violations = Vec::new();
    for family in &families {
        let spec: Value = serde_json::from_str(&read(&format!(
            "engines/audio.cpp/model_specs/{family}.json"
        )))
        .unwrap();
        let declared: Names = spec["options"]["request"]
            .as_array()
            .unwrap()
            .iter()
            .map(|option| option["name"].as_str().unwrap().to_owned())
            .collect();
        let exposed: Names = declared
            .iter()
            .filter(|name| {
                operations
                    .iter()
                    .filter(|o| o["family"] == family.as_str())
                    .any(|operation| {
                        operation["inputs"]
                            .as_object()
                            .unwrap()
                            .keys()
                            .any(|field| {
                                compact.contains(&format!("(\"{name}\",&inputs[\"{field}\"]"))
                            })
                    })
            })
            .cloned()
            .collect();
        check(family, &declared, &exposed, &ffi, &mut violations);
    }
    report(&violations);
}

#[test]
fn image_and_video_options_are_exposed_or_listed() {
    let options = read("engines/stable-diffusion.cpp/src/api/options.cpp");
    let declared = quoted_after(
        between(
            &options,
            "static void add_generation_specs(",
            "static void add_postprocess_specs(",
        ),
        "(",
    );
    assert!(declared.contains("prompt") && declared.contains("sample.eta"));
    let ffi = read("src/ffi/image.rs");
    let exposed = quoted_after(&ffi, "c");
    let mut violations = Vec::new();
    check(
        "stable-diffusion.cpp",
        &declared,
        &exposed,
        &ffi,
        &mut violations,
    );

    let names = read("engines/stable-diffusion.cpp/src/core/option_types.cpp");
    for (param, table) in [
        ("sampler", "sample_method_to_str[] = {"),
        ("scheduler", "scheduler_to_str[] = {"),
    ] {
        let declared: Names = between(&names, table, "};")
            .split('"')
            .skip(1)
            .step_by(2)
            .map(str::to_owned)
            .collect();
        for operation in operations() {
            // Its sigmas are fixed.
            if operation["operation"]
                .as_str()
                .unwrap()
                .starts_with("audio.")
                || operation["inputs"].get("scheduler").is_none()
                || operation["inputs"]["steps"]["min"] == operation["inputs"]["steps"]["max"]
            {
                continue;
            }
            let exposed = operation["inputs"][param]["enum"]
                .as_array()
                .unwrap()
                .iter()
                .map(|name| name.as_str().unwrap().to_owned())
                .collect();
            let mut found = Vec::new();
            check(
                &format!("stable-diffusion.cpp {param}"),
                &declared,
                &exposed,
                &ffi,
                &mut found,
            );
            violations.extend(
                found
                    .into_iter()
                    .map(|violation| format!("{}: {violation}", operation["kind"])),
            );
        }
    }
    report(&violations);
}

#[test]
fn imaging_options_are_exposed_or_listed() {
    let ffi = read("src/ffi/imaging.rs");
    let mut declared = quoted_after(
        between(
            &read("engines/imaging.cpp/src/core/api.cpp"),
            "imaging_status imaging_request_set_int(",
            "\n}",
        ),
        "strcmp(key,",
    );
    assert!(declared.contains("refine_steps"));
    let mut exposed = quoted_after(&ffi, "c");
    let setters: Names = read("engines/imaging.cpp/include/imaging.h")
        .split(|c: char| !c.is_ascii_alphanumeric() && c != '_')
        .filter(|word| {
            word.starts_with("imaging_request_set_") || word.starts_with("imaging_request_add_")
        })
        .map(str::to_owned)
        .collect();
    exposed.extend(
        setters
            .iter()
            .filter(|setter| ffi.contains(&format!("{setter}(")))
            .cloned(),
    );
    declared.extend(setters);
    let mut violations = Vec::new();
    check("imaging.cpp", &declared, &exposed, &ffi, &mut violations);
    report(&violations);
}
