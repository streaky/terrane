use std::fs;
use std::io::{self, Write};
use std::os::unix::fs::{DirEntryExt as _, MetadataExt};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

const STAGE_PREFIX: &str = ".terrane-publishing-";
static NEXT_TEMPORARY: AtomicU64 = AtomicU64::new(0);

struct Temporary(PathBuf);

impl Drop for Temporary {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

// Generated role directories reserve canonical Terrane stage names. The role
// lock excludes other publishers; do not follow links or remove linked files.
pub(super) fn prepare_directory(parent: &Path) -> io::Result<()> {
    fs::create_dir_all(parent)?;
    // Role paths start at the canonical project root. Never sweep a
    // redirected artifact directory, even if its files have reserved names.
    if parent.canonicalize()? != parent {
        return Ok(());
    }
    for entry in fs::read_dir(parent)? {
        let entry = entry?;
        let name = entry.file_name();
        let Some(suffix) = name
            .to_str()
            .and_then(|name| name.strip_prefix(STAGE_PREFIX))
        else {
            continue;
        };
        let Some((pid, serial)) = suffix.split_once('-') else {
            continue;
        };
        if pid.starts_with(['+', '0'])
            || pid.parse::<u32>().is_err()
            || (serial != "0" && serial.starts_with(['+', '0']))
            || serial.parse::<u64>().is_err()
        {
            continue;
        }
        let metadata = entry.metadata()?;
        if metadata.file_type().is_file() && metadata.nlink() == 1 {
            fs::remove_file(entry.path())?;
        }
    }
    Ok(())
}

fn temporary(parent: &Path) -> io::Result<(Temporary, fs::File)> {
    loop {
        let name = format!(
            "{STAGE_PREFIX}{}-{}",
            std::process::id(),
            NEXT_TEMPORARY.fetch_add(1, Ordering::Relaxed)
        );
        let path = parent.join(name);
        match fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
        {
            Ok(file) => return Ok((Temporary(path), file)),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
            Err(error) => return Err(error),
        }
    }
}

pub(crate) fn write_identity(path: &Path, identity: &[u8]) -> io::Result<()> {
    let (temp, mut file) = temporary(path.parent().expect("identity has a parent"))?;
    file.write_all(identity)?;
    drop(file);
    fs::rename(&temp.0, path)
}

// The archive in Cargo's out directory can have a hash suffix which is
// absent from the target name. Only inode identity proves it is an alias.
fn retire_cargo_links(package_dir: &Path, source: &fs::Metadata) -> io::Result<()> {
    let entries = match fs::read_dir(package_dir) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error),
    };
    for entry in entries {
        let entry = entry?;
        if !entry.file_type()?.is_dir() {
            continue;
        }
        let out = entry.path().join("out");
        match fs::symlink_metadata(&out) {
            Ok(metadata) if metadata.is_dir() => {}
            Ok(_) => continue,
            Err(error) if error.kind() == io::ErrorKind::NotFound => continue,
            Err(error) => return Err(error),
        }
        for candidate in fs::read_dir(out)? {
            let candidate = candidate?;
            if candidate.ino() != source.ino() {
                continue;
            }
            let metadata = candidate.metadata()?;
            if metadata.is_file()
                && metadata.dev() == source.dev()
                && metadata.ino() == source.ino()
            {
                fs::remove_file(candidate.path())?;
                if metadata.nlink() == 2 {
                    return Ok(());
                }
            }
        }
    }
    Ok(())
}

