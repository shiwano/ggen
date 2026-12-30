use std::path::PathBuf;
use std::sync::atomic::Ordering;
use std::time::Duration;

use crate::SERVER_VERSION;
use crate::binary::{
    AUTO_ORDER, Backend, Device, Entry, Fail, Manifest, OnDownload, RELEASES_URL, blocking,
    check_version, default_binary_dir, devices, ensure_probe, executable, holds_digest, install,
    platform, probe_devices, probe_path, prune_versions, relay_backend, release_manifest,
    remove_abandoned, saved_manifest, unavailable,
};
use crate::error::{Code, Error};

#[derive(Clone, Default)]
pub(crate) struct BinaryOptions {
    pub(crate) binary_dir: Option<PathBuf>,
    pub(crate) prune_binaries: bool,
    pub(crate) download: bool,
    pub(crate) on_download: Option<OnDownload>,
    pub(crate) releases: Option<String>,
    /// How long a download of an archive may receive nothing, 60 seconds by default.
    pub(crate) idle_timeout: Option<Duration>,
}

#[derive(Debug)]
pub(crate) struct Resolved {
    pub(crate) path: PathBuf,
    pub(crate) backend: Backend,
}

/// Chooses the backend and makes its binary ready, for one call.
struct Resolver {
    root: PathBuf,
    binary_dir: PathBuf,
    prune_binaries: bool,
    download: bool,
    on_download: Option<OnDownload>,
    releases: String,
    idle_timeout: Option<Duration>,
    version: &'static str,
    platform: &'static str,
    merged: Option<Manifest>,
}

enum Lister {
    Backend(Backend),
    Probe(Entry),
}

impl Resolver {
    fn new(o: BinaryOptions) -> Result<Self, Error> {
        let root = match o.binary_dir {
            Some(dir) => dir,
            None => default_binary_dir(|name| std::env::var_os(name))?,
        };
        Ok(Self {
            binary_dir: root.join(SERVER_VERSION),
            root,
            prune_binaries: o.prune_binaries,
            download: o.download,
            on_download: o.on_download,
            releases: o.releases.unwrap_or_else(|| RELEASES_URL.into()),
            idle_timeout: o.idle_timeout,
            version: SERVER_VERSION,
            platform: platform()?,
            merged: None,
        })
    }

    fn options(&self, download: bool) -> BinaryOptions {
        BinaryOptions {
            binary_dir: Some(self.root.clone()),
            prune_binaries: self.prune_binaries,
            download,
            on_download: if download {
                self.on_download.clone()
            } else {
                None
            },
            releases: Some(self.releases.clone()),
            idle_timeout: self.idle_timeout,
        }
    }

    fn unavailable(&self, fail: Fail) -> Error {
        fail.unavailable(&self.binary_dir.display().to_string())
    }

    fn known(&self) -> Result<Option<Manifest>, Error> {
        saved_manifest(&self.binary_dir, self.version)
    }

    async fn merged_manifest(&mut self) -> Result<Manifest, Fail> {
        if let Some(merged) = &self.merged {
            return Ok(merged.clone());
        }
        let (dir, version, releases) =
            (self.binary_dir.clone(), self.version, self.releases.clone());
        let release =
            blocking(move |cancel| release_manifest(&dir, version, &releases, cancel)).await?;
        let saved = self.known()?;
        let mut merged = Manifest {
            version: self.version.into(),
            ..Manifest::default()
        };
        for source in [Some(release), saved].into_iter().flatten() {
            merged.archives.extend(source.archives);
            merged.probes.extend(source.probes);
        }
        self.merged = Some(merged.clone());
        Ok(merged)
    }

    async fn choose(&mut self, backend: Option<Backend>) -> Result<Resolved, Fail> {
        if self.download {
            let (dir, platform) = (self.binary_dir.clone(), self.platform);
            blocking(move |_| remove_abandoned(&dir, platform)).await;
        }
        let backend = match backend {
            Some(backend) => backend,
            None => {
                let (mut chosen, missing) = match self.detect(false).await {
                    Ok(found) => found,
                    Err(e) if !self.download => return Err(e),
                    Err(_) => self.detect(true).await?,
                };
                if missing {
                    self.merged_manifest().await?;
                    chosen = self.detect(true).await?.0;
                }
                chosen
            }
        };
        let path = self.ensure(backend).await?;
        Ok(Resolved { path, backend })
    }

