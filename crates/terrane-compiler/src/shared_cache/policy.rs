use std::collections::BTreeMap;
use std::fs::{self, File, TryLockError};
use std::io::{self, Read as _};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use terrane_document_support::Document;

use super::{Kind, check_directory, lock_file};

pub(super) struct Settings {
    pub directory: PathBuf,
    max_bytes: u64,
    max_age: Duration,
    pub(super) interval: Duration,
}

impl Settings {
    pub(super) fn load() -> Result<Self, String> {
        let home = std::env::home_dir().filter(|path| path.is_absolute());
        let explicit = std::env::var_os("TERRANE_CACHE_DIR").map(PathBuf::from);
        let mut settings = Self {
            directory: home
                .as_ref()
                .map_or_else(PathBuf::new, |path| path.join(".terrane/cache")),
            max_bytes: 50 << 30,
            max_age: Duration::from_hours(90 * 24),
            interval: Duration::from_hours(24),
        };
        if let Some(home) = home {
            let config = home.join(".terrane/config.yaml");
            if let Err(error) = settings.configure(&config) {
                return Err(format!("cannot load `{}`: {error}", config.display()));
            }
        }
        if let Some(path) = explicit {
            settings.directory = path;
        }
        if !settings.directory.is_absolute() {
            return Err("cache.directory or TERRANE_CACHE_DIR must be an absolute path (default requires HOME)".into());
        }
        Ok(settings)
    }

    fn configure(&mut self, config: &Path) -> Result<(), String> {
        const LIMIT: usize = 64 * 1024;
        let file = match File::open(config) {
            Ok(file) => file,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
            Err(error) => return Err(error.to_string()),
        };
        let mut text = String::new();
        file.take(LIMIT as u64 + 1)
            .read_to_string(&mut text)
            .map_err(|e| e.to_string())?;
        if text.trim().is_empty() {
            return Ok(());
        }
        let Document::Map(mut document) =
            terrane_document_support::parse_yaml_document(&text, 8, LIMIT, 0)
                .map_err(|error| error.message)?
        else {
            return Err("expected a YAML mapping".into());
        };
        let Some(cache) = document.remove("cache") else {
            return Ok(());
        };
        let Document::Map(values) = cache else {
            return Err("cache must be a mapping".into());
        };
        for (name, value) in values {
            let Document::String(text) = value else {
                return Err(format!("cache.{name} must be a string"));
            };
            match name.as_str() {
                "directory" => self.directory = PathBuf::from(text),
                "max-size" => {
                    self.max_bytes = quantity(
                        &text,
                        &[
                            ("GiB", 1 << 30),
                            ("MiB", 1 << 20),
                            ("KiB", 1 << 10),
                            ("B", 1),
                        ],
                    )?;
                }
                "max-age" => self.max_age = duration(&text)?,
                "gc-interval" => self.interval = duration(&text)?,
                _ => return Err(format!("unknown cache setting `{name}`")),
            }
        }
        Ok(())
    }
}

fn duration(text: &str) -> Result<Duration, String> {
    quantity(text, &[("d", 86_400), ("h", 3_600), ("m", 60)]).map(Duration::from_secs)
}

