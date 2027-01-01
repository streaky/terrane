//! Explicit, project-scoped inspection. A local candidate is never an instruction
//! to collect a shared entry, and a shared index never supplies a project path.
mod files;
mod legacy;
mod ownership;
mod shared;

use std::collections::{BTreeMap, HashSet};
use std::fs::{File, Metadata};
use std::io;
use std::os::unix::fs::MetadataExt as _;
use std::path::{Path, PathBuf};

use crate::native_build::GeneratedCrateRole as Role;

const ROLES: [Role; 6] = [
    Role::Application,
    Role::Inspection,
    Role::UnitTest,
    Role::IntegrationTest,
    Role::EndToEndTest,
    Role::ConsumerTool,
];

fn profile(name: &str) -> bool {
    matches!(
        name,
        "debug" | "release" | "terrane-debug" | "terrane-profile"
    )
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Action {
    Info,
    Preview,
    Clean,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum Category {
    Deliverable,
    Rebuildable,
    Protected,
    Legacy,
    Unclassified,
}

#[derive(Default, Debug)]
pub struct Usage {
    pub files: u64,
    pub logical: u64,
    pub allocated: u64,
}

impl Usage {
    fn add(&mut self, meta: &Metadata) {
        self.files += 1;
        self.logical = self.logical.saturating_add(meta.len());
        self.allocated = self
            .allocated
            .saturating_add(meta.blocks().saturating_mul(512));
    }
}

#[derive(Default, Debug)]
pub struct Group {
    pub usage: Usage,
    pub example: PathBuf,
    largest: u64,
}

impl Group {
    fn add(&mut self, path: &Path, meta: &Metadata) {
        self.usage.add(meta);
        if self.example.as_os_str().is_empty()
            || meta.len() > self.largest
            || (meta.len() == self.largest && path < self.example.as_path())
        {
            path.clone_into(&mut self.example);
            self.largest = meta.len();
        }
    }
}

#[derive(Default, Debug)]
pub struct Report {
    pub project: PathBuf,
    pub cache: PathBuf,
    pub local: BTreeMap<Category, Usage>,
    pub details: BTreeMap<(Category, &'static str), Group>,
    pub selected: Usage,
    pub selections: BTreeMap<&'static str, Group>,
    pub skipped: BTreeMap<&'static str, (u64, PathBuf)>,
    pub shared: BTreeMap<&'static str, (u64, Usage)>,
    pub referenced: Usage,
    pub unavailable: u64,
}

impl Report {
    fn skip(&mut self, why: &'static str, path: &Path) {
        let (count, sample) = self.skipped.entry(why).or_default();
        *count += 1;
        if *count == 1 || path < sample.as_path() {
            path.clone_into(sample);
        }
    }
}

enum Skip {
    Busy,
    Unsafe,
    Changed,
}

impl From<io::Error> for Skip {
    fn from(_: io::Error) -> Self {
        Self::Changed
    }
}

impl Skip {
    fn reason(&self) -> &'static str {
        match self {
            Self::Busy => "busy file or workspace",
            Self::Unsafe => "ambiguous ownership or lock",
            Self::Changed => "changed or inaccessible during inspection",
        }
    }
}

#[derive(Default)]
struct Inodes(HashSet<(u64, u64)>);

impl Inodes {
    fn first(&mut self, meta: &Metadata) -> bool {
        meta.nlink() == 1 || self.0.insert(files::identity(meta))
    }
}

//# SECURITY-BEGIN [cache.project-clean]
struct Inventory<'a> {
    action: Action,
    project: &'a File,
    root: &'a File,
    managed: Option<(u64, u64)>,
    inodes: &'a mut Inodes,
    report: &'a mut Report,
}

impl Inventory<'_> {
    fn visit(
        &mut self,
        file: &File,
        path: &mut PathBuf,
        inherited: Option<&'static str>,
        depth: u8,
    ) -> io::Result<()> {
        let meta = file.metadata()?;
        if meta.is_symlink() || !(meta.is_dir() || meta.is_file()) {
            self.report.skip("symbolic link or special file", path);
            return Ok(());
        }
        if meta.is_file() {
            self.account(&meta, path, inherited);
            return Ok(());
        }
        if Some(files::identity(&meta)) == self.managed {
            self.report.skip("managed cache counted separately", path);
            return Ok(());
        }
        if depth == 64 {
            self.report.skip("directory depth limit", path);
            return Ok(());
        }
        let protection = inherited.or_else(|| {
            if !files::owned(&meta) {
                Some("untrusted directory")
            } else if path == Path::new("packages") {
                Some("offline package sources")
            } else if files::nested(file, path) {
                Some("nested project")
            } else {
                None
            }
        });
        for name in files::names(file)? {
            path.push(&name);
            if files::handle(file, Path::new(&name))
                .and_then(|child| self.visit(&child, path, protection, depth + 1))
                .is_err()
            {
                self.report
                    .skip("inaccessible, changed or mounted path", path);
            }
            path.pop();
        }
        Ok(())
    }

    fn account(&mut self, meta: &Metadata, path: &Path, protection: Option<&'static str>) {
        if !self.inodes.first(meta) {
            return;
        }
        let (class, reason) = if let Some(reason) = protection {
            (Category::Protected, reason)
        } else if !files::owned(meta) || meta.nlink() != 1 {
            (Category::Unclassified, "foreign or multiply linked file")
        } else {
            match ownership::classify(self.root, path) {
                Ok((Category::Legacy, _))
                    if self.action == Action::Info && !ownership::confirmed(self.root, path) =>
                {
                    (
                        Category::Unclassified,
                        "unconfirmed workspace or staged output",
                    )
                }
                Ok(class) => class,
                Err(_) => (Category::Unclassified, "unreadable ownership evidence"),
            }
        };
        self.report.local.entry(class).or_default().add(meta);
        self.report
            .details
            .entry((class, reason))
            .or_default()
            .add(path, meta);
        if self.action == Action::Info {
            return;
        }
        if class == Category::Legacy {
            match files::select(
                self.project,
                self.root,
                path,
                meta,
                self.action == Action::Clean,
            ) {
                Ok(()) => {
                    self.report.selected.add(meta);
                    self.report
                        .selections
                        .entry(reason)
                        .or_default()
                        .add(path, meta);
                }
                Err(skip) => self.report.skip(skip.reason(), path),
            }
        } else if class == Category::Unclassified || protection.is_some() {
            self.report.skip(reason, path);
        }
    }
}

