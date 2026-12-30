use std::collections::BTreeMap;
use std::ffi::{OsStr, OsString};
use std::fmt;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::str::FromStr;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};

use crate::error::{Code, Error, ErrorDetail};
use crate::new_id;
use crate::resolver::BinaryOptions;

pub(crate) const RELEASES_URL: &str = "https://github.com/shiwano/ggen/releases/download";
const MANIFEST_NAME: &str = "manifest.json";
pub(crate) const ARCHIVE_DIGEST: &str = ".archive-sha256";
const REDIRECTS: u32 = 5;
const DOWNLOAD_INTERVAL: Duration = Duration::from_millis(250);
const IDLE_TIMEOUT: Duration = Duration::from_secs(60);

/// A backend of the ggen binary.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Backend {
    Cpu,
    Cuda,
    Rocm,
    Vulkan,
    Metal,
}

impl Backend {
    pub const ALL: [Backend; 5] = [
        Backend::Cpu,
        Backend::Cuda,
        Backend::Rocm,
        Backend::Vulkan,
        Backend::Metal,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Backend::Cpu => "cpu",
            Backend::Cuda => "cuda",
            Backend::Rocm => "rocm",
            Backend::Vulkan => "vulkan",
            Backend::Metal => "metal",
        }
    }
}

impl fmt::Display for Backend {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for Backend {
    type Err = Error;

    fn from_str(name: &str) -> Result<Self, Error> {
        Backend::ALL
            .into_iter()
            .find(|b| b.as_str() == name)
            .ok_or_else(|| {
                Error::new(
                    Code::InputInvalid,
                    "backend: one of auto, cpu, cuda, rocm, vulkan, metal",
                )
                .with_field("backend")
            })
    }
}

/// A platform of the binaries [`GGen::bundle`](crate::GGen::bundle) writes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Platform {
    LinuxX86_64,
    LinuxArm64,
    WindowsX86_64,
    DarwinArm64,
}

impl Platform {
    pub fn as_str(self) -> &'static str {
        match self {
            Platform::LinuxX86_64 => "linux-x86_64",
            Platform::LinuxArm64 => "linux-arm64",
            Platform::WindowsX86_64 => "windows-x86_64",
            Platform::DarwinArm64 => "darwin-arm64",
        }
    }
}

impl fmt::Display for Platform {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// The backends `auto` tries, in order.
pub(crate) const AUTO_ORDER: [Backend; 4] =
    [Backend::Cuda, Backend::Rocm, Backend::Vulkan, Backend::Cpu];

/// A device of a backend, as `ggen devices` lists it.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Device {
    pub backend: Backend,
    pub index: u32,
    pub name: String,
    /// In bytes.
    #[serde(default)]
    pub memory_total: u64,
}

/// The progress of downloading the binary of `backend`, in bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DownloadProgress {
    pub backend: Backend,
    pub completed: u64,
    pub total: u64,
}

pub(crate) type OnDownload = Arc<dyn Fn(&DownloadProgress) + Send + Sync>;

/// A failure while resolving the binary: an [`Error`], or another failure that becomes
/// [`Code::BinaryUnavailable`] with the context of where it happened.
#[derive(Debug)]
pub(crate) enum Fail {
    GGen(Error),
    Other(String),
}

impl Fail {
    pub(crate) fn message(&self) -> &str {
        match self {
            Fail::GGen(e) => &e.message,
            Fail::Other(message) => message,
        }
    }

    pub(crate) fn unavailable(self, context: &str) -> Error {
        match self {
            Fail::GGen(e) => e,
            Fail::Other(message) => {
                Error::new(Code::BinaryUnavailable, format!("{context}: {message}"))
            }
        }
    }
}

impl From<Error> for Fail {
    fn from(e: Error) -> Self {
        Fail::GGen(e)
    }
}

impl From<io::Error> for Fail {
    fn from(e: io::Error) -> Self {
        Fail::Other(e.to_string())
    }
}

pub(crate) fn unavailable(message: impl Into<String>) -> Fail {
    Fail::GGen(Error::new(Code::BinaryUnavailable, message))
}

#[derive(Clone, Debug, Default)]
pub(crate) struct Manifest {
    pub(crate) version: String,
    pub(crate) archives: BTreeMap<String, Entry>,
    pub(crate) probes: BTreeMap<String, Entry>,
}

#[derive(Clone, Debug)]
pub(crate) struct Entry {
    pub(crate) url: String,
    pub(crate) sha256: String,
    pub(crate) size: f64,
}

