use std::{
    fs::{self, File},
    io,
    path::Path,
    sync::{Arc, Mutex, Once, Weak},
};
use tempfile::{NamedTempFile, TempDir};

const PREFIX: &str = "ggen-";
const STAGING_PREFIX: &str = ".ggen-run-";
const LOCK: &str = ".ggen.lock";

static ROOT: Mutex<Weak<Root>> = Mutex::new(Weak::new());
static SWEEP: Once = Once::new();

/// A directory of this process. The lock is held while
/// it exists, so a root whose lock is free was left by a process that is gone.
/// A root that could not be locked has no lock file and is never swept.
struct Root {
    _lock: Option<File>,
    dir: TempDir,
}

impl Root {
    fn new_in(parent: &Path, prefix: &str) -> io::Result<Self> {
        loop {
            let dir = tempfile::Builder::new().prefix(prefix).tempdir_in(parent)?;
            let path = dir.path().join(LOCK);
            let lock = File::create_new(&path)?;
            match lock.try_lock() {
                Ok(()) => {}
                Err(fs::TryLockError::WouldBlock) => continue,
                Err(fs::TryLockError::Error(_)) => {
                    drop(lock);
                    fs::remove_file(&path)?;
                    return Ok(Self { _lock: None, dir });
                }
            }
            // A sweep may have taken the lock and removed the root before it was locked here.
            if path.try_exists()? {
                return Ok(Self {
                    _lock: Some(lock),
                    dir,
                });
            }
        }
    }
}

/// A temporary directory, removed when dropped or, if the process is killed,
/// by a later one.
pub(crate) struct Dir {
    dir: TempDir,
    _root: Arc<Root>,
}

impl Dir {
    pub fn new() -> io::Result<Self> {
        let mut current = ROOT.lock().unwrap();
        let root = match current.upgrade() {
            Some(root) => root,
            None => {
                let parent = std::env::temp_dir();
                let root = Arc::new(Root::new_in(&parent, PREFIX)?);
                *current = Arc::downgrade(&root);
                SWEEP.call_once(|| {
                    std::thread::spawn(move || sweep(&parent, PREFIX));
                });
                root
            }
        };
        Ok(Self {
            dir: TempDir::new_in(root.dir.path())?,
            _root: root,
        })
    }

    pub fn path(&self) -> &Path {
        self.dir.path()
    }
}

/// Where `ggen run` writes outputs before moving them into the directory it is in. Removed when
/// dropped or, if the process is killed, by a later one for the same directory.
pub struct Staging(Root);

impl Staging {
    pub fn new_in(parent: &Path) -> io::Result<Self> {
        sweep(parent, STAGING_PREFIX);
        Root::new_in(parent, STAGING_PREFIX).map(Self)
    }

    pub fn path(&self) -> &Path {
        self.0.dir.path()
    }
}

/// A temporary file in `dir` with the permissions of a created file, to be persisted there.
pub(crate) fn shared_file(dir: &Path) -> io::Result<NamedTempFile> {
    let mut builder = tempfile::Builder::new();
    #[cfg(unix)]
    builder.permissions(std::os::unix::fs::PermissionsExt::from_mode(0o666));
    builder.tempfile_in(dir)
}

/// Removes the roots in `parent` that processes now gone left behind.
fn sweep(parent: &Path, prefix: &str) {
    for entry in fs::read_dir(parent).into_iter().flatten().flatten() {
        let named = entry
            .file_name()
            .to_str()
            .is_some_and(|name| name.starts_with(prefix));
        if named
            && entry
                .metadata()
                .is_ok_and(|entry| entry.is_dir() && is_own(&entry))
        {
            let _ = remove_abandoned(&entry.path());
        }
    }
}

#[cfg(unix)]
fn is_own(entry: &fs::Metadata) -> bool {
    std::os::unix::fs::MetadataExt::uid(entry) == unsafe { libc::geteuid() }
}
#[cfg(windows)]
fn is_own(_: &fs::Metadata) -> bool {
    true
}

fn remove_abandoned(root: &Path) -> io::Result<()> {
    let lock = fs::OpenOptions::new().write(true).open(root.join(LOCK))?;
    lock.try_lock()?;
    // The lock file goes last, so that an interrupted removal is resumed by a later sweep.
    for entry in fs::read_dir(root)? {
        let entry = entry?;
        if entry.file_name() == LOCK {
            continue;
        }
        if entry.file_type()?.is_dir() {
            fs::remove_dir_all(entry.path())?;
        } else {
            fs::remove_file(entry.path())?;
        }
    }
    fs::remove_dir_all(root)
}

#[test]
fn a_sweep_removes_only_the_roots_of_processes_now_gone() {
    let parent = tempfile::tempdir().unwrap();
    let live = Root::new_in(parent.path(), PREFIX).unwrap();
    let abandoned = Root::new_in(parent.path(), PREFIX).unwrap();
    let nested = abandoned.dir.path().join("upload");
    fs::create_dir(&nested).unwrap();
    fs::write(nested.join("0.png"), b"frame").unwrap();
    let Root { _lock, dir } = abandoned;
    let abandoned = dir.keep();
    drop(_lock);
    let unrelated = parent.path().join("ggen-models");
    fs::create_dir(&unrelated).unwrap();

    sweep(parent.path(), PREFIX);

    assert!(!abandoned.exists());
    assert!(live.dir.path().join(LOCK).exists());
    assert!(unrelated.exists());
}

#[test]
fn a_dir_in_the_root_is_removed_when_dropped() {
    let dir = Dir::new().unwrap();
    let path = dir.path().to_owned();
    assert!(path.starts_with(dir._root.dir.path()));
    drop(dir);
    assert!(!path.exists());
}

#[test]
fn a_run_removes_the_staging_a_killed_one_left() {
    let parent = tempfile::tempdir().unwrap();
    let running = Staging::new_in(parent.path()).unwrap();
    let Staging(Root { _lock, dir }) = Staging::new_in(parent.path()).unwrap();
    let killed = dir.keep();
    drop(_lock);

    let next = Staging::new_in(parent.path()).unwrap();

    assert!(!killed.exists());
    assert!(running.path().exists());
    assert!(next.path().exists());
}
