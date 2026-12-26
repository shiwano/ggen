use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
};

const SAMPLE_MAX_BYTES: u64 = 300_000;

fn cell(text: &str) -> String {
    text.replace('|', "\\|").replace('\n', " ")
}

fn code(value: &Value) -> String {
    format!("`{value}`")
}

fn link(text: &str, url: &str) -> String {
    format!("[{}]({url})", cell(text))
}

fn constraints(definition: &Value) -> String {
    let mut parts = Vec::new();
    match (definition.get("min"), definition.get("max")) {
        (Some(min), Some(max)) => parts.push(format!("{min}–{max}")),
        (Some(min), None) => parts.push(format!("≥ {min}")),
        (None, Some(max)) => parts.push(format!("≤ {max}")),
        (None, None) => {}
    }
    if let Some(n) = definition.get("multipleOf") {
        parts.push(format!("multiple of {n}"));
    }
    match (definition.get("minItems"), definition.get("maxItems")) {
        (Some(min), Some(max)) if min == max => parts.push(format!("{min} items")),
        (Some(min), Some(max)) => parts.push(format!("{min}–{max} items")),
        (Some(min), None) => parts.push(format!("≥ {min} items")),
        (None, Some(max)) => parts.push(format!("≤ {max} items")),
        (None, None) => {}
    }
    if let Some(values) = definition["enum"].as_array() {
        parts.push(values.iter().map(code).collect::<Vec<_>>().join(", "));
    }
    if definition["nonBlank"] == true {
        parts.push("not blank".into());
    }
    parts.join("; ")
}

fn table(out: &mut String, title: &str, header: &[&str], rows: Vec<Vec<String>>) {
    let mut widths: Vec<usize> = header.iter().map(|h| h.chars().count()).collect();
    for row in &rows {
        for (width, cell) in widths.iter_mut().zip(row) {
            *width = (*width).max(cell.chars().count());
        }
    }
    let line = |cells: Vec<String>| {
        let cells: Vec<String> = cells
            .iter()
            .zip(&widths)
            .map(|(cell, &width)| format!("{cell:width$}"))
            .collect();
        format!("| {} |\n", cells.join(" | "))
    };
    out.push_str(&format!("\n### {title}\n\n"));
    out.push_str(&line(header.iter().map(|h| h.to_string()).collect()));
    out.push_str(&line(widths.iter().map(|&w| "-".repeat(w)).collect()));
    for row in rows {
        out.push_str(&line(row));
    }
}

fn fields(out: &mut String, title: &str, group: &Value) {
    let group = group.as_object().unwrap();
    if group.is_empty() {
        return;
    }
    let rows = group
        .iter()
        .map(|(key, definition)| {
            let required = definition.get("default").is_none() && definition["required"] != false;
            vec![
                format!("`{key}`"),
                format!("`{}`", definition["type"].as_str().unwrap()),
                if required { "yes" } else { "" }.into(),
                definition.get("default").map(code).unwrap_or_default(),
                constraints(definition),
                cell(definition["description"].as_str().unwrap_or_default()),
            ]
        })
        .collect();
    let header = [
        "Name",
        "Type",
        "Required",
        "Default",
        "Constraints",
        "Description",
    ];
    table(out, title, &header, rows);
}

/// The default weights of a component, then its default LoRAs.
fn files(definition: &Value) -> impl Iterator<Item = &Value> {
    let default = definition.get("default");
    let loras = default.and_then(|default| default["loras"].as_array());
    default.into_iter().chain(loras.into_iter().flatten())
}

fn components(out: &mut String, group: &Value) {
    let rows = group
        .as_object()
        .unwrap()
        .iter()
        .map(|(key, definition)| {
            let weights = files(definition)
                .map(|file| {
                    let url = file["url"].as_str().unwrap();
                    link(url.rsplit('/').next().unwrap(), url)
                })
                .collect::<Vec<_>>()
                .join(" + ");
            let license = &definition["license"];
            let license = license["name"]
                .as_str()
                .map(|name| link(name, license["url"].as_str().unwrap()))
                .unwrap_or_default();
            let loras = if definition["loras"] == true {
                "yes"
            } else {
                ""
            };
            vec![format!("`{key}`"), loras.into(), weights, license]
        })
        .collect();
    let header = ["Name", "LoRAs", "Default weights", "License"];
    table(out, "Components", &header, rows);
}

fn output_names(outputs: &Value) -> String {
    outputs
        .as_object()
        .unwrap()
        .iter()
        .map(|(name, output)| {
            let when = if output["required"] == true {
                ""
            } else {
                " if any"
            };
            format!("`{name}`{when}")
        })
        .collect::<Vec<_>>()
        .join(", ")
}

