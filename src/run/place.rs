use ggen::temp::Staging;
use serde_json::{Value, json};
use std::{
    collections::HashMap,
    ffi::{OsStr, OsString},
    path::{Path, PathBuf},
};

fn files(outputs: &mut Value) -> Vec<&mut Value> {
    let mut files = Vec::new();
    for output in outputs.as_array_mut().into_iter().flatten() {
        if output["type"] == "images" {
            for item in output["items"].as_array_mut().into_iter().flatten() {
                files.push(&mut item["file"]);
            }
        } else {
            files.push(&mut output["file"]);
        }
    }
    files
}

fn candidates(dir: &Path, name: &OsStr) -> impl Iterator<Item = PathBuf> {
    let path = Path::new(name);
    let (stem, extension) = (path.file_stem().unwrap_or(name), path.extension());
    let numbered = (1..).map(move |n| {
        let mut name = stem.to_owned();
        name.push(format!("-{n}"));
        if let Some(extension) = extension {
            name.push(".");
            name.push(extension);
        }
        name
    });
    std::iter::once(name.to_owned())
        .chain(numbered)
        .map(move |name| dir.join(name))
}

/// Creates the first of `name`, `name-1`, `name-2` and so on that nothing in
/// `dir` holds, as an empty file or a directory.
fn claim(dir: &Path, name: &OsStr, directory: bool) -> Result<PathBuf, String> {
    for candidate in candidates(dir, name) {
        let claimed = match directory {
            true => std::fs::create_dir(&candidate),
            false => std::fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&candidate)
                .map(drop),
        };
        match claimed {
            Ok(()) => return Ok(candidate),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(e) => return Err(format!("{}: {e}", candidate.display())),
        }
    }
    unreachable!()
}

/// Where `run` puts the outputs of its job, which writes them to a staging
/// directory first.
pub struct Placement {
    staging: Staging,
    dir: PathBuf,
    /// The file of the job's one output.
    output: Option<PathBuf>,
    /// Whether an output whose name is taken in `dir` gets the name with `-1`,
    /// `-2` and so on added.
    keep_existing: bool,
}

impl Placement {
    pub fn new(output: Option<&Path>, output_dir: Option<PathBuf>) -> Result<Self, String> {
        let keep_existing = output.is_none() && output_dir.is_none();
        let dir = match output {
            Some(output) => output
                .parent()
                .filter(|parent| !parent.as_os_str().is_empty())
                .map(PathBuf::from),
            None => output_dir,
        }
        .unwrap_or_else(|| PathBuf::from("."));
        let (dir, staging) = std::fs::create_dir_all(&dir)
            .and_then(|()| std::path::absolute(&dir))
            .and_then(|dir| {
                let staging = Staging::new_in(&dir)?;
                Ok((dir, staging))
            })
            .map_err(|error| format!("{}: {error}", dir.display()))?;
        let output = output
            .map(std::path::absolute)
            .transpose()
            .map_err(|error| format!("-o: {error}"))?;
        let is_utf8 = |path: &Path| path.to_str().is_some();
        if !is_utf8(staging.path()) || !output.as_deref().is_none_or(is_utf8) {
            return Err("the output path is not valid UTF-8".into());
        }
        Ok(Self {
            staging,
            dir,
            output,
            keep_existing,
        })
    }

    pub fn staging(&self) -> &Path {
        self.staging.path()
    }

    /// Moves the files of a succeeded job's `outputs` out of the staging
    /// directory and points `outputs` at them.
    pub fn place(&self, outputs: &mut Value) -> Result<(), String> {
        let mut files = files(outputs);
        if let Some(target) = &self.output {
            let [file] = files.as_mut_slice() else {
                let count = files.len();
                return Err(format!("-o: the job wrote {count} files; use --output-dir"));
            };
            std::fs::rename(file.as_str().unwrap_or_default(), target)
                .map_err(|e| format!("{}: {e}", target.display()))?;
            **file = json!(target);
            return Ok(());
        }
        let mut claimed: HashMap<OsString, PathBuf> = HashMap::new();
        for file in files {
            let source = PathBuf::from(file.as_str().unwrap_or_default());
            let unexpected = || format!("unexpected output path {}", source.display());
            let mut parts = source
                .strip_prefix(self.staging())
                .map_err(|_| unexpected())?
                .iter()
                .skip(1);
            let top = parts.next().ok_or_else(unexpected)?;
            let rest: PathBuf = parts.collect();
            let target = match (self.keep_existing, rest.as_os_str().is_empty()) {
                (false, true) => self.dir.join(top),
                (false, false) => self.dir.join(top).join(&rest),
                (true, true) => claim(&self.dir, top, false)?,
                (true, false) => match claimed.get(top) {
                    Some(base) => base.join(&rest),
                    None => {
                        let base = claim(&self.dir, top, true)?;
                        claimed.insert(top.to_owned(), base.clone());
                        base.join(&rest)
                    }
                },
            };
            if let Some(parent) = target.parent() {
                std::fs::create_dir_all(parent)
                    .map_err(|e| format!("{}: {e}", parent.display()))?;
            }
            std::fs::rename(&source, &target).map_err(|e| format!("{}: {e}", target.display()))?;
            *file = json!(target);
        }
        Ok(())
    }
}

#[test]
fn placed_files_keep_their_names_under_the_output_directory() {
    let root = tempfile::tempdir().unwrap();
    let dir = root.path().join("out");
    let placement = Placement::new(None, Some(dir.clone())).unwrap();
    let staging = placement.staging();
    std::fs::create_dir_all(staging.join("job/frames")).unwrap();
    std::fs::write(staging.join("job/video.webm"), b"v").unwrap();
    std::fs::write(staging.join("job/frames/0.png"), b"f").unwrap();
    let mut outputs = json!([
        {"type": "video", "file": staging.join("job/video.webm")},
        {"type": "images", "items": [{"file": staging.join("job/frames/0.png")}]},
    ]);
    placement.place(&mut outputs).unwrap();
    assert_eq!(outputs[0]["file"], json!(dir.join("video.webm")));
    assert_eq!(
        outputs[1]["items"][0]["file"],
        json!(dir.join("frames").join("0.png"))
    );
    assert_eq!(std::fs::read(dir.join("video.webm")).unwrap(), b"v");
    assert_eq!(std::fs::read(dir.join("frames/0.png")).unwrap(), b"f");
}