pub(crate) fn platform() -> Result<&'static str, Error> {
    match (std::env::consts::OS, std::env::consts::ARCH) {
        ("linux", "x86_64") => Ok("linux-x86_64"),
        ("linux", "aarch64") => Ok("linux-arm64"),
        ("windows", "x86_64") => Ok("windows-x86_64"),
        ("windows", "aarch64") => Ok("windows-arm64"),
        ("macos", "x86_64") => Ok("darwin-x86_64"),
        ("macos", "aarch64") => Ok("darwin-arm64"),
        (os, arch) => Err(Error::new(
            Code::BinaryUnavailable,
            format!("unsupported platform {os}-{arch}"),
        )),
    }
}

/// The platform's lightest binary, for a session that runs no engine.
pub(crate) fn relay_backend(platform: &str) -> Backend {
    if platform == "darwin-arm64" {
        Backend::Metal
    } else {
        Backend::Cpu
    }
}

/// The default `binaryDir`, with the environment read through `env`.
pub(crate) fn default_binary_dir(env: impl Fn(&str) -> Option<OsString>) -> Result<PathBuf, Error> {
    let set = |name: &str| env(name).filter(|value| !value.is_empty());
    if let Some(dir) = set("GGEN_BINARY_DIR") {
        return Ok(PathBuf::from(dir));
    }
    let base = match set("XDG_CACHE_HOME") {
        Some(dir) => PathBuf::from(dir),
        None => {
            let home =
                set(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).ok_or_else(|| {
                    Error::new(
                        Code::BinaryUnavailable,
                        "no home directory for the default binaryDir",
                    )
                })?;
            PathBuf::from(home).join(".cache")
        }
    };
    Ok(base.join("ggen").join("bin"))
}

/// Whether `name` is `<major>.<minor>.<patch>`, optionally followed by `-` or `+` and ASCII
/// letters, digits, `.`, `-` and `+`.
fn is_version(name: &str) -> bool {
    let end = name.find(['-', '+']).unwrap_or(name.len());
    let (core, rest) = name.split_at(end);
    let parts: Vec<&str> = core.split('.').collect();
    parts.len() == 3
        && parts
            .iter()
            .all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()))
        && (rest.is_empty()
            || rest.len() > 1
                && rest
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b".-+".contains(&b)))
}

/// Removes the directories of the other versions in `root`, ignoring a failure to remove one.
pub(crate) fn prune_versions(root: &Path, version: &str) {
    for entry in std::fs::read_dir(root).into_iter().flatten().flatten() {
        let name = entry.file_name();
        let Some(name) = name.to_str() else { continue };
        if name != version && is_version(name) && entry.file_type().is_ok_and(|t| t.is_dir()) {
            let _ = std::fs::remove_dir_all(entry.path());
        }
    }
}

const ABANDONED: Duration = Duration::from_secs(60 * 60);

/// Removes the temporary directories of downloads to `binary_dir` that wrote nothing for an hour,
/// ignoring a failure.
pub(crate) fn remove_abandoned(binary_dir: &Path, platform: &str) {
    let prefix = format!(".{platform}-");
    let modified = |path: &Path| std::fs::metadata(path).and_then(|m| m.modified()).ok();
    for entry in std::fs::read_dir(binary_dir)
        .into_iter()
        .flatten()
        .flatten()
    {
        let name = entry.file_name();
        if !name.to_str().is_some_and(|name| name.starts_with(&prefix))
            || !entry.file_type().is_ok_and(|t| t.is_dir())
        {
            continue;
        }
        let dir = entry.path();
        let last = modified(&dir).max(modified(&dir.join("archive.zip")));
        if last.is_some_and(|last| last.elapsed().is_ok_and(|idle| idle > ABANDONED)) {
            let _ = std::fs::remove_dir_all(dir);
        }
    }
}

pub(crate) fn executable(binary_dir: &Path, platform: &str, backend: Backend) -> PathBuf {
    let name = if cfg!(windows) { "ggen.exe" } else { "ggen" };
    binary_dir
        .join(format!("{platform}-{backend}"))
        .join("bin")
        .join(name)
}

