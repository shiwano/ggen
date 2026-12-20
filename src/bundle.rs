use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File},
    io::{self, Read, Seek, SeekFrom},
    path::{Component, Path, PathBuf},
    time::Duration,
};

pub fn default_manifest() -> String {
    format!(
        "https://github.com/shiwano/ggen/releases/download/v{}/manifest.json",
        env!("CARGO_PKG_VERSION")
    )
}

/** The SHA-256 of the archive a `<platform>-<backend>` directory was extracted from. */
pub const ARCHIVE_DIGEST: &str = ".archive-sha256";
pub const PLATFORMS: [&str; 4] = [
    "linux-x86_64",
    "linux-arm64",
    "windows-x86_64",
    "darwin-arm64",
];
pub const BACKENDS: [&str; 5] = ["cpu", "cuda", "rocm", "vulkan", "metal"];

pub fn platform() -> String {
    let os = match std::env::consts::OS {
        "macos" => "darwin",
        os => os,
    };
    let arch = match std::env::consts::ARCH {
        "aarch64" => "arm64",
        arch => arch,
    };
    format!("{os}-{arch}")
}

fn get(url: &str) -> Result<impl Read, String> {
    if !url.starts_with("https://") && !url.starts_with("http://") {
        return Err(format!("{url}: not an HTTP URL"));
    }
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_connect(Some(Duration::from_secs(15)))
        .timeout_recv_response(Some(Duration::from_secs(30)))
        .timeout_per_read(Some(Duration::from_secs(30)))
        .build()
        .new_agent();
    let response = agent.get(url).call().map_err(|e| format!("{url}: {e}"))?;
    Ok(response.into_body().into_reader())
}

pub fn read_manifest(source: &str) -> Result<Value, String> {
    let mut text = String::new();
    if source.contains("://") {
        get(source)?
            .read_to_string(&mut text)
            .map_err(|e| format!("{source}: {e}"))?;
    } else {
        text = fs::read_to_string(source).map_err(|e| format!("{source}: {e}"))?;
    }
    serde_json::from_str(&text).map_err(|e| format!("{source}: {e}"))
}

