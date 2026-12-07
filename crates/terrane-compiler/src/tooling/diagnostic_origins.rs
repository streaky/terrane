use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// Routes by exact spelling first, then by filesystem identity. The first
/// target in input order wins when several targets share a spelling or alias.
pub(super) struct DiagnosticOrigins<'a, T> {
    targets: Vec<(&'a Path, T)>,
    exact: HashMap<&'a Path, usize>,
    aliases: Option<HashMap<PathBuf, usize>>,
    other: HashMap<&'a Path, Option<PathBuf>>,
}

impl<'a, T> DiagnosticOrigins<'a, T> {
    pub(super) fn new(targets: impl IntoIterator<Item = (&'a Path, T)>) -> Self {
        let targets: Vec<_> = targets.into_iter().collect();
        let mut exact = HashMap::with_capacity(targets.len());
        for (index, &(path, _)) in targets.iter().enumerate() {
            exact.entry(path).or_insert(index);
        }
        Self {
            targets,
            exact,
            aliases: None,
            other: HashMap::new(),
        }
    }

    /// Returns the matching target and its path, or the canonical external path.
    pub(super) fn find(&mut self, path: &'a Path) -> (Option<usize>, &Path) {
        // An interface's relative path belongs to its publisher, not our cwd.
        if path.is_relative() {
            return (None, path);
        }
        if let Some(&index) = self.exact.get(path) {
            return (Some(index), self.targets[index].0);
        }
        let aliases = self.aliases.get_or_insert_with(|| {
            let mut aliases = HashMap::with_capacity(self.exact.len());
            for (index, &(path, _)) in self.targets.iter().enumerate() {
                if self.exact[path] == index {
                    aliases.entry(super::canonical_path(path)).or_insert(index);
                }
            }
            aliases
        });
        let canonical = self
            .other
            .entry(path)
            .or_insert_with(|| path.canonicalize().ok())
            .as_deref()
            .unwrap_or(path);
        aliases.get(canonical).map_or((None, canonical), |&index| {
            (Some(index), self.targets[index].0)
        })
    }

    pub(super) fn target_mut(&mut self, index: usize) -> &mut T {
        &mut self.targets[index].1
    }
}

pub(super) fn prefix_external(origin: &Path, code: &str, message: &mut String) {
    // S2060 already carries its consumer-tool provenance in the message.
    if code != "S2060" {
        *message = format!("in `{}`: {message}", origin.display());
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::super::tests::TemporaryDirectory;
    use super::*;
    use std::{fs, os::unix::fs::symlink};

    #[test]
    fn exact_path_precedes_first_alias() {
        let directory = TemporaryDirectory::new("diagnostic-origins");
        fs::create_dir(directory.path()).unwrap();
        let target = directory.path().join("source.trn");
        let first = directory.path().join("first.trn");
        let alternate = directory.path().join("alternate.trn");
        let external = directory.path().join("external.trn");
        let external_alias = directory.path().join("external-alias.trn");
        let missing = directory.path().join("missing.trn");
        fs::write(&target, "").unwrap();
        fs::write(&external, "").unwrap();
        symlink(&target, &first).unwrap();
        symlink(&target, &alternate).unwrap();
        symlink(&external, &external_alias).unwrap();

        let mut origins = DiagnosticOrigins::new([
            (first.as_path(), ()),
            (target.as_path(), ()),
            (target.as_path(), ()),
        ]);
        assert_eq!(origins.find(&target), (Some(1), target.as_path()));
        assert_eq!(origins.find(&alternate), (Some(0), first.as_path()));
        let canonical_external = external.canonicalize().unwrap();
        assert_eq!(
            origins.find(&external_alias),
            (None, canonical_external.as_path())
        );
        assert_eq!(origins.find(&missing), (None, missing.as_path()));
    }
}