    async fn ensure(&mut self, backend: Backend) -> Result<PathBuf, Fail> {
        let path = executable(&self.binary_dir, self.platform, backend);
        let key = format!("{}-{backend}", self.platform);
        if path.exists() {
            let expected = self
                .known()?
                .and_then(|m| m.archives.get(&key).map(|e| e.sha256.clone()));
            match expected.and_then(|sha256| holds_digest(&self.binary_dir.join(&key), &sha256)) {
                None => check_version(&path, self.version).await?,
                Some(false) => {
                    return Err(unavailable(format!(
                        "{} holds another archive than the manifest of {}; remove it",
                        self.binary_dir.join(&key).display(),
                        self.version
                    )));
                }
                Some(true) => {}
            }
            return Ok(path);
        }
        if !self.download {
            return Err(unavailable(format!(
                "{} not found and download is false",
                path.display()
            )));
        }
        let mut source = self.known()?.unwrap_or_default();
        if !source.archives.contains_key(&key) {
            source = self.merged_manifest().await?;
        }
        let (dir, platform, options) = (self.binary_dir.clone(), self.platform, self.options(true));
        let (root, version) = (self.prune_binaries.then(|| self.root.clone()), self.version);
        blocking(move |cancel| {
            install(&source, &dir, platform, backend, &options, cancel)?;
            if let Some(root) = root
                && !cancel.load(Ordering::Relaxed)
            {
                prune_versions(&root, version);
            }
            Ok::<(), Fail>(())
        })
        .await?;
        Ok(path)
    }

    fn installed(&self) -> Vec<Backend> {
        let prefix = format!("{}-", self.platform);
        let mut found = Vec::new();
        for entry in std::fs::read_dir(&self.binary_dir).into_iter().flatten() {
            let Ok(entry) = entry else { continue };
            let name = entry.file_name();
            let backend = name
                .to_str()
                .and_then(|name| name.strip_prefix(&prefix))
                .and_then(|backend| backend.parse::<Backend>().ok());
            if let Some(backend) = backend
                && executable(&self.binary_dir, self.platform, backend).exists()
            {
                found.push(backend);
            }
        }
        found
    }

    /// The backend auto chooses, and whether a better one may be missing from the saved manifest.
    async fn detect(&mut self, remote: bool) -> Result<(Backend, bool), Fail> {
        if self.platform == "darwin-arm64" {
            return Ok((Backend::Metal, false));
        }
        let installed = self.installed();
        let mut source = None;
        let mut unreachable = String::new();
        let mut consulted = false;
        if self.download {
            let local = self.known()?;
            if !remote && local.is_some() {
                source = local;
            } else if remote || !AUTO_ORDER.iter().any(|b| installed.contains(b)) {
                consulted = true;
                match self.merged_manifest().await {
                    Ok(merged) => source = Some(merged),
                    Err(e) => unreachable = format!(" ({})", e.message()),
                }
            }
        }
        let source = source.unwrap_or_default();
        let platform = self.platform;
        let in_archives = |b: Backend| source.archives.contains_key(&format!("{platform}-{b}"));
        let candidates: Vec<Backend> = AUTO_ORDER
            .into_iter()
            .filter(|b| installed.contains(b) || in_archives(*b))
            .collect();
        if candidates.is_empty() {
            let mut place = self.binary_dir.display().to_string();
            if self.download {
                place += &format!(" or the manifest of {}", self.version);
            }
            return Err(unavailable(format!(
                "no ggen binary for {platform} in {place}{unreachable}"
            )));
        }
        if (consulted || !self.download) && candidates == [Backend::Cpu] {
            return Ok((Backend::Cpu, false));
        }

        let mut order: Vec<Backend> = candidates
            .iter()
            .copied()
            .filter(|b| *b == Backend::Cpu)
            .collect();
        order.extend(
            candidates
                .iter()
                .filter(|b| **b != Backend::Cpu && installed.contains(b)),
        );
        order.extend(
            candidates
                .iter()
                .filter(|b| **b != Backend::Cpu && !installed.contains(b)),
        );
        let probe = source.probes.get(platform);
        let mut listers: Vec<Lister> = order
            .iter()
            .filter(|b| probe.is_none() || installed.contains(b))
            .map(|b| Lister::Backend(*b))
            .collect();
        if let Some(probe) = probe
            && order.iter().any(|b| !installed.contains(b))
        {
            listers.push(Lister::Probe(probe.clone()));
        }

        let mut failures = Vec::new();
        for lister in listers {
            let (name, listed) = match lister {
                Lister::Backend(b) => (
                    b.to_string(),
                    match self.ensure(b).await {
                        Ok(path) => devices(&path).await,
                        Err(e) => Err(e),
                    },
                ),
                Lister::Probe(entry) => {
                    let dir = self.binary_dir.clone();
                    let probe =
                        blocking(move |cancel| ensure_probe(&dir, platform, &entry, cancel)).await;
                    (
                        "ggen-probe".to_owned(),
                        match probe {
                            Ok(path) => probe_devices(&path).await,
                            Err(e) => Err(e),
                        },
                    )
                }
            };
            let listed = match listed {
                Ok(listed) => listed,
                Err(e) => {
                    failures.push(format!("{name}: {}", e.message()));
                    continue;
                }
            };
            let lists = |b: &Backend| listed.iter().any(|d| d.backend == *b);
            if let Some(first) = candidates.iter().copied().find(lists) {
                let better = &AUTO_ORDER[..AUTO_ORDER.iter().position(|b| *b == first).unwrap()];
                let missing = self.download
                    && !consulted
                    && better
                        .iter()
                        .any(|b| lists(b) && !installed.contains(b) && !in_archives(*b));
                return Ok((first, missing));
            }
            let names: Vec<&str> = candidates.iter().map(|b| b.as_str()).collect();
            failures.push(format!("{name}: none of {} has a device", names.join(", ")));
            break;
        }
        Err(unavailable(format!(
            "no ggen backend for {platform} runs here ({})",
            failures.join("; ")
        )))
    }