/// Whether `name` is a version: `<major>.<minor>.<patch>`, optionally followed by `-` or `+` and
/// ASCII letters, digits, `.`, `-` and `+`.
pub fn is_version(name: &str) -> bool {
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

/// `<binary_dir>/<version>`, the directory of the binaries of the version of `manifest`.
pub fn version_dir(manifest: &Value, binary_dir: &Path) -> Result<PathBuf, String> {
    match manifest["version"].as_str() {
        Some(version) if is_version(version) => Ok(binary_dir.join(version)),
        _ => Err(format!(
            "the manifest's version {} is not a version",
            manifest["version"]
        )),
    }
}

/// Takes `<binary_dir>/.bundle.lock`, held until the returned file is dropped; waits while another
/// process holds it.
pub fn lock(binary_dir: &Path) -> Result<File, String> {
    let path = binary_dir.join(".bundle.lock");
    let error = |e: io::Error| format!("{}: {e}", path.display());
    fs::create_dir_all(binary_dir).map_err(error)?;
    let file = match fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(&path)
    {
        Err(e) if e.kind() == io::ErrorKind::PermissionDenied => File::open(&path),
        opened => opened,
    }
    .map_err(error)?;
    match file.try_lock() {
        Ok(()) => return Ok(file),
        Err(fs::TryLockError::WouldBlock) => {}
        Err(fs::TryLockError::Error(e)) => return Err(error(e)),
    }
    eprintln!(
        "waiting for another ggen bundle in {}",
        binary_dir.display()
    );
    file.lock().map_err(error)?;
    Ok(file)
}

/// The `manifest.json` in `binary_dir` when it parses, refused when it names another version.
fn saved_manifest(
    text: &str,
    manifest: &Value,
    binary_dir: &Path,
) -> Result<Option<Value>, String> {
    let Some(saved) = serde_json::from_str::<Value>(text)
        .ok()
        .filter(|saved| saved["archives"].is_object())
    else {
        return Ok(None);
    };
    if saved["version"] != manifest["version"] {
        return Err(format!(
            "{} holds the binaries of ggen {}, not {}; use another --binary-dir",
            binary_dir.display(),
            saved["version"].as_str().unwrap_or_default(),
            manifest["version"].as_str().unwrap_or_default()
        ));
    }
    Ok(Some(saved))
}

/// Replaces `<binary_dir>/manifest.json` with what `update` returns for it, in one rename.
/// Returns whether there was no readable manifest before.
fn update_manifest(
    manifest: &Value,
    binary_dir: &Path,
    update: impl FnOnce(Option<Value>) -> Option<Value>,
) -> Result<bool, String> {
    let path = binary_dir.join("manifest.json");
    let error = |e: io::Error| format!("{}: {e}", path.display());
    let text = fs::read_to_string(&path).unwrap_or_default();
    let saved = saved_manifest(&text, manifest, binary_dir)?;
    let created = saved.is_none();
    let Some(written) = update(saved) else {
        return Ok(false);
    };
    fs::create_dir_all(binary_dir).map_err(error)?;
    let temp = binary_dir.join(format!(".manifest.json.{}", std::process::id()));
    let text = serde_json::to_string_pretty(&written).map_err(|e| e.to_string())? + "\n";
    fs::write(&temp, text).map_err(error)?;
    fs::rename(&temp, &path).map_err(error)?;
    Ok(created)
}

/// Claims `binary_dir` for the version of `manifest` before anything is placed there; returns
/// whether this call made the claim.
pub fn reserve_manifest(manifest: &Value, binary_dir: &Path) -> Result<bool, String> {
    update_manifest(manifest, binary_dir, |saved| {
        saved.is_none().then(|| manifest.clone())
    })
}

/// Withdraws a claim `reserve_manifest` made, unless an archive it lists has been placed.
pub fn withdraw_manifest(binary_dir: &Path) -> Result<(), String> {
    let path = binary_dir.join("manifest.json");
    let saved: Value = fs::read_to_string(&path)
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default();
    let used = saved["archives"].as_object().is_some_and(|archives| {
        archives.iter().any(|(key, entry)| {
            let marker = fs::read_to_string(binary_dir.join(key).join(ARCHIVE_DIGEST));
            marker.is_ok_and(|marker| Some(marker.trim()) == entry["sha256"].as_str())
        })
    });
    if used {
        return Ok(());
    }
    fs::remove_file(&path).map_err(|e| format!("{}: {e}", path.display()))
}

/// Records the entries of `keys` in `<binary_dir>/manifest.json`, keeping its other entries.
pub fn record_manifest(manifest: &Value, keys: &[String], binary_dir: &Path) -> Result<(), String> {
    update_manifest(manifest, binary_dir, |saved| {
        let mut written = saved.unwrap_or_else(|| manifest.clone());
        for key in keys {
            written["archives"][key] = manifest["archives"][key].clone();
        }
        Some(written)
    })
    .map(|_| ())
}

/// Places the archive of `<platform>-<backend>` as `<binary_dir>/<platform>-<backend>/`, unless present.
pub fn install(
    manifest: &Value,
    platform: &str,
    backend: &str,
    binary_dir: &Path,
) -> Result<PathBuf, String> {
    if !PLATFORMS.contains(&platform) {
        return Err(format!(
            "unknown platform {platform}; one of {}",
            PLATFORMS.join(", ")
        ));
    }
    if !BACKENDS.contains(&backend) {
        return Err(format!(
            "unknown backend {backend}; one of {}",
            BACKENDS.join(", ")
        ));
    }
    let key = format!("{platform}-{backend}");
    let dest = binary_dir.join(&key);
    let executable = Path::new("bin").join(if platform.starts_with("windows-") {
        "ggen.exe"
    } else {
        "ggen"
    });
    let entry = &manifest["archives"][&key];
    let (Some(url), Some(expected)) = (entry["url"].as_str(), entry["sha256"].as_str()) else {
        return Err(format!(
            "no archive for {key} in the manifest of {}",
            manifest["version"].as_str().unwrap_or_default()
        ));
    };
    remove_interrupted(binary_dir, &key)?;
    let placed = || -> Result<bool, String> {
        if !dest.join(&executable).is_file() {
            return Ok(false);
        }
        let digest = fs::read_to_string(dest.join(ARCHIVE_DIGEST)).unwrap_or_default();
        if digest.trim().eq_ignore_ascii_case(expected) {
            Ok(true)
        } else {
            Err(format!(
                "{} holds another archive than {url}; remove it",
                dest.display()
            ))
        }
    };
    if placed()? {
        return Ok(dest);
    }
    fs::create_dir_all(binary_dir).map_err(|e| format!("{}: {e}", binary_dir.display()))?;
    let temp = tempfile::Builder::new()
        .prefix(&format!(".{key}-"))
        .tempdir_in(binary_dir)
        .map_err(|e| e.to_string())?;
    let archive = temp.path().join("archive.zip");
    let mut file = File::create(&archive).map_err(|e| e.to_string())?;
    let mut hasher = Sha256::new();
    let mut reader = get(url)?;
    let mut buffer = vec![0; 1 << 16];
    loop {
        let n = reader
            .read(&mut buffer)
            .map_err(|e| format!("{url}: {e}"))?;
        if n == 0 {
            break;
        }
        hasher.update(&buffer[..n]);
        io::Write::write_all(&mut file, &buffer[..n]).map_err(|e| e.to_string())?;
    }
    drop(file);
    let actual = hex(&hasher.finalize());
    if !actual.eq_ignore_ascii_case(expected) {
        return Err(format!("{url}: SHA-256 {actual} does not match {expected}"));
    }
    let extracted = temp.path().join(&key);
    extract(&archive, &extracted)?;
    if !extracted.join(&executable).is_file() {
        return Err(format!("{url}: no {} in the archive", executable.display()));
    }
    fs::write(extracted.join(ARCHIVE_DIGEST), format!("{expected}\n"))
        .map_err(|e| e.to_string())?;
    if let Err(error) = fs::rename(&extracted, &dest)
        && !placed()?
    {
        return Err(format!(
            "{} exists without {}; remove it ({error})",
            dest.display(),
            executable.display()
        ));
    }
    Ok(dest)
}

/// Removes the temporary directories of `key` that an interrupted run left in `binary_dir`.
fn remove_interrupted(binary_dir: &Path, key: &str) -> Result<(), String> {
    let Ok(entries) = fs::read_dir(binary_dir) else {
        return Ok(());
    };
    let prefix = format!(".{key}-");
    for entry in entries.flatten() {
        if entry.file_name().to_string_lossy().starts_with(&prefix) {
            let path = entry.path();
            fs::remove_dir_all(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        }
    }
    Ok(())
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn u16_at(bytes: &[u8], offset: usize) -> u16 {
    u16::from_le_bytes([bytes[offset], bytes[offset + 1]])
}

fn u32_at(bytes: &[u8], offset: usize) -> u32 {
    u32::from_le_bytes(bytes[offset..offset + 4].try_into().unwrap())
}

pub fn extract(archive: &Path, dest: &Path) -> Result<(), String> {
    let fail = |message: &str| format!("{}: {message}", archive.display());
    let io = |e: io::Error| fail(&e.to_string());
    let mut file = File::open(archive).map_err(io)?;
    let len = file.metadata().map_err(io)?.len();
    let tail_len = len.min(65_557);
    let mut tail = vec![0; tail_len as usize];
    file.seek(SeekFrom::End(-(tail_len as i64))).map_err(io)?;
    file.read_exact(&mut tail).map_err(io)?;
    let end = (0..tail.len().saturating_sub(21))
        .rev()
        .find(|&i| tail[i..i + 4] == *b"PK\x05\x06")
        .ok_or_else(|| fail("not a zip archive"))?;
    let count = u16_at(&tail, end + 10);
    let (size, offset) = (u32_at(&tail, end + 12), u32_at(&tail, end + 16));
    if count == u16::MAX || size == u32::MAX || offset == u32::MAX {
        return Err(fail("ZIP64 is not supported"));
    }
    let mut directory = vec![0; size as usize];
    file.seek(SeekFrom::Start(offset.into())).map_err(io)?;
    file.read_exact(&mut directory).map_err(io)?;
    let mut at = 0;
    for _ in 0..count {
        let header = directory
            .get(at..at + 46)
            .filter(|h| h[..4] == *b"PK\x01\x02")
            .ok_or_else(|| fail("broken central directory"))?;
        let method = u16_at(header, 10);
        let compressed = u32_at(header, 20);
        let name_len = u16_at(header, 28) as usize;
        let skip = name_len + u16_at(header, 30) as usize + u16_at(header, 32) as usize;
        let mode = u32_at(header, 38) >> 16;
        let local = u32_at(header, 42);
        let name = directory
            .get(at + 46..at + 46 + name_len)
            .ok_or_else(|| fail("broken central directory"))?;
        let name = String::from_utf8_lossy(name).into_owned();
        at += 46 + skip;
        let relative = Path::new(&name);
        if name.contains('\\')
            || !relative
                .components()
                .all(|c| matches!(c, Component::Normal(_)))
        {
            return Err(fail(&format!("unsafe entry {name}")));
        }
        let target = dest.join(relative);
        if name.ends_with('/') {
            fs::create_dir_all(&target).map_err(io)?;
            continue;
        }
        fs::create_dir_all(target.parent().unwrap()).map_err(io)?;
        let mut local_header = [0; 30];
        file.seek(SeekFrom::Start(local.into())).map_err(io)?;
        file.read_exact(&mut local_header).map_err(io)?;
        let data =
            local as u64 + 30 + u16_at(&local_header, 26) as u64 + u16_at(&local_header, 28) as u64;
        file.seek(SeekFrom::Start(data)).map_err(io)?;
        let body = (&mut file).take(compressed.into());
        let mut out = File::create(&target).map_err(io)?;
        match method {
            0 => io::copy(&mut { body }, &mut out),
            8 => io::copy(&mut flate2::read::DeflateDecoder::new(body), &mut out),
            _ => return Err(fail(&format!("{name}: compression method {method}"))),
        }
        .map_err(io)?;
        #[cfg(unix)]
        if mode & 0o777 != 0 {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&target, fs::Permissions::from_mode(mode & 0o777)).map_err(io)?;
        }
        #[cfg(not(unix))]
        let _ = mode;
    }
    Ok(())
}
