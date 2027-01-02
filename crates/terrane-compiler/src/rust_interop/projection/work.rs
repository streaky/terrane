//! Test-only counters placed at the producer and Rustdoc acquisition boundaries.
use std::cell::Cell;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
struct Work {
    rustdoc_acquisitions: usize,
    rustdoc_generations: usize,
    interfaces: usize,
    editor_interfaces: usize,
    typed_declarations: usize,
    bindings: usize,
    compiled_probes: usize,
}

thread_local! {
    static WORK: Cell<Work> = Cell::new(Work::default());
}

fn record(update: impl FnOnce(&mut Work)) {
    let mut work = WORK.get();
    update(&mut work);
    WORK.set(work);
}

pub(super) fn rustdoc_acquisition() {
    record(|work| work.rustdoc_acquisitions += 1);
}

pub(super) fn rustdoc_generation() {
    record(|work| work.rustdoc_generations += 1);
}

pub(super) fn interface_production() {
    record(|work| work.interfaces += 1);
}

pub(super) fn editor_interface_production() {
    record(|work| work.editor_interfaces += 1);
}

pub(crate) fn typed_declaration_production() {
    record(|work| work.typed_declarations += 1);
}

pub(super) fn binding_production() {
    record(|work| work.bindings += 1);
}

fn measure<T>(operation: impl FnOnce() -> T) -> (T, Work) {
    WORK.set(Work::default());
    let before = terrane_rust_analysis::compiled_probes();
    let result = operation();
    let mut work = WORK.get();
    work.compiled_probes = terrane_rust_analysis::compiled_probes() - before;
    (result, work)
}

const NATIVE: &str = r"
pub trait Renderable {
    fn render(&self, label: String) -> String;
}
#[derive(Clone)]
pub struct First;
impl Renderable for First {
    fn render(&self, label: String) -> String { label }
}
impl Renderable for bool {
    fn render(&self, label: String) -> String { label }
}
pub fn first() -> First { First }
pub fn render_many<T: Renderable>(values: Vec<T>) -> usize { values.len() }

pub struct Buffer(Vec<i64>);
impl Buffer {
    pub fn reserve(&mut self, additional: usize) { self.0.reserve(additional); }
}
pub fn buffer() -> Buffer { Buffer(Vec::new()) }

#[macro_export]
macro_rules! token_value_impl {
    ($value:literal) => { $value };
}
pub use token_value_impl as token_value;
";

const SOURCE: &str = "namespace app
from /core/collections import list
from /deps/projection-reuse import buffer, first, render_many
from /deps/projection-reuse/macros import token_value
function main;
    value = buffer;
    value.reserve; 1
    firsts = list; (first;), (first;)
    print; (render_many; firsts)
";

fn fixture() -> std::mem::DropGuard<PathBuf, impl FnOnce(PathBuf)> {
    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../target")
        .join(format!("projection-reuse-{}-{nonce}", std::process::id()));
    let root = std::mem::DropGuard::new(root, |root| {
        let _ = fs::remove_dir_all(root);
    });
    let package = root.join("vendor/projection-reuse-1.0.0");
    for path in [package.join("src"), root.join(".cargo"), root.join("src")] {
        fs::create_dir_all(path).unwrap();
    }
    fs::write(
        root.join(".cargo/config.toml"),
        "[source.crates-io]\nreplace-with = 'fixture'\n[source.fixture]\ndirectory = 'vendor'\n",
    )
    .unwrap();
    fs::write(
        root.join("package.toml"),
        "package = 'projection-reuse-application'\n[namespaces]\napp = 'src'\n[rust-dependencies.projection-reuse]\nversion = '=1.0.0'\n",
    )
    .unwrap();
    fs::write(
        package.join("Cargo.toml"),
        "[package]\nname = 'projection-reuse'\nversion = '1.0.0'\nedition = '2024'\n",
    )
    .unwrap();
    fs::write(
        package.join(".cargo-checksum.json"),
        r#"{"files":{},"package":null}"#,
    )
    .unwrap();
    fs::write(package.join("src/lib.rs"), NATIVE).unwrap();
    root
}

