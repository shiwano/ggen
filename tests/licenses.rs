use serde_json::Value;
use std::{
    collections::{BTreeMap, BTreeSet, HashMap},
    fs,
    path::{Path, PathBuf},
    process::Command,
};

const TARGETS: [&str; 4] = [
    "x86_64-unknown-linux-gnu",
    "aarch64-unknown-linux-gnu",
    "x86_64-pc-windows-msvc",
    "aarch64-apple-darwin",
];

fn license_file(path: &Path) -> bool {
    let name = path
        .file_name()
        .unwrap()
        .to_string_lossy()
        .to_ascii_lowercase();
    let code = path.extension().is_some_and(|ext| {
        ["rs", "c", "h", "cc", "cpp", "py", "toml", "json"]
            .contains(&ext.to_str().unwrap_or_default())
    });
    !code
        && ["license", "licence", "copying", "notice"]
            .iter()
            .any(|prefix| name.starts_with(prefix))
}

fn license_files(dir: &Path, found: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).unwrap() {
        let entry = entry.unwrap();
        let kind = entry.file_type().unwrap();
        if kind.is_dir() {
            license_files(&entry.path(), found);
        } else if kind.is_file() && license_file(&entry.path()) {
            found.push(entry.path());
        }
    }
}

fn linked_packages(manifest: &Path, target: &str, packages: &mut BTreeMap<String, PathBuf>) {
    let output = Command::new(env!("CARGO"))
        .args(["metadata", "--format-version", "1", "--locked"])
        .args(["--filter-platform", target, "--manifest-path"])
        .arg(manifest)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "cargo metadata: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let metadata: Value = serde_json::from_slice(&output.stdout).unwrap();
    let by_id: HashMap<&str, &Value> = metadata["packages"]
        .as_array()
        .unwrap()
        .iter()
        .map(|package| (package["id"].as_str().unwrap(), package))
        .collect();
    let nodes: HashMap<&str, &Value> = metadata["resolve"]["nodes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|node| (node["id"].as_str().unwrap(), node))
        .collect();
    let mut visited = BTreeSet::new();
    let mut pending = vec![metadata["resolve"]["root"].as_str().unwrap()];
    while let Some(id) = pending.pop() {
        let package = by_id[id];
        let proc_macro = package["targets"].as_array().unwrap().iter().any(|target| {
            target["kind"]
                .as_array()
                .unwrap()
                .iter()
                .any(|k| k == "proc-macro")
        });
        if proc_macro || !visited.insert(id) {
            continue;
        }
        if !package["source"].is_null() {
            packages.insert(
                format!(
                    "{} {}",
                    package["name"].as_str().unwrap(),
                    package["version"].as_str().unwrap()
                ),
                Path::new(package["manifest_path"].as_str().unwrap())
                    .parent()
                    .unwrap()
                    .to_path_buf(),
            );
        }
        for dependency in nodes[id]["deps"].as_array().unwrap() {
            if dependency["dep_kinds"]
                .as_array()
                .unwrap()
                .iter()
                .any(|kind| kind["kind"].is_null())
            {
                pending.push(dependency["pkg"].as_str().unwrap());
            }
        }
    }
}

fn crate_licenses(manifest: &Path) -> String {
    let mut packages = BTreeMap::new();
    for target in TARGETS {
        linked_packages(manifest, target, &mut packages);
    }
    let mut written = HashMap::new();
    let mut document = String::new();
    for (heading, dir) in &packages {
        let mut files = Vec::new();
        license_files(dir, &mut files);
        files.sort();
        assert!(!files.is_empty(), "crate {heading} ships no license file");
        document += &format!("{heading}\n{}\n\n", "=".repeat(heading.chars().count()));
        for file in files {
            let text = String::from_utf8_lossy(&fs::read(&file).unwrap())
                .replace("\r\n", "\n")
                .trim()
                .to_string();
            if let Some(first) = written.get(&text) {
                document += &format!("The same text as under {first}.\n\n");
            } else {
                document += &format!("{text}\n\n");
                written.insert(text, heading);
            }
        }
        document += "\n";
    }
    document.trim_end().to_string() + "\n"
}

#[test]
fn committed_crate_licenses_match_the_lockfile() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    for (manifest, committed) in [
        ("Cargo.toml", "licenses/crates.txt"),
        ("probe/Cargo.toml", "licenses/probe-crates.txt"),
    ] {
        let path = root.join(committed);
        let generated = crate_licenses(&root.join(manifest));
        if std::env::var_os("UPDATE_LICENSES").is_some() {
            fs::write(&path, &generated).unwrap();
        }
        assert!(
            fs::read_to_string(&path).unwrap_or_default() == generated,
            "{committed} is stale; run `make licenses`"
        );
    }
}