fn quantity(text: &str, units: &[(&str, u64)]) -> Result<u64, String> {
    units
        .iter()
        .find_map(|(unit, multiplier)| {
            text.strip_suffix(unit)?
                .trim_end()
                .parse::<u64>()
                .ok()?
                .checked_mul(*multiplier)
        })
        .filter(|n| *n > 0)
        .ok_or_else(|| format!("invalid cache limit `{text}`"))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Maintenance {
    Info,
    Gc,
    /// Recheck the interval under the maintenance lock before a scheduled scan.
    GcIfDue,
    Clean,
}

#[derive(Debug, Default)]
pub struct Report {
    pub directory: PathBuf,
    pub usage: BTreeMap<&'static str, (u64, u64)>,
    pub removed: u64,
    pub freed: u64,
    pub busy: u64,
}

struct Candidate {
    kind: Kind,
    path: PathBuf,
    used: SystemTime,
    bytes: u64,
}

fn size(root: &Path) -> io::Result<u64> {
    let mut dirs = vec![root.to_path_buf()];
    let mut bytes = 0_u64;
    while let Some(dir) = dirs.pop() {
        for child in fs::read_dir(dir)? {
            let child = child?;
            let meta = child.metadata()?;
            if meta.is_dir() {
                dirs.push(child.path());
            } else if meta.is_file() {
                bytes = bytes.saturating_add(meta.len());
            }
        }
    }
    Ok(bytes)
}

fn candidates(root: &Path, report: &mut Report) -> io::Result<Vec<Candidate>> {
    let mut entries = Vec::new();
    for kind in Kind::ALL {
        let parent = root.join(kind.name());
        if !parent.try_exists()? {
            continue;
        }
        check_directory(&parent)?;
        for child in fs::read_dir(parent)? {
            let child = child?;
            let name = child.file_name();
            if name.len() != 64
                || !name.as_encoded_bytes().iter().all(u8::is_ascii_hexdigit)
                || !child.file_type()?.is_dir()
            {
                continue;
            }
            let path = child.path();
            let meta = match path.join(".lock").symlink_metadata() {
                Ok(metadata) if metadata.is_file() => metadata,
                Ok(_) => continue,
                Err(error) if error.kind() == io::ErrorKind::NotFound => continue,
                Err(error) => return Err(error),
            };
            let bytes = match size(&path) {
                Ok(bytes) => bytes,
                Err(error) if error.kind() == io::ErrorKind::NotFound => {
                    report.busy += 1;
                    continue;
                }
                Err(error) => return Err(error),
            };
            let usage = report.usage.entry(kind.name()).or_default();
            usage.0 += 1;
            usage.1 = usage.1.saturating_add(bytes);
            entries.push(Candidate {
                kind,
                path,
                used: meta.modified()?,
                bytes,
            });
        }
    }
    Ok(entries)
}

pub(super) fn try_lock(file: &File) -> io::Result<bool> {
    match file.try_lock() {
        Ok(()) => Ok(true),
        Err(TryLockError::WouldBlock) => Ok(false),
        Err(TryLockError::Error(error)) => Err(error),
    }
}

/// Collect only recognized slots. Neither cache fills nor package leases wait
/// behind a full disk scan. A busy or recently re-used candidate is skipped.
fn collect(
    settings: &Settings,
    root: &Path,
    action: Maintenance,
    marker: &File,
) -> io::Result<Report> {
    let mut report = Report {
        directory: settings.directory.clone(),
        ..Report::default()
    };
    if action == Maintenance::GcIfDue && !due(marker, settings.interval)? {
        return Ok(report);
    }
    let mut entries = candidates(root, &mut report)?;
    if action == Maintenance::Info {
        return Ok(report);
    }
    let mut total = report.usage.values().map(|(_, bytes)| bytes).sum::<u64>();
    entries.sort_unstable_by_key(|entry| entry.used);
    let trash = root.join(".retired");
    if trash.try_exists()? {
        check_directory(&trash)?;
        fs::remove_dir_all(&trash)?;
    }
    for entry in entries {
        if matches!(action, Maintenance::Gc | Maintenance::GcIfDue)
            && total <= settings.max_bytes
            && entry.used.elapsed().unwrap_or_default() < settings.max_age
        {
            break;
        }
        let lock = lock_file(&entry.path.join(".lock"))?;
        if !try_lock(&lock)?
            || lock.metadata()?.modified()? != entry.used
            || (entry.kind == Kind::Packages && !super::package_idle(&entry.path)?)
        {
            report.busy += 1;
            continue;
        }
        // Retire atomically so a waiting process will retry on the new inode.
        fs::rename(&entry.path, &trash)?;
        drop(lock);
        fs::remove_dir_all(&trash)?;
        let usage = report
            .usage
            .get_mut(entry.kind.name())
            .expect("counted entry");
        usage.0 -= 1;
        usage.1 -= entry.bytes;
        total -= entry.bytes;
        report.removed += 1;
        report.freed += entry.bytes;
    }
    marker.set_modified(SystemTime::now())?;
    Ok(report)
}

fn due(marker: &File, interval: Duration) -> io::Result<bool> {
    Ok(marker
        .metadata()?
        .modified()?
        .elapsed()
        .is_ok_and(|age| age >= interval))
}

// A short-lived CLI can hand the job to a collector process. Long-lived
// embedders such as the editor do the scan on a background thread instead.
type Launcher = fn(File) -> io::Result<std::process::Child>;
static LAUNCHER: std::sync::OnceLock<Launcher> = std::sync::OnceLock::new();

/// Register the CLI's scheduled collector before opening the first cache entry.
/// The child must inherit the pending-job lock and run [`Maintenance::GcIfDue`].
pub fn set_gc_launcher(launch: Launcher) {
    let _ = LAUNCHER.set(launch);
}

pub(super) fn schedule_if_due(settings: &'static Settings, root: &'static Path) {
    let Ok(lock) = lock_file(&root.join("maintenance.lock")) else {
        return;
    };
    if !try_lock(&lock).unwrap_or(false) || !due(&lock, settings.interval).unwrap_or(false) {
        return;
    }
    if let Some(launch) = LAUNCHER.get() {
        // Bridge the gap between spawning and the child locking maintenance.
        // Exit (including a crash) releases this reservation without recording
        // a successful collection. The foreground never waits for a scan.
        let Ok(pending) = lock_file(&root.join("maintenance.pending")) else {
            return;
        };
        if try_lock(&pending).unwrap_or(false)
            && let Ok(mut child) = launch(pending)
        {
            let _ = std::thread::Builder::new().spawn(move || {
                let _ = child.wait();
            });
        }
    } else {
        let _ = std::thread::Builder::new().spawn(move || {
            let _ = collect(settings, root, Maintenance::Gc, &lock);
        });
    }
}

/// Inspect or collect this user's cache without touching active entries.
///
/// # Errors
/// Returns configuration, lock, enumeration or removal errors.
pub fn maintain(action: Maintenance) -> io::Result<Report> {
    let settings = super::settings()?;
    let root = settings.directory.join("terrane-v1");
    if !root.try_exists()? {
        return Ok(Report {
            directory: settings.directory.clone(),
            ..Report::default()
        });
    }
    check_directory(&root)?;
    let marker = lock_file(&root.join("maintenance.lock"))?;
    marker.lock()?;
    collect(settings, &root, action, &marker)
}