/// Account for a package without loading dependencies, invoking any tool, or
/// creating workspaces. Preview and cleanup take the same nonblocking locks.
///
/// # Errors
/// Returns invalid project or cache configuration and top-level access errors.
pub fn maintain(input: &Path, action: Action) -> io::Result<Report> {
    let (project, canonical) = files::project(input)?;
    let cache = super::location()?.to_owned();
    let managed = cache.join("terrane-v1");
    let mut report = Report {
        project: canonical,
        cache,
        ..Report::default()
    };
    let mut inodes = Inodes::default();
    let root = match files::handle(&project, Path::new(".trn")) {
        Ok(file) if file.metadata()?.is_dir() => Some(file),
        Ok(_) => {
            report.skip(
                "symbolic link or non-directory project storage",
                Path::new(""),
            );
            None
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => None,
        Err(e) => return Err(e),
    };
    if let Some(root) = &root {
        Inventory {
            action,
            project: &project,
            root,
            inodes: &mut inodes,
            report: &mut report,
            managed: managed.metadata().ok().map(|meta| files::identity(&meta)),
        }
        .visit(root, &mut PathBuf::new(), None, 0)?;
    }
    if action == Action::Info {
        shared::inspect(&managed, root.as_ref(), &mut report, &mut inodes)?;
    }
    Ok(report)
}
//# SECURITY-END [cache.project-clean]