/// The `formats` that give a video operation each set of outputs.
fn video_formats(out: &mut String, schema: &Value) {
    let mut rows = vec![vec![
        "`{ video: \"webm\" }` (default)".into(),
        output_names(&schema["x-outputs"]),
    ]];
    for variant in schema["x-format-outputs"].as_array().unwrap() {
        let formats = match variant["key"].as_str().unwrap() {
            "frames" => "`{ video: \"webm\", frames: [0, -1] }`",
            "images" => "`{ images: \"png\" }`",
            "image" => "`{ image: \"png\", frame: -1 }`",
            "audio" => "`{ audio: \"wav\" }`, `{ audio: \"ogg\" }`",
            "raster" => "`{ raster: \"f32\" }`",
            key => panic!("undocumented formats {key}"),
        };
        rows.push(vec![formats.into(), output_names(&variant["outputs"])]);
    }
    table(out, "Outputs", &["`formats`", "Outputs"], rows);
    out.push_str("\nFrames are 0-based; a negative one counts from the end.\n");
}

fn outputs(out: &mut String, schema: &Value) {
    if schema["x-format-outputs"].is_array() {
        return video_formats(out, schema);
    }
    let outputs = schema["x-outputs"].as_object().unwrap();
    let rows = outputs
        .iter()
        .map(|(name, output)| {
            let kind = output["type"].as_str().unwrap();
            let format = match kind {
                "image" | "images" => "PNG",
                "audio" => "WAV or Ogg Vorbis",
                "raster" => "float32 values",
                _ => "JSON",
            };
            let when = if output["required"] == true {
                ""
            } else {
                ", if any"
            };
            vec![
                format!("`{name}`"),
                format!("`{kind}`"),
                format!("{format}{when}"),
            ]
        })
        .collect();
    table(out, "Outputs", &["Name", "Type", "Format"], rows);
    if outputs.values().any(|output| output["type"] == "audio") {
        out.push_str("\n`formats` is `{ audio: \"wav\" }` (default) or `{ audio: \"ogg\" }`.\n");
    }
}

fn docs() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("docs")
}

fn measured() -> Value {
    serde_json::from_str(&fs::read_to_string(docs().join("operations.json")).unwrap()).unwrap()
}

fn sample_name(kind: &str) -> String {
    let (model, operation) = kind.split_once('/').unwrap();
    format!(
        "{}-{}",
        model.replace(':', "."),
        operation.replace('.', "-")
    )
}

fn hash(data: &[u8]) -> String {
    format!("{:x}", Sha256::digest(data))
}

fn sample_media() -> BTreeMap<String, String> {
    fs::read_dir(docs().join("samples/media"))
        .unwrap()
        .map(|entry| {
            let path = entry.unwrap().path();
            let name = path.file_name().unwrap().to_str().unwrap().to_owned();
            (format!("sha256:{}", hash(&fs::read(&path).unwrap())), name)
        })
        .collect()
}

fn uploads(value: &Value, found: &mut Vec<String>) {
    match value {
        Value::Object(fields) => {
            if let Some(id) = fields.get("upload").and_then(Value::as_str)
                && !found.iter().any(|known| known == id)
            {
                found.push(id.to_owned());
            }
            fields.values().for_each(|value| uploads(value, found));
        }
        Value::Array(items) => items.iter().for_each(|value| uploads(value, found)),
        _ => {}
    }
}

fn previewed(name: &str) -> Option<&str> {
    [".webm", ".mp3", ".wav"]
        .iter()
        .find_map(|extension| name.strip_suffix(extension))
}

fn shown(path: &str) -> String {
    let name = path.rsplit('/').next().unwrap();
    if name.ends_with(".png") || name.ends_with(".webp") {
        format!("<img src=\"{path}\" alt=\"{name}\" width=\"320\">")
    } else if let Some(stem) = previewed(name) {
        let preview = match path.strip_suffix(name).unwrap() {
            "../samples/media/" => format!("../samples/previews/{stem}.webp"),
            dir => format!("{dir}{stem}.webp"),
        };
        let label = if name.ends_with(".webm") {
            String::new()
        } else {
            format!("{name}<br>")
        };
        format!("[{label}<img src=\"{preview}\" alt=\"{name}\" width=\"320\">]({path})")
    } else {
        link(name, path)
    }
}

