use super::*;

fn scratch(case: &str) -> impl std::ops::Deref<Target = PathBuf> {
    // The contained Cargo process cannot see sibling packages under /tmp.
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../target")
        .canonicalize()
        .unwrap()
        .join(format!(
            "terrane-rustdoc-prune-{case}-{}",
            std::process::id()
        ));
    fs::create_dir(&path).unwrap();
    std::mem::DropGuard::new(path, |path| {
        let _ = fs::remove_dir_all(path);
    })
}

fn write_slot(path: &Path) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, b"cache fixture").unwrap();
}

#[test]
fn keeps_roles_and_versions() {
    let workspace = scratch("versions");
    let cache = workspace.join("target/terrane-rustdoc-cache");
    let slot = |version, target, owner| {
        rustdoc_cache_path(&cache, version, "fixture", Some(target), owner)
    };
    let owner_v1 = slot("fixture@1.0.0", "host", true);
    let owner_v2 = slot("fixture@2.0.0", "host", true);
    let dependency_v2 = slot("fixture@2.0.0", "host", false);
    let obsolete = [
        slot("fixture@0.1.0", "host", true),
        slot("fixture@1.0.0", "old-target", true),
        slot("fixture@1.0.0", "host", false),
    ];
    let unrelated = [
        cache.join("owner/notes/readme"),
        cache.join(format!("unknown-role/{:064x}/other.json", 1)),
    ];
    let required = [owner_v1, owner_v2, dependency_v2];
    for path in required.iter().chain(&obsolete).chain(&unrelated) {
        write_slot(path);
    }
    let named_file = cache.join(format!("dependency/{:064x}", 2));
    fs::write(&named_file, b"not a slot directory").unwrap();

    let live = required
        .iter()
        .map(|path| path.parent().unwrap().to_owned())
        .collect();
    prune_rustdoc_cache(&workspace, &live).unwrap();

    assert!(required.iter().chain(&unrelated).all(|path| path.is_file()));
    assert!(named_file.is_file());
    assert!(obsolete.iter().all(|path| !path.parent().unwrap().exists()));
    assert!(cache.join("rustdoc.lock").is_file());
}

#[cfg(unix)]
#[test]
fn skips_shared_target() {
    let workspace = scratch("shared");
    let shared_target = workspace.join("shared-target");
    let cache = shared_target.join("terrane-rustdoc-cache");
    let slot = rustdoc_cache_path(&cache, "other@1.0.0", "other", None, true);
    write_slot(&slot);
    std::os::unix::fs::symlink(&shared_target, workspace.join("target")).unwrap();

    prune_rustdoc_cache(&workspace, &BTreeSet::new()).unwrap();

    assert!(slot.is_file());
    assert!(!cache.join("rustdoc.lock").exists());
}

#[test]
fn prunes_only_on_local_success() {
    use super::super::{ResolutionOutcome, resolve, test_support::dependency};

    let root = scratch("resolution");
    let fixture = root.join("fixture");
    fs::create_dir_all(fixture.join("src")).unwrap();
    fs::write(
        fixture.join("Cargo.toml"),
        "[package]\nname = \"prune-fixture\"\nversion = \"1.0.0\"\nedition = \"2024\"\n",
    )
    .unwrap();
    let source = fixture.join("src/lib.rs");
    fs::write(&source, "pub fn value() -> u32 { 1 }\n").unwrap();
    fs::create_dir(root.join(".cargo")).unwrap();
    fs::write(
        root.join(".cargo/config.toml"),
        format!(
            "[net]\noffline = true\n[patch.crates-io]\nprune-fixture = {{ path = {fixture:?} }}\n"
        ),
    )
    .unwrap();
    let dependencies = [dependency("prune-fixture", "prune-fixture", &[])];
    let workspace = root.join(".trn/dependencies");
    let cache = workspace.join("target/terrane-rustdoc-cache");
    let obsolete = rustdoc_cache_path(&cache, "prune-fixture@0.1.0", "prune_fixture", None, false);
    write_slot(&obsolete);

    resolve(&root, &dependencies, None).unwrap();
    assert!(!obsolete.exists());
    let retained = fs::read_dir(cache.join("dependency"))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect::<Vec<_>>();
    assert_eq!(retained.len(), 1);
    let retained = retained[0].join("prune_fixture.json");
    assert!(retained.is_file());

    write_slot(&obsolete);
    let legacy = workspace.join("owner-rustdoc/prune_fixture.json");
    write_slot(&legacy);
    // A new consumer selection must still use the same native projection.
    fs::write(
        root.join("package.toml"),
        "package = 'app'\n[consumers.http]\ncommand = 'generate'\ndeclarations = ['/app::route']\n",
    )
    .unwrap();
    let exact = resolve(&root, &dependencies, None).unwrap();
    assert_eq!(exact.resolution.outcome, ResolutionOutcome::ExactCache);
    assert!(!legacy.exists());
    assert!(obsolete.is_file());
    assert!(retained.is_file());

    fs::write(&source, "pub fn value() -> MissingReturnType { loop {} }\n").unwrap();
    resolve(&root, &dependencies, None).unwrap_err();
    assert!(obsolete.is_file());
    assert!(retained.is_file());
}