pub(crate) fn parse_manifest(text: &[u8], origin: &str) -> Result<Manifest, String> {
    let shape: Value = serde_json::from_slice(text).map_err(|e| format!("{origin}: {e}"))?;
    let (Some(version), Some(archives)) = (
        shape.get("version").and_then(Value::as_str),
        shape.get("archives").and_then(Value::as_object),
    ) else {
        return Err(format!("{origin}: not a manifest"));
    };
    let entries = |raw: Option<&serde_json::Map<String, Value>>| {
        let mut entries = BTreeMap::new();
        for (key, entry) in raw.into_iter().flatten() {
            let url = entry.get("url").and_then(Value::as_str);
            let sha256 = entry.get("sha256").and_then(Value::as_str);
            let size = entry.get("size").and_then(Value::as_f64);
            match (url, sha256, size) {
                (Some(url), Some(sha256), Some(size))
                    if is_hex_digest(sha256)
                        && size > 0.0
                        && (url.starts_with("http://") || url.starts_with("https://")) =>
                {
                    entries.insert(
                        key.clone(),
                        Entry {
                            url: url.into(),
                            sha256: sha256.into(),
                            size,
                        },
                    );
                }
                _ => return Err(format!("{origin}: invalid entry {key}")),
            }
        }
        Ok(entries)
    };
    Ok(Manifest {
        version: version.into(),
        archives: entries(Some(archives))?,
        probes: entries(shape.get("probes").and_then(Value::as_object))?,
    })
}

fn is_hex_digest(text: &str) -> bool {
    text.len() == 64 && text.bytes().all(|b| b.is_ascii_hexdigit())
}

fn readable(text: &[u8]) -> bool {
    parse_manifest(text, MANIFEST_NAME).is_ok()
}

/// `<binaryDir>/manifest.json`, or `None` when it is absent or unreadable; one of another version
/// is refused.
pub(crate) fn saved_manifest(binary_dir: &Path, version: &str) -> Result<Option<Manifest>, Error> {
    let Ok(text) = std::fs::read(binary_dir.join(MANIFEST_NAME)) else {
        return Ok(None);
    };
    let Ok(manifest) = parse_manifest(&text, MANIFEST_NAME) else {
        return Ok(None);
    };
    if manifest.version != version {
        return Err(Error::new(
            Code::BinaryUnavailable,
            format!(
                "{} holds the binaries of ggen {}, not {version}; use another binaryDir",
                binary_dir.display(),
                manifest.version
            ),
        ));
    }
    Ok(Some(manifest))
}

/// The manifest of the release of `version`, saved as `<binaryDir>/manifest.json` when none is
/// there.
pub(crate) fn release_manifest(
    binary_dir: &Path,
    version: &str,
    releases: &str,
    cancel: &AtomicBool,
) -> Result<Manifest, Fail> {
    let url = format!("{releases}/v{version}/{MANIFEST_NAME}");
    let mut text = Vec::new();
    let manifest = http_get(&url, IDLE_TIMEOUT, cancel, |chunk| {
        text.extend_from_slice(chunk);
        Ok(())
    })
    .and_then(|()| parse_manifest(&text, &url))
    .and_then(|m| {
        if m.version == version {
            Ok(m)
        } else {
            Err(format!("version {}, expected {version}", m.version))
        }
    })
    .map_err(|e| unavailable(format!("{url}: {e}")))?;
    save_manifest(binary_dir, &text)?;
    saved_manifest(binary_dir, version)?;
    Ok(manifest)
}

/// Writes `text` as `<binaryDir>/manifest.json` unless a readable one is there.
fn save_manifest(binary_dir: &Path, text: &[u8]) -> io::Result<()> {
    let path = binary_dir.join(MANIFEST_NAME);
    if std::fs::read(&path).is_ok_and(|current| readable(&current)) {
        return Ok(());
    }
    std::fs::create_dir_all(binary_dir)?;
    let temp = binary_dir.join(format!(".{MANIFEST_NAME}.{}", new_id()));
    std::fs::write(&temp, text)?;
    std::fs::rename(&temp, &path).inspect_err(|_| {
        let _ = std::fs::remove_file(&temp);
    })
}

pub(crate) async fn check_version(binary: &Path, version: &str) -> Result<(), Fail> {
    let out = run(binary, &["--version"], &[]).await?;
    let text = String::from_utf8_lossy(&out);
    let actual = text.split_whitespace().last().unwrap_or_default();
    if actual != version {
        return Err(unavailable(format!(
            "{} is ggen {actual}, not {version}; use another binaryDir",
            binary.display()
        )));
    }
    Ok(())
}