fn sample(out: &mut String, kind: &str, entry: &Value, media: &BTreeMap<String, String>) {
    let Some(files) = entry["sample"]["files"].as_array() else {
        return;
    };
    let name = sample_name(kind);
    let request: Value = serde_json::from_str(
        &fs::read_to_string(docs().join("samples").join(&name).join("request.json")).unwrap(),
    )
    .unwrap();
    out.push_str(&format!(
        "\n### Sample\n\n[Request](../samples/{name}/request.json)\n"
    ));
    if let Some(prompt) = request["inputs"]["prompt"].as_str() {
        out.push_str(&format!("\n> {}\n", prompt.replace('\n', "\n> ")));
    }
    let mut inputs = Vec::new();
    uploads(&request["inputs"], &mut inputs);
    let show = |title: &str, paths: Vec<String>, out: &mut String| {
        if !paths.is_empty() {
            let shown: Vec<String> = paths.iter().map(|path| shown(path)).collect();
            let audio = |path: &String| path.ends_with(".mp3") || path.ends_with(".wav");
            let separator = if paths.iter().any(audio) { "\n\n" } else { " " };
            out.push_str(&format!("\n{title}:\n\n{}\n", shown.join(separator)));
        }
    };
    show(
        "Input",
        inputs
            .iter()
            .map(|id| format!("../samples/media/{}", media[id]))
            .collect(),
        out,
    );
    let (drawn, outputs): (Vec<&str>, Vec<&str>) = files
        .iter()
        .map(|file| file.as_str().unwrap())
        .partition(|file| *file == "boxes.webp");
    show(
        "Output",
        outputs
            .into_iter()
            .filter(|file| {
                !file.strip_suffix(".webp").is_some_and(|stem| {
                    files
                        .iter()
                        .any(|file| previewed(file.as_str().unwrap()) == Some(stem))
                })
            })
            .map(|file| format!("../samples/{name}/{file}"))
            .collect(),
        out,
    );
    show(
        "Boxes drawn on the input",
        drawn
            .into_iter()
            .map(|file| format!("../samples/{name}/{file}"))
            .collect(),
        out,
    );
}

fn gib(bytes: &Value) -> String {
    format!("{:.1} GiB", bytes.as_f64().unwrap() / (1u64 << 30) as f64)
}

fn seconds(value: &Value) -> String {
    let value = value.as_f64().unwrap();
    match value {
        ..0.1 => format!("{value:.2} s"),
        ..10.0 => format!("{value:.1} s"),
        _ => format!("{value:.0} s"),
    }
}

fn measurements(out: &mut String, entry: &Value) {
    let measurement = &entry["measurement"];
    let Some(tiers) = measurement["memory"].as_array() else {
        return;
    };
    let fits = tiers.iter().rfind(|tier| tier["fits"] == true);
    let rows = tiers
        .iter()
        .filter(|tier| tier["fits"] != true)
        .map(|tier| {
            let size = format!("{} GiB", tier["gib"]);
            if let Some(error) = tier["error"].as_str() {
                let result = if error == "TIMEOUT" {
                    "too slow"
                } else {
                    "does not run"
                };
                return vec![size, result.into(), "".into(), "".into(), "".into()];
            }
            vec![
                size,
                if tier["peakVramBytes"].is_null() {
                    "unknown".into()
                } else {
                    gib(&tier["peakVramBytes"])
                },
                gib(&tier["peakRamBytes"]),
                seconds(&tier["firstSeconds"]),
                seconds(&tier["nextSeconds"]),
            ]
        })
        .collect::<Vec<_>>();
    let limited = rows.len() > 1;
    let header = [
        "GPU memory",
        "Peak VRAM",
        "Peak RAM",
        "First run",
        "Next runs",
    ];
    table(out, "Measurements", &header, rows);
    let text = |key: &str| measurement[key].as_str().unwrap();
    out.push_str(&format!(
        "\nThe sample's request on {} with ggen {} ({}), {}. The first run reads {} of weights{}.",
        text("device"),
        text("ggen"),
        text("backend"),
        text("date"),
        gib(&measurement["weightBytes"]),
        if measurement["weightsMayBeCached"] == true {
            ", which the system may have cached"
        } else {
            " from disk"
        },
    ));
    if measurement["backend"] == "metal" {
        out.push_str(" The GPU memory is the machine's RAM.");
    }
    if limited {
        out.push_str(" The smaller sizes are the same GPU limited to that much memory.");
    }
    if let Some(smallest) = fits {
        out.push_str(&format!(
            " The peak VRAM also fits {} GiB, which was not run.",
            smallest["gib"]
        ));
    }
    out.push('\n');
}

