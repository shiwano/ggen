mod support;

use std::path::Path;
use std::process::Command;

/// Checks each Rust block of the READMEs in a crate of its own; a block without `fn main` is the
/// body of an async function that returns a `Result`.
#[test]
fn the_rust_examples_of_the_readmes_compile() {
    let crate_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let project = Path::new(env!("CARGO_TARGET_TMPDIR")).join("readme");
    let _ = std::fs::remove_dir_all(project.join("src"));
    std::fs::create_dir_all(project.join("src/bin")).unwrap();
    std::fs::write(
        project.join("Cargo.toml"),
        format!(
            "[package]\nname = \"readme\"\nedition = \"2024\"\npublish = false\n\n[workspace]\n\n\
             [dependencies]\nggen-rs = {{ path = {:?} }}\n\
             tokio = {{ version = \"1\", features = [\"macros\", \"rt-multi-thread\", \"signal\"] }}\n",
            crate_dir
        ),
    )
    .unwrap();
    std::fs::copy(crate_dir.join("Cargo.lock"), project.join("Cargo.lock")).unwrap();

    let block = regex::Regex::new(r"(?ms)^```rust\n(.*?)^```$").unwrap();
    let mut count = 0;
    for readme in [
        support::root().join("README.md"),
        crate_dir.join("README.md"),
    ] {
        let text = std::fs::read_to_string(&readme).unwrap();
        let blocks: Vec<&str> = block
            .captures_iter(&text)
            .map(|c| c.get(1).unwrap().as_str())
            .collect();
        assert!(
            !blocks.is_empty(),
            "{} has no Rust example",
            readme.display()
        );
        for source in blocks {
            let source = if source.contains("fn main") {
                source.to_owned()
            } else {
                format!(
                    "#![allow(unused)]\nuse ggen_rs::*;\n\n\
                     async fn run() -> Result<(), Box<dyn std::error::Error>> {{\n{source}Ok(())\n}}\n\n\
                     fn main() {{}}\n"
                )
            };
            count += 1;
            std::fs::write(project.join(format!("src/bin/example{count}.rs")), source).unwrap();
        }
    }
    let output = Command::new(env!("CARGO"))
        .args(["check", "--offline", "--quiet", "--bins"])
        .current_dir(&project)
        .env("CARGO_TARGET_DIR", project.join("target"))
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}