/// Runs `binary` with `env` set, or removed where it is `None`, and gives its stdout, or the
/// error it printed there.
pub(crate) async fn run(
    binary: &Path,
    args: &[impl AsRef<OsStr>],
    env: &[(&str, Option<&str>)],
) -> Result<Vec<u8>, Error> {
    let command = std::iter::once(binary.display().to_string())
        .chain(
            args.iter()
                .map(|a| a.as_ref().to_string_lossy().into_owned()),
        )
        .collect::<Vec<_>>()
        .join(" ");
    let mut process = tokio::process::Command::new(binary);
    process
        .args(args)
        .stdin(std::process::Stdio::null())
        .kill_on_drop(true);
    for (name, value) in env {
        match value {
            Some(value) => process.env(name, value),
            None => process.env_remove(name),
        };
    }
    let output = process
        .output()
        .await
        .map_err(|e| Error::new(Code::ProcessExited, format!("{command}: {e}")))?;
    if output.status.success() {
        return Ok(output.stdout);
    }
    let tail = &output.stderr[output.stderr.len().saturating_sub(8192)..];
    let stderr = String::from_utf8_lossy(tail).into_owned();
    #[derive(Deserialize)]
    struct Printed {
        error: Option<ErrorDetail>,
    }
    if let Ok(Printed { error: Some(error) }) = serde_json::from_slice(&output.stdout) {
        return Err(ErrorDetail::into_error(Some(error)).with_stderr(stderr));
    }
    let code = output.status.code().unwrap_or(-1);
    Err(
        Error::new(Code::ProcessExited, format!("{command} exited with {code}"))
            .with_stderr(stderr),
    )
}

/// Runs `ggen bundle` with `runner`, taking the archives from the release manifest at `releases`.
pub(crate) async fn place_binaries(
    runner: &Path,
    binary_dir: &Path,
    platform: &str,
    backends: &[Backend],
    releases: &str,
) -> Result<(), Error> {
    let mut args: Vec<OsString> = vec![
        "bundle".into(),
        "--binary-dir".into(),
        binary_dir.into(),
        "--platform".into(),
        platform.into(),
    ];
    for backend in backends {
        args.extend(["--backend".into(), backend.as_str().into()]);
    }
    args.extend([
        "--manifest".into(),
        format!("{releases}/v{}/{MANIFEST_NAME}", crate::SERVER_VERSION).into(),
    ]);
    match run(runner, &args, &[]).await {
        Ok(_) => Ok(()),
        Err(Error {
            message,
            stderr: Some(stderr),
            ..
        }) => {
            let message = match stderr.trim().lines().last() {
                Some(last) => last.strip_prefix("Error: ").unwrap_or(last).to_owned(),
                None => message,
            };
            Err(Error::new(Code::BinaryUnavailable, message).with_stderr(stderr))
        }
        Err(e) => Err(e),
    }
}

pub(crate) async fn devices(binary: &Path) -> Result<Vec<Device>, Fail> {
    parse_devices(&run(binary, &["devices"], &[]).await?)
}

pub(crate) async fn probe_devices(probe: &Path) -> Result<Vec<Device>, Fail> {
    parse_devices(&run(probe, &[] as &[&str], &[]).await?)
}

fn parse_devices(text: &[u8]) -> Result<Vec<Device>, Fail> {
    #[derive(Deserialize)]
    struct Listed {
        devices: Option<Vec<Device>>,
    }
    let listed: Listed = serde_json::from_slice(text).map_err(|e| Fail::Other(e.to_string()))?;
    listed
        .devices
        .ok_or_else(|| Fail::Other("no devices in the output".into()))
}

pub(crate) fn probe_path(binary_dir: &Path, platform: &str, entry: &Entry) -> PathBuf {
    let mut name = entry.sha256.to_ascii_lowercase();
    if cfg!(windows) {
        name.push_str(".exe");
    }
    binary_dir.join(format!("{platform}-probe")).join(name)
}

/// Downloads ggen-probe unless it is there.
pub(crate) fn ensure_probe(
    binary_dir: &Path,
    platform: &str,
    entry: &Entry,
    cancel: &AtomicBool,
) -> Result<PathBuf, Fail> {
    let path = probe_path(binary_dir, platform, entry);
    if path.exists() {
        return Ok(path);
    }
    let dir = path.parent().expect("a probe has a directory");
    std::fs::create_dir_all(dir)?;
    let temp = dir.join(format!(".{}", new_id()));
    let placed = fetch_archive(entry, &temp, IDLE_TIMEOUT, cancel, |_| {})
        .map_err(|f| Fail::GGen(f.unavailable(&entry.url)))
        .and_then(|()| Ok(set_executable(&temp)?))
        .and_then(|()| match std::fs::rename(&temp, &path) {
            Err(e) if !path.exists() => Err(e.into()),
            _ => Ok(()),
        });
    let _ = std::fs::remove_file(&temp);
    placed.map(|()| path)
}