// Cargo may hard-link its public target to an intermediate. Retire only links
// proven to share that inode while the native build lane is exclusively leased.
pub(crate) fn publish(
    built: &Path,
    destination: &Path,
    intermediates: &Path,
    profile: &str,
    package: &str,
) -> io::Result<()> {
    let parent = destination.parent().expect("artifact has a parent");
    prepare_directory(parent)?;
    let source = fs::symlink_metadata(built)?;
    if !source.file_type().is_file() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "Cargo artifact is not a regular file",
        ));
    }
    let unique = if source.nlink() == 1 {
        true
    } else {
        let package_dir = intermediates.join(profile).join("build").join(package);
        retire_cargo_links(&package_dir, &source)?;
        fs::symlink_metadata(built)?.nlink() == 1
    };
    // With the last Cargo alias gone, moving the inode is sufficient. The
    // old public inode, including a running process's image, stays untouched.
    if unique {
        match fs::rename(built, destination) {
            Ok(()) => return Ok(()),
            Err(error) if error.kind() == io::ErrorKind::CrossesDevices => {}
            Err(error) => return Err(error),
        }
    }
    // Cross-device moves and unexpected hard links need a private inode.
    let (temporary, mut output) = temporary(parent)?;
    let mut input = fs::File::open(built)?;
    io::copy(&mut input, &mut output)?;
    output.set_permissions(source.permissions())?;
    drop(output);
    fs::rename(&temporary.0, destination)?;
    fs::remove_file(built)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read;

    fn directory() -> PathBuf {
        let path = std::env::temp_dir().join(format!(
            "terrane-publication-{}-{}",
            std::process::id(),
            NEXT_TEMPORARY.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).unwrap();
        path
    }

    #[test]
    fn replaces_open_artifact_and_retires_cargo_links() {
        let root = directory();
        let deps = root.join("build/debug/build/program/123/out");
        fs::create_dir_all(&deps).unwrap();
        let built = root.join("target/program");
        let public = root.join("public/program");
        fs::create_dir_all(built.parent().unwrap()).unwrap();
        fs::create_dir_all(public.parent().unwrap()).unwrap();
        fs::write(&public, b"old").unwrap();
        let mut running = fs::File::open(&public).unwrap();
        fs::write(&built, b"new").unwrap();
        let alias = deps.join("program");
        fs::hard_link(&built, &alias).unwrap();
        publish(&built, &public, &root.join("build"), "debug", "program").unwrap();
        let mut old = String::new();
        running.read_to_string(&mut old).unwrap();
        assert_eq!(old, "old");
        assert_eq!(fs::read(&public).unwrap(), b"new");
        assert!(!built.exists());
        assert!(!alias.exists());
        assert_eq!(fs::metadata(&public).unwrap().nlink(), 1);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn failed_publication_preserves_previous_artifact() {
        let root = directory();
        let public = root.join("public/program");
        fs::create_dir_all(public.parent().unwrap()).unwrap();
        fs::write(&public, b"old").unwrap();
        assert!(publish(&root.join("missing"), &public, &root, "debug", "program").is_err());
        assert_eq!(fs::read(&public).unwrap(), b"old");
        assert_eq!(fs::read_dir(public.parent().unwrap()).unwrap().count(), 1);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn failed_rename_retains_cargo_output_and_cleans_stage() {
        let root = directory();
        let built = root.join("program");
        let public = root.join("public/program");
        fs::create_dir_all(&public).unwrap();
        fs::write(&built, b"new").unwrap();
        let alias = root.join("unproven-alias");
        fs::hard_link(&built, &alias).unwrap();
        assert!(publish(&built, &public, &root, "debug", "program").is_err());
        assert_eq!(fs::read(&built).unwrap(), b"new");
        assert_eq!(fs::read(&alias).unwrap(), b"new");
        assert_eq!(fs::read_dir(public.parent().unwrap()).unwrap().count(), 1);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn interrupted_stages_preserve_unrelated_objects() {
        let root = directory();
        let parent = root.join("public");
        fs::create_dir(&parent).unwrap();
        let stale = parent.join(".terrane-publishing-123-456");
        fs::write(&stale, b"interrupted").unwrap();
        let unrelated = parent.join(".terrane-publishing-0123-456");
        fs::write(&unrelated, b"unrelated").unwrap();
        let zero_pid = parent.join(".terrane-publishing-0-1");
        fs::write(&zero_pid, b"not a pid").unwrap();
        let linked = parent.join(".terrane-publishing-123-457");
        fs::write(&linked, b"linked").unwrap();
        fs::hard_link(&linked, root.join("other-link")).unwrap();
        let symlink = parent.join(".terrane-publishing-123-458");
        std::os::unix::fs::symlink(&unrelated, &symlink).unwrap();
        let directory = parent.join(".terrane-publishing-123-459");
        fs::create_dir(&directory).unwrap();
        let built = root.join("program");
        fs::write(&built, b"new").unwrap();
        publish(&built, &parent.join("program"), &root, "debug", "program").unwrap();
        assert!(!stale.exists());
        assert_eq!(fs::read(&unrelated).unwrap(), b"unrelated");
        assert!(zero_pid.is_file());
        assert_eq!(fs::read(&linked).unwrap(), b"linked");
        assert!(
            fs::symlink_metadata(&symlink)
                .unwrap()
                .file_type()
                .is_symlink()
        );
        assert!(directory.is_dir());
        assert_eq!(fs::read(parent.join("program")).unwrap(), b"new");
        let redirected = root.join("elsewhere");
        std::os::unix::fs::symlink(&parent, &redirected).unwrap();
        fs::write(&stale, b"not our stage").unwrap();
        prepare_directory(&redirected).unwrap();
        assert_eq!(fs::read(stale).unwrap(), b"not our stage");
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn independent_staging_keeps_unproven_intermediate() {
        let root = directory();
        let deps = root.join("build/debug/build/program/123/out");
        fs::create_dir_all(&deps).unwrap();
        let built = root.join("program");
        let public = root.join("public/program");
        let intermediate = deps.join("program");
        fs::write(&built, b"same").unwrap();
        fs::write(&intermediate, b"same").unwrap();
        publish(&built, &public, &root.join("build"), "debug", "program").unwrap();
        assert_eq!(fs::read(&public).unwrap(), b"same");
        assert_eq!(fs::read(&intermediate).unwrap(), b"same");
        assert!(!built.exists());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn publishes_and_retires_library_companion() {
        let root = directory();
        let out = root.join("build/debug/build/program/123/out");
        fs::create_dir_all(&out).unwrap();
        let staging = root.join("staging");
        fs::create_dir(&staging).unwrap();
        for (name, intermediate) in [
            ("program.dll", "program.dll"),
            ("program.dll.lib", "program.dll.lib"),
            ("libprogram.rlib", "libprogram-123.rlib"),
        ] {
            let built = staging.join(name);
            let alias = out.join(intermediate);
            let public = root.join("public").join(name);
            fs::write(&built, name.as_bytes()).unwrap();
            fs::hard_link(&built, &alias).unwrap();
            publish(&built, &public, &root.join("build"), "debug", "program").unwrap();
            assert_eq!(fs::read(&public).unwrap(), name.as_bytes());
            assert!(!built.exists());
            assert!(!alias.exists());
        }
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn unknown_alias_is_not_exposed_or_removed() {
        let root = directory();
        let deps = root.join("build/debug/build/other/123/out");
        fs::create_dir_all(&deps).unwrap();
        let built = root.join("program");
        let public = root.join("public/program");
        fs::write(&built, b"new").unwrap();
        let unknown = deps.join("program");
        fs::hard_link(&built, &unknown).unwrap();
        publish(&built, &public, &root.join("build"), "debug", "program").unwrap();
        fs::write(&unknown, b"changed").unwrap();
        assert_eq!(fs::read(&public).unwrap(), b"new");
        fs::remove_dir_all(root).unwrap();
    }
}