fn family_page(
    family: &str,
    operations: &[&Value],
    schemas: &Value,
    measured: &Value,
    media: &BTreeMap<String, String>,
) -> String {
    let mut out = format!("<!-- Generated by `make openapi`. -->\n\n# {family}\n");
    for operation in operations {
        out.push_str(&format!(
            "\n## {}\n\n{}\n\nModel: {}\n",
            operation["kind"].as_str().unwrap(),
            operation["description"].as_str().unwrap(),
            operation["homepage"].as_str().unwrap(),
        ));
        let kind = operation["kind"].as_str().unwrap();
        sample(&mut out, kind, &measured[kind], media);
        measurements(&mut out, &measured[kind]);
        components(&mut out, &operation["components"]);
        fields(&mut out, "Inputs", &operation["inputs"]);
        fields(&mut out, "Params", &operation["params"]);
        outputs(&mut out, &schemas[ggen::openapi::request_name(operation)]);
    }
    out
}

#[test]
fn every_default_has_a_license_and_every_operation_a_homepage_and_description() {
    for operation in ggen::operations::operations()["operations"]
        .as_array()
        .unwrap()
    {
        let kind = &operation["kind"];
        assert!(operation["homepage"].is_string(), "{kind}: homepage");
        assert!(
            operation["description"]
                .as_str()
                .is_some_and(|text| !text.trim().is_empty()),
            "{kind}: description"
        );
        for (key, definition) in operation["components"].as_object().unwrap() {
            let license = &definition["license"];
            assert_eq!(
                definition.get("default").is_some(),
                license["name"].is_string() && license["url"].is_string(),
                "{kind}: components.{key}.license"
            );
        }
    }
}

#[test]
fn every_operation_has_a_current_measurement_and_sample() {
    const RUN: &str = "run `python3 tests/models/measure.py --missing --samples`";
    let measured = measured();
    let mut unknown: BTreeSet<&str> = measured
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    let media = sample_media();
    let mut directories = BTreeSet::from(["media".to_owned(), "previews".to_owned()]);
    let mut used = BTreeSet::new();
    let registry = ggen::operations::operations();
    for operation in registry["operations"].as_array().unwrap() {
        let kind = operation["kind"].as_str().unwrap();
        unknown.remove(kind);
        let name = sample_name(kind);
        let dir = docs().join("samples").join(&name);
        directories.insert(name);
        let request = fs::read(dir.join("request.json"))
            .unwrap_or_else(|_| panic!("{kind}: {} has no request.json", dir.display()));
        let body: Value = serde_json::from_slice(&request).unwrap();
        assert_eq!(body["kind"], kind);
        let mut found = Vec::new();
        uploads(&body["inputs"], &mut found);
        for id in found {
            assert!(media.contains_key(&id), "{kind}: {id} is not in media");
            used.insert(id);
        }
        let weights: BTreeMap<&String, &Value> = operation["components"]
            .as_object()
            .unwrap()
            .iter()
            .collect();
        let weights: String = weights
            .into_values()
            .flat_map(files)
            .map(|file| file["sha256"].as_str().unwrap())
            .collect();
        let weights = hash(weights.as_bytes());
        let entry = measured[kind]
            .as_object()
            .unwrap_or_else(|| panic!("{kind}: no measurement; {RUN}"));
        assert!(
            entry
                .keys()
                .all(|key| ["measurement", "sample"].contains(&key.as_str())),
            "{kind}: unknown key"
        );
        for part in ["measurement", "sample"] {
            assert!(
                measured[kind][part]["request"] == hash(&request)
                    && measured[kind][part]["weights"] == weights,
                "{kind}: the {part} is absent or stale; {RUN}"
            );
        }
        let mut files: BTreeSet<String> = measured[kind]["sample"]["files"]
            .as_array()
            .unwrap()
            .iter()
            .map(|file| file.as_str().unwrap().to_owned())
            .collect();
        assert!(!files.is_empty(), "{kind}: the sample has no output");
        for file in &files {
            let size = fs::metadata(dir.join(file)).unwrap().len();
            assert!(size <= SAMPLE_MAX_BYTES, "{kind}: {file} is {size} bytes");
        }
        files.insert("request.json".into());
        assert_eq!(names(&dir), files, "{kind}: files of the sample");
    }
    assert!(unknown.is_empty(), "unknown kinds: {unknown:?}");
    assert_eq!(names(&docs().join("samples")), directories);
    let previews: BTreeSet<String> = media
        .values()
        .filter_map(|name| Some(format!("{}.webp", previewed(name)?)))
        .collect();
    let dir = docs().join("samples/previews");
    assert_eq!(names(&dir), previews, "previews of the input media; {RUN}");
    for preview in &previews {
        let size = fs::metadata(dir.join(preview)).unwrap().len();
        assert!(size <= SAMPLE_MAX_BYTES, "{preview} is {size} bytes");
    }
    assert_eq!(used, media.into_keys().collect(), "unused sample media");
}