fn set_executable(path: &Path) -> io::Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755))?;
    }
    #[cfg(not(unix))]
    let _ = path;
    Ok(())
}

fn recorded_digest(dir: &Path) -> String {
    std::fs::read_to_string(dir.join(ARCHIVE_DIGEST))
        .map(|text| text.trim().to_ascii_lowercase())
        .unwrap_or_default()
}

pub(crate) fn holds_digest(dir: &Path, sha256: &str) -> Option<bool> {
    std::fs::read_to_string(dir.join(ARCHIVE_DIGEST))
        .ok()
        .map(|text| text.trim().eq_ignore_ascii_case(sha256))
}

pub(crate) fn install(
    source: &Manifest,
    binary_dir: &Path,
    platform: &str,
    backend: Backend,
    options: &BinaryOptions,
    cancel: &AtomicBool,
) -> Result<(), Fail> {
    let key = format!("{platform}-{backend}");
    let entry = source.archives.get(&key).ok_or_else(|| {
        unavailable(format!(
            "no archive for {key} in the manifest of {}",
            source.version
        ))
    })?;
    let dest = binary_dir.join(&key);
    std::fs::create_dir_all(binary_dir)?;
    let temp = binary_dir.join(format!(".{key}-{}", new_id()));
    std::fs::create_dir(&temp)?;
    let temp = RemoveOnDrop(temp);
    install_into(entry, &temp.0, &dest, platform, backend, options, cancel)
}

/// Removes the directory, also when `on_download` panics.
struct RemoveOnDrop(PathBuf);

impl Drop for RemoveOnDrop {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn install_into(
    entry: &Entry,
    temp: &Path,
    dest: &Path,
    platform: &str,
    backend: Backend,
    options: &BinaryOptions,
    cancel: &AtomicBool,
) -> Result<(), Fail> {
    let key = format!("{platform}-{backend}");
    let archive = temp.join("archive.zip");
    let total = entry.size as u64;
    let idle_timeout = options.idle_timeout.unwrap_or(IDLE_TIMEOUT);
    fetch_archive(entry, &archive, idle_timeout, cancel, |completed| {
        if let Some(on_download) = &options.on_download {
            on_download(&DownloadProgress {
                backend,
                completed,
                total,
            });
        }
    })
    .and_then(|()| extract(&archive, &temp.join(&key)).map_err(Fail::Other))
    .map_err(|f| Fail::GGen(f.unavailable(&entry.url)))?;
    let exe = executable(temp, platform, backend);
    if !exe.exists() {
        return Err(unavailable(format!(
            "{}: no ggen executable in the archive",
            entry.url
        )));
    }
    set_executable(&exe)?;
    std::fs::write(
        temp.join(&key).join(ARCHIVE_DIGEST),
        format!("{}\n", entry.sha256),
    )?;
    if let Err(e) = std::fs::rename(temp.join(&key), dest) {
        let binary_dir = dest.parent().expect("dest is in binaryDir");
        if !executable(binary_dir, platform, backend).exists() {
            return Err(unavailable(format!(
                "{} exists without the ggen executable; remove it ({e})",
                dest.display()
            )));
        }
        if recorded_digest(dest) != entry.sha256.to_ascii_lowercase() {
            return Err(unavailable(format!(
                "{} holds another archive than {}; remove it",
                dest.display(),
                entry.url
            )));
        }
    }
    Ok(())
}

fn fetch_archive(
    entry: &Entry,
    path: &Path,
    idle_timeout: Duration,
    cancel: &AtomicBool,
    mut progress: impl FnMut(u64),
) -> Result<(), Fail> {
    let mut file = std::fs::File::create(path)?;
    let mut digest = Sha256::new();
    let mut completed = 0u64;
    let mut reported: Option<Instant> = None;
    let mut reported_bytes = 0u64;
    http_get(&entry.url, idle_timeout, cancel, |chunk| {
        digest.update(chunk);
        file.write_all(chunk)?;
        completed += chunk.len() as u64;
        if reported.is_none_or(|r| r.elapsed() >= DOWNLOAD_INTERVAL) {
            reported = Some(Instant::now());
            reported_bytes = completed;
            progress(completed);
        }
        Ok(())
    })
    .map_err(Fail::Other)?;
    if reported_bytes != completed {
        progress(completed);
    }
    file.sync_all()?;
    let actual = hex(&digest.finalize());
    if actual != entry.sha256.to_ascii_lowercase() {
        return Err(unavailable(format!(
            "{}: SHA-256 {actual} does not match {}",
            entry.url, entry.sha256
        )));
    }
    Ok(())
}

pub(crate) fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn agent() -> &'static ureq::Agent {
    static AGENT: OnceLock<ureq::Agent> = OnceLock::new();
    AGENT.get_or_init(|| {
        ureq::Agent::config_builder()
            .timeout_connect(Some(Duration::from_secs(30)))
            .max_redirects(REDIRECTS)
            .http_status_as_error(false)
            .build()
            .into()
    })
}