    /// Runs `ggen devices` with the first binary in binaryDir that runs, the fallback's first,
    /// else with ggen-probe, else, when the manifest has none for the platform, with the
    /// downloaded fallback: Metal on macOS arm64, CPU elsewhere.
    async fn find_devices(&mut self) -> Result<Vec<Device>, Fail> {
        let fallback = relay_backend(self.platform);
        let installed: Vec<Backend> = std::iter::once(fallback)
            .chain(Backend::ALL.into_iter().filter(|b| *b != fallback))
            .filter(|b| executable(&self.binary_dir, self.platform, *b).exists())
            .collect();
        let mut tried: Vec<String> = installed.iter().map(|b| b.to_string()).collect();
        let mut errors: Vec<Fail> = Vec::new();
        for backend in &installed {
            let listed = match resolve_binary(self.options(false), Some(*backend)).await {
                Ok(res) => devices(&res.path).await,
                Err(e) => Err(e.into()),
            };
            match listed {
                Ok(listed) => return Ok(listed),
                Err(e) => errors.push(e),
            }
        }
        let mut source = saved_manifest(&self.binary_dir, self.version).unwrap_or(None);
        if source.is_none() && self.download {
            let (dir, version, releases) =
                (self.binary_dir.clone(), self.version, self.releases.clone());
            source = blocking(move |cancel| release_manifest(&dir, version, &releases, cancel))
                .await
                .ok();
        }
        let probe = source.and_then(|s| s.probes.get(self.platform).cloned());
        let has_probe = probe.is_some();
        if let Some(probe) = probe
            && (self.download || probe_path(&self.binary_dir, self.platform, &probe).exists())
        {
            tried.push("ggen-probe".into());
            let (dir, platform) = (self.binary_dir.clone(), self.platform);
            let listed =
                match blocking(move |cancel| ensure_probe(&dir, platform, &probe, cancel)).await {
                    Ok(path) => probe_devices(&path).await,
                    Err(e) => Err(e),
                };
            match listed {
                Ok(listed) => return Ok(listed),
                Err(e) => errors.push(e),
            }
        }
        if !has_probe && self.download && !installed.contains(&fallback) {
            tried.push(fallback.to_string());
            let listed = match resolve_binary(self.options(true), Some(fallback)).await {
                Ok(res) => devices(&res.path).await,
                Err(e) => Err(e.into()),
            };
            match listed {
                Ok(listed) => return Ok(listed),
                Err(e) => errors.push(e),
            }
        }
        match errors.len() {
            0 => Err(unavailable(format!(
                "no ggen binary for {} in {} and download is false",
                self.platform,
                self.binary_dir.display()
            ))),
            1 => Err(errors.pop().unwrap()),
            _ => {
                let code = match errors.last() {
                    Some(Fail::GGen(e)) => e.code,
                    _ => Code::BinaryUnavailable,
                };
                let parts: Vec<String> = tried
                    .iter()
                    .zip(&errors)
                    .map(|(name, e)| format!("{name}: {}", e.message()))
                    .collect();
                Err(Fail::GGen(Error::new(code, parts.join("; "))))
            }
        }
    }
}

/// The ggen executable of `backend`, `None` for auto, downloading it unless download is off.
pub(crate) async fn resolve_binary(
    o: BinaryOptions,
    backend: Option<Backend>,
) -> Result<Resolved, Error> {
    let mut r = Resolver::new(o)?;
    let res = r.choose(backend).await;
    res.map_err(|fail| r.unavailable(fail))
}

/// Lists the devices of the backends this machine can run.
pub(crate) async fn list_devices(o: BinaryOptions) -> Result<Vec<Device>, Error> {
    let mut r = Resolver::new(o)?;
    let listed = r.find_devices().await;
    listed.map_err(|fail| r.unavailable(fail))
}