fn names(dir: &Path) -> BTreeSet<String> {
    fs::read_dir(dir)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect()
}

#[test]
fn committed_operation_docs_match_registry() {
    let registry = ggen::operations::operations();
    let mut families: BTreeMap<&str, Vec<&Value>> = BTreeMap::new();
    for operation in registry["operations"].as_array().unwrap() {
        families
            .entry(operation["family"].as_str().unwrap())
            .or_default()
            .push(operation);
    }
    let dir = docs().join("operations");
    let (measured, media) = (measured(), sample_media());
    let schemas = &ggen::openapi::openapi()["components"]["schemas"];
    let pages: BTreeMap<String, String> = families
        .iter()
        .map(|(family, operations)| {
            let page = family_page(family, operations, schemas, &measured, &media);
            (format!("{family}.md"), page)
        })
        .collect();
    if std::env::var_os("UPDATE_DOCS").is_some() {
        fs::create_dir_all(&dir).unwrap();
        for entry in fs::read_dir(&dir).unwrap() {
            let path = entry.unwrap().path();
            if !pages.contains_key(path.file_name().unwrap().to_str().unwrap()) {
                fs::remove_file(path).unwrap();
            }
        }
        for (name, page) in &pages {
            fs::write(dir.join(name), page).unwrap();
        }
    }
    let committed: BTreeMap<String, String> = fs::read_dir(&dir)
        .map(|entries| {
            entries
                .map(|entry| {
                    let path = entry.unwrap().path();
                    let name = path.file_name().unwrap().to_str().unwrap().to_owned();
                    (name, fs::read_to_string(path).unwrap())
                })
                .collect()
        })
        .unwrap_or_default();
    assert!(
        committed == pages,
        "docs/operations is stale; run `make openapi`"
    );
}

fn declared(path: &str, start: &str, end: &str) -> String {
    let text = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(path)).unwrap();
    let rest = &text[text
        .find(start)
        .unwrap_or_else(|| panic!("{path}: {start}"))
        + start.len()..];
    rest[..rest.find(end).unwrap()].trim().to_owned()
}

#[test]
fn readme_requirements_match_client_manifests() {
    let frameworks = declared(
        "clients/csharp/src/GGen/GGen.csproj",
        "<TargetFrameworks>",
        "</TargetFrameworks>",
    );
    assert_eq!(frameworks, "netstandard2.1;net8.0");
    let cpp = "clients/cpp/CMakeLists.txt";
    let expected = [
        (
            "TypeScript",
            format!(
                "Node.js {}+",
                declared("clients/typescript/package.json", "\"node\": \">=", "\"")
            ),
        ),
        (
            "Python",
            format!(
                "Python {}+",
                declared(
                    "clients/python/pyproject.toml",
                    "requires-python = \">=",
                    "\""
                )
            ),
        ),
        (
            "Ruby",
            format!(
                "Ruby {}+",
                declared(
                    "clients/ruby/ggen.gemspec",
                    "required_ruby_version = \">=",
                    "\""
                )
            ),
        ),
        (
            "PHP",
            format!(
                "PHP {}+",
                declared("clients/php/composer.json", "\"php\": \">=", "\"")
            ),
        ),
        (
            "Go",
            format!("Go {}+", declared("clients/go/go.mod", "\ngo ", "\n")),
        ),
        (
            "Rust",
            format!(
                "Rust {}+",
                declared("clients/rust/Cargo.toml", "rust-version = \"", "\"")
            ),
        ),
        ("C#", ".NET 8+ or .NET Standard 2.1".to_owned()),
        (
            "C++",
            format!(
                "C++{}, CMake {}+",
                declared(cpp, "PUBLIC cxx_std_", ")"),
                declared(cpp, "cmake_minimum_required(VERSION ", ")")
            ),
        ),
        (
            "Java",
            format!(
                "Java {}+",
                declared("clients/java/build.gradle.kts", "options.release = ", "\n")
            ),
        ),
        (
            "Unity",
            format!(
                "Unity {}+",
                declared("clients/unity/package.json", "\"unity\": \"", "\"")
            ),
        ),
    ];
    let readme =
        fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("README.md")).unwrap();
    for (language, requires) in expected {
        let row = readme
            .lines()
            .find(|line| line.starts_with(&format!("| [{language}](clients/")))
            .unwrap_or_else(|| panic!("README.md: no Install row for {language}"));
        let cell = row.trim_end_matches('|').rsplit('|').next().unwrap().trim();
        assert_eq!(cell, requires, "README.md: Requires of {language}");
    }
}