/// Passes the body of a successful GET to `sink` in chunks, following redirects. It fails once it
/// receives nothing for `idle_timeout`.
fn http_get(
    url: &str,
    idle_timeout: Duration,
    cancel: &AtomicBool,
    mut sink: impl FnMut(&[u8]) -> io::Result<()>,
) -> Result<(), String> {
    let response = agent()
        .get(url)
        .config()
        .timeout_recv_response(Some(idle_timeout))
        .timeout_per_read(Some(idle_timeout))
        .build()
        .call()
        .map_err(|e| e.to_string())?;
    let status = response.status().as_u16();
    if !(200..300).contains(&status) {
        return Err(format!("HTTP {status}"));
    }
    let mut body = response.into_body().into_reader();
    let mut buf = vec![0; 64 << 10];
    loop {
        if cancel.load(Ordering::Relaxed) {
            return Err("cancelled".into());
        }
        let n = body.read(&mut buf).map_err(|e| e.to_string())?;
        if n == 0 {
            return Ok(());
        }
        sink(&buf[..n]).map_err(|e| e.to_string())?;
    }
}

fn extract(archive: &Path, dest: &Path) -> Result<(), String> {
    let context = |e: &dyn fmt::Display| format!("{}: {e}", archive.display());
    let file = std::fs::File::open(archive).map_err(|e| context(&e))?;
    let mut zip = zip::ZipArchive::new(file).map_err(|e| context(&e))?;
    for i in 0..zip.len() {
        let mut entry = zip.by_index(i).map_err(|e| context(&e))?;
        let name = entry.name().map_err(|e| context(&e))?.into_owned();
        let parts: Vec<&str> = name.split('/').collect();
        if name.contains('\\')
            || name.starts_with('/')
            || parts.iter().any(|p| *p == ".." || p.contains(':'))
        {
            return Err(context(&format!("unsafe entry {name}")));
        }
        let target = parts
            .iter()
            .fold(dest.to_path_buf(), |path, p| path.join(p));
        let failed = |e: io::Error| context(&format!("{name}: {e}"));
        if name.ends_with('/') {
            std::fs::create_dir_all(&target).map_err(failed)?;
            continue;
        }
        if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent).map_err(failed)?;
        }
        let mode = entry.unix_mode().map_or(0, |mode| mode & 0o777);
        let mut out = std::fs::File::create(&target).map_err(failed)?;
        io::copy(&mut entry, &mut out).map_err(failed)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = if mode == 0 { 0o644 } else { mode };
            std::fs::set_permissions(&target, std::fs::Permissions::from_mode(mode))
                .map_err(failed)?;
        }
        #[cfg(not(unix))]
        let _ = mode;
    }
    Ok(())
}

/// Runs `f` on a thread of its own, which the runtime does not wait for at shutdown; dropping the
/// future sets the flag `f` is given.
pub(crate) async fn blocking<T: Send + 'static>(
    f: impl FnOnce(&AtomicBool) -> T + Send + 'static,
) -> T {
    struct SetOnDrop(Arc<AtomicBool>);
    impl Drop for SetOnDrop {
        fn drop(&mut self) {
            self.0.store(true, Ordering::Relaxed);
        }
    }
    let cancel = Arc::new(AtomicBool::new(false));
    let _guard = SetOnDrop(cancel.clone());
    let (done, result) = tokio::sync::oneshot::channel();
    std::thread::spawn(move || {
        let _ = done.send(std::panic::catch_unwind(std::panic::AssertUnwindSafe(
            || f(&cancel),
        )));
    });
    match result.await {
        Ok(Ok(value)) => value,
        Ok(Err(panic)) => std::panic::resume_unwind(panic),
        Err(_) => unreachable!("the thread sends its result"),
    }
}
