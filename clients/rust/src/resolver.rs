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

/// The manifest that `detect` goes by.
#[derive(Default)]
struct Source {
    manifest: Manifest,
    /// Whether the release was asked for it.
    consulted: bool,
    /// Why the release did not give it.
    unreachable: String,
}

/// What lists the devices.
enum Lister {
    Backend(Backend),
    /// A backend that is resolved for itself, with the given `download`.
    Resolved(Backend, bool),
    Probe(Entry),
}

impl Lister {
    fn name(&self) -> &'static str {
        match self {
            Self::Backend(b) | Self::Resolved(b, _) => b.as_str(),
            Self::Probe(_) => "ggen-probe",
        }
    }
}

type Failures = Vec<(&'static str, Fail)>;

fn describe(failures: &Failures) -> String {
    let parts: Vec<String> = failures
        .iter()
        .map(|(name, e)| format!("{name}: {}", e.message()))
        .collect();
    parts.join("; ")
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
        Backend::ALL
            .into_iter()
            .filter(|b| executable(&self.binary_dir, self.platform, *b).exists())
            .collect()
    }

    async fn list(&mut self, lister: &Lister) -> Result<Vec<Device>, Fail> {
        match lister {
            Lister::Backend(b) => devices(&self.ensure(*b).await?).await,
            Lister::Resolved(b, download) => {
                let resolved = Box::pin(resolve_binary(self.options(*download), Some(*b))).await?;
                devices(&resolved.path).await
            }
            Lister::Probe(entry) => {
                let (dir, platform, entry) =
                    (self.binary_dir.clone(), self.platform, entry.clone());
                let probe =
                    blocking(move |cancel| ensure_probe(&dir, platform, &entry, cancel)).await?;
                probe_devices(&probe).await
            }
        }
    }

    /// What the first of `listers` that works lists, with its name; those that fail before it are
    /// added to `failures`.
    async fn first_devices(
        &mut self,
        listers: Vec<Lister>,
        failures: &mut Failures,
    ) -> Option<(&'static str, Vec<Device>)> {
        for lister in listers {
            match self.list(&lister).await {
                Ok(listed) => return Some((lister.name(), listed)),
                Err(e) => failures.push((lister.name(), e)),
            }
        }
        None
    }

    async fn source(&mut self, installed: &[Backend], remote: bool) -> Result<Source, Fail> {
        let mut source = Source::default();
        if !self.download {
            return Ok(source);
        }
        match self.known()? {
            Some(local) if !remote => source.manifest = local,
            _ if remote || !AUTO_ORDER.iter().any(|b| installed.contains(b)) => {
                source.consulted = true;
                match self.merged_manifest().await {
                    Ok(merged) => source.manifest = merged,
                    Err(e) => source.unreachable = format!(" ({})", e.message()),
                }
            }
            _ => {}
        }
        Ok(source)
    }

    /// The backends auto can choose, the best first: those installed or in the manifest.
    fn candidates(&self, installed: &[Backend], source: &Source) -> Result<Vec<Backend>, Fail> {
        let platform = self.platform;
        let archives = &source.manifest.archives;
        let candidates: Vec<Backend> = AUTO_ORDER
            .into_iter()
            .filter(|b| installed.contains(b) || archives.contains_key(&format!("{platform}-{b}")))
            .collect();
        if candidates.is_empty() {
            let mut place = self.binary_dir.display().to_string();
            if self.download {
                place += &format!(" or the manifest of {}", self.version);
            }
            return Err(unavailable(format!(
                "no ggen binary for {platform} in {place}{}",
                source.unreachable
            )));
        }
        Ok(candidates)
    }

    /// cpu, the other installed backends, then the probe in place of the backends to download, or
    /// these when there is no probe.
    fn listers(
        &self,
        candidates: &[Backend],
        installed: &[Backend],
        source: &Source,
    ) -> Vec<Lister> {
        let mut order = candidates.to_vec();
        order.sort_by_key(|b| (*b != Backend::Cpu, !installed.contains(b)));
        let probe = source.manifest.probes.get(self.platform);
        let mut listers: Vec<Lister> = order
            .iter()
            .filter(|b| probe.is_none() || installed.contains(b))
            .map(|b| Lister::Backend(*b))
            .collect();
        if let Some(probe) = probe
            && listers.len() < order.len()
        {
            listers.push(Lister::Probe(probe.clone()));
        }
        listers
    }

    /// The backend auto chooses, and whether a better one may be missing from the saved manifest.
    async fn detect(&mut self, remote: bool) -> Result<(Backend, bool), Fail> {
        if self.platform == "darwin-arm64" {
            return Ok((Backend::Metal, false));
        }
        let installed = self.installed();
        let source = self.source(&installed, remote).await?;
        let candidates = self.candidates(&installed, &source)?;
        if (source.consulted || !self.download) && candidates == [Backend::Cpu] {
            return Ok((Backend::Cpu, false));
        }
        let mut failures = Failures::new();
        let listers = self.listers(&candidates, &installed, &source);
        if let Some((name, listed)) = self.first_devices(listers, &mut failures).await {
            let lists = |b: &Backend| listed.iter().any(|d| d.backend == *b);
            if let Some(chosen) = candidates.iter().copied().find(lists) {
                let missing = self.download
                    && !source.consulted
                    && AUTO_ORDER
                        .iter()
                        .take_while(|b| **b != chosen)
                        .any(|b| lists(b) && !candidates.contains(b));
                return Ok((chosen, missing));
            }
            let names: Vec<&str> = candidates.iter().map(|b| b.as_str()).collect();
            let none = format!("none of {} has a device", names.join(", "));
            failures.push((name, unavailable(none)));
        }
        Err(unavailable(format!(
            "no ggen backend for {} runs here ({})",
            self.platform,
            describe(&failures)
        )))
    }

    /// Runs `ggen devices` with the first binary in binaryDir that runs, the fallback's first,
    /// else with ggen-probe, else, when the manifest has none for the platform, with the
    /// downloaded fallback: Metal on macOS arm64, CPU elsewhere.
    async fn find_devices(&mut self) -> Result<Vec<Device>, Fail> {
        let fallback = relay_backend(self.platform);
        let mut installed = self.installed();
        installed.sort_by_key(|b| *b != fallback);
        let mut failures = Failures::new();
        let listers = installed
            .iter()
            .map(|b| Lister::Resolved(*b, false))
            .collect();
        let mut found = self.first_devices(listers, &mut failures).await;
        if found.is_none() {
            let listers = self.downloaded_listers(installed.contains(&fallback)).await;
            found = self.first_devices(listers, &mut failures).await;
        }
        if let Some((_, listed)) = found {
            return Ok(listed);
        }
        match failures.len() {
            0 => Err(unavailable(format!(
                "no ggen binary for {} in {} and download is false",
                self.platform,
                self.binary_dir.display()
            ))),
            1 => Err(failures.remove(0).1),
            _ => {
                let code = match failures.last() {
                    Some((_, Fail::GGen(e))) => e.code,
                    _ => Code::BinaryUnavailable,
                };
                Err(Fail::GGen(Error::new(code, describe(&failures))))
            }
        }
    }

    /// The probe, or the fallback where the manifest has no probe.
    async fn downloaded_listers(&self, has_fallback: bool) -> Vec<Lister> {
        let mut source = saved_manifest(&self.binary_dir, self.version).unwrap_or(None);
        if source.is_none() && self.download {
            let (dir, version, releases) =
                (self.binary_dir.clone(), self.version, self.releases.clone());
            source = blocking(move |cancel| release_manifest(&dir, version, &releases, cancel))
                .await
                .ok();
        }
        match source.and_then(|s| s.probes.get(self.platform).cloned()) {
            Some(probe) => {
                let ready = probe_path(&self.binary_dir, self.platform, &probe).exists();
                (self.download || ready)
                    .then_some(Lister::Probe(probe))
                    .into_iter()
                    .collect()
            }
            None if self.download && !has_fallback => {
                vec![Lister::Resolved(relay_backend(self.platform), true)]
            }
            None => vec![],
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