#[test]
fn reuse_graph() {
    let root = fixture();
    let write_source = |text: &str| fs::write(root.join("src/main.trn"), text).unwrap();
    let compile = || {
        let package = crate::Package::load(root.as_path()).unwrap();
        measure(|| crate::compile_package(&package).unwrap_or_else(|failure| panic!("{failure:?}")))
    };
    let artifact = root.join(".trn/dependencies/projection.json");
    write_source(SOURCE);
    let (cold, produced) = compile();
    let original_artifact = fs::read(&artifact).unwrap();
    assert_eq!(produced.interfaces, 1);
    assert_eq!(produced.editor_interfaces, 1);
    assert_eq!(produced.bindings, 1);
    assert!(produced.typed_declarations > 0);
    assert!(produced.rustdoc_acquisitions > 0);
    assert!(produced.rustdoc_generations > 0);
    assert!(produced.compiled_probes > 0);
    let projection: super::Projection = serde_json::from_slice(&original_artifact).unwrap();
    assert!(!projection.checked_calls.is_empty());
    let macro_declaration = projection
        .interface_inventory
        .item(Some("/deps/projection-reuse/macros"), "token_value")
        .expect("published expression macro declaration");
    assert_eq!(
        macro_declaration.macro_signature,
        Some(terrane_interface_ir::MacroSignature::expression()),
    );
    assert!(macro_declaration.parameters(false).is_none());

    let edited = SOURCE.replace("reserve; 1", "reserve; 2");
    write_source(&edited);
    let (warm, reused) = compile();
    assert_ne!(cold.rust, warm.rust);
    assert_eq!(
        Some(
            cold.native_dependency_identity()
                .expect("resolved native build")
        ),
        warm.native_dependency_identity()
    );
    assert_eq!(reused, Work::default());
    assert_eq!(fs::read(&artifact).unwrap(), original_artifact);

    // Keep the imports and the first instantiation. Extending an existing
    // batch with a new type must not rebuild the first type's proof.
    write_source(&format!(
        "{edited}    flags = list; true, false\n    print; (render_many; flags)\n"
    ));
    let (extended, instantiated) = compile();
    assert_ne!(warm.rust, extended.rust);
    assert_eq!(
        instantiated,
        Work {
            compiled_probes: 1,
            ..Work::default()
        }
    );
    assert_eq!(fs::read(&artifact).unwrap(), original_artifact);
    assert_eq!(compile().1, Work::default());
}

#[test]
fn open_owners_wait_for_selection() {
    let root = fixture();
    fs::write(root.join("src/main.trn"), SOURCE).unwrap();
    fs::write(
        root.join("vendor/projection-reuse-1.0.0/src/lib.rs"),
        "pub struct Closed;\npub struct Open<T: Clone>(pub T);\npub enum Pending<V> { Ready(V), Waiting }\n",
    ).unwrap();
    let package = crate::Package::load(root.as_path()).unwrap();
    let (projection, work) =
        measure(|| super::resolve(&root, &package.rust_dependencies, None).unwrap());
    for name in ["Open", "Pending"] {
        let item = projection.item("/deps/projection-reuse", name).unwrap();
        assert!(matches!(&item.kind,
            super::ProjectedKind::ForeignType { generic_parameters, .. }
            | super::ProjectedKind::Enum { generic_parameters, .. } if !generic_parameters.is_empty()));
    }
    let closed = projection.item("/deps/projection-reuse", "Closed").unwrap();
    assert!(matches!(
        closed.kind,
        super::ProjectedKind::ForeignType {
            send: true,
            sync: true,
            ..
        }
    ));
    // Only Closed's two auto traits: even unsuccessful submissions count.
    assert_eq!(work.compiled_probes, 2);
}

#[test]
fn resolved_build_is_not_interface_demand() {
    let root = fixture();
    fs::write(root.join("src/main.trn"), SOURCE).unwrap();
    let package = crate::Package::load(root.as_path()).unwrap();
    let resolve = |demands| super::resolve(&root, &package.rust_dependencies, demands).unwrap();
    let complete = resolve(None);
    let demands = [("/deps/projection-reuse".to_owned(), "first".to_owned())]
        .into_iter()
        .collect();
    let (selected, recomputed) = measure(|| resolve(Some(&demands)));
    assert_eq!(recomputed.interfaces, 1);
    assert_eq!(recomputed.editor_interfaces, 1);
    assert!(recomputed.typed_declarations > 0);
    assert_eq!(recomputed.compiled_probes, 0);
    assert_ne!(complete.cache_identity, selected.cache_identity);
    assert_eq!(
        complete.native_build_identity(),
        selected.native_build_identity()
    );

    // The same Cargo name, version, features and public signature can come from
    // a different build. A mutable vendored package is not a frozen archive.
    fs::write(
        root.join("vendor/projection-reuse-1.0.0/src/lib.rs"),
        NATIVE.replace("values.len()", "values.len() + 1"),
    )
    .unwrap();
    let changed = resolve(Some(&demands));
    assert_ne!(
        changed.native_build_identity(),
        selected.native_build_identity()
    );
    assert_eq!(
        changed.item("/deps/projection-reuse", "first"),
        selected.item("/deps/projection-reuse", "first"),
    );
}
