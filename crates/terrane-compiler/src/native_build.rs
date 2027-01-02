//! Shared generated-Cargo crate preparation for CLI artifacts and host consumer tools.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use crate::native_hydration::{Scratch, verify_generated_lock};
use crate::native_snapshot::{DependencySnapshot, local_manifests};
use terrane_rust_analysis::CargoBuild;

mod overlap;

#[derive(Debug)]
pub struct NativeBuildError(String);

impl NativeBuildError {
    fn backend(message: String) -> Self {
        Self(message)
    }
}

impl std::fmt::Display for NativeBuildError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl std::error::Error for NativeBuildError {}

pub(crate) fn write_if_changed(path: &Path, content: &[u8]) -> std::io::Result<()> {
    if fs::read(path).is_ok_and(|existing| existing == content) {
        return Ok(());
    }
    fs::write(path, content)
}
#[derive(Clone, Copy)]
pub enum UnsafeCodePolicy {
    Forbid,
    MaintainedModules,
}

impl UnsafeCodePolicy {
    const fn lint_level(self) -> &'static str {
        match self {
            Self::Forbid => "forbid",
            Self::MaintainedModules => "deny",
        }
    }
}

#[derive(Clone, Copy)]
pub enum GeneratedCrateRole {
    Application,
    Inspection,
    UnitTest,
    IntegrationTest,
    EndToEndTest,
    ConsumerTool,
}

impl GeneratedCrateRole {
    #[must_use]
    pub const fn directory(self) -> &'static str {
        match self {
            Self::Application => "application",
            Self::Inspection => "application-debug",
            Self::UnitTest => "test-unit",
            Self::IntegrationTest => "test-integration",
            Self::EndToEndTest => "test-end-to-end",
            Self::ConsumerTool => "consumer-tool",
        }
    }

    /// Hold from before the first generated write through artifact publication.
    /// Cargo's target lock does not cover the inputs read before it starts.
    ///
    /// # Errors
    /// Returns a diagnostic if the lock directory or file cannot be opened or locked.
    pub fn lock_workspace(self, root: &Path) -> Result<fs::File, String> {
        let locks = root.join(".trn/locks");
        fs::create_dir_all(&locks)
            .map_err(|error| format!("cannot create build lock directory: {error}"))?;
        let path = locks.join(format!("{}.lock", self.directory()));
        let lock = fs::OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(&path)
            .map_err(|error| format!("cannot open build lock {}: {error}", path.display()))?;
        lock.lock()
            .map_err(|error| format!("cannot acquire build lock {}: {error}", path.display()))?;
        Ok(lock)
    }

    #[must_use]
    pub const fn cargo_name(self) -> &'static str {
        match self {
            Self::Application => "terrane_program_application",
            Self::Inspection => "terrane_program_application_debug",
            Self::UnitTest => "terrane_program_test_unit",
            Self::IntegrationTest => "terrane_program_test_integration",
            Self::EndToEndTest => "terrane_program_test_end_to_end",
            Self::ConsumerTool => "terrane_consumer_tool",
        }
    }
}

#[derive(Clone, Copy)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "Generated Cargo features are independent additive requirements, not mutually exclusive runtime states"
)]
pub struct GeneratedCrateOptions {
    pub role: GeneratedCrateRole,
    pub panic: crate::PanicProfile,
    pub uses_child_process: bool,
    pub uses_process_signals: bool,
    pub uses_platform_support: bool,
    pub uses_regex_support: bool,
    pub uses_async_runtime: bool,
    pub uses_tokio_blocking: bool,
    pub uses_tokio_sync: bool,
    pub build_toolchain: crate::BuildToolchain,
    pub unsafe_code: UnsafeCodePolicy,
    pub artifact: crate::ArtifactKind,
}

fn base_generated_manifest(unsafe_code: UnsafeCodePolicy, role: GeneratedCrateRole) -> String {
    format!(
        "[package]\nname = {:?}\nversion = \"0.0.0\"\nedition = \"2024\"\nrust-version = {:?}\n\n\
         [package.metadata.terrane]\nunicode-data-version = {:?}\n\n\
         [lints.rust]\nunsafe_code = {:?}\n\n\
         [dependencies]\nterrane-int-support = {{ path = \"support/terrane-int-support\" }}\n\
         terrane-collection-support = {{ path = \"support/terrane-collection-support\" }}\n\
         terrane-scalar-support = {{ path = \"support/terrane-scalar-support\" }}\n\
         terrane-string-support = {{ path = \"support/terrane-string-support\" }}\n\
         terrane-document-support = {{ path = \"support/terrane-document-support\" }}\n\
         terrane-stream-abi = {{ path = \"support/terrane-stream-abi\" }}\n",
        role.cargo_name(),
        crate::BUILD_TOOLCHAIN,
        crate::UNICODE_DATA_VERSION,
        unsafe_code.lint_level()
    )
}

// Distinguish only the root crate: salting RUSTFLAGS would also invalidate
// every shared dependency.
fn append_workspace_feature(
    manifest: &mut String,
    directory: &Path,
) -> Result<(), NativeBuildError> {
    let workspace = directory.canonicalize().map_err(|error| {
        NativeBuildError::backend(format!("cannot identify generated workspace: {error}"))
    })?;
    let mut identity = crate::cache_io::HashWriter::new();
    identity.part(workspace.as_os_str().as_encoded_bytes());
    let feature = format!("terrane-workspace-{}", identity.finish_hex());
    writeln!(
        manifest,
        "\n[features]\ndefault = [\"{feature}\"]\n{feature} = []"
    )
    .expect("writing to a string cannot fail");
    Ok(())
}

fn append_build_profiles(manifest: &mut String, panic: crate::PanicProfile) {
    if panic == crate::PanicProfile::Abort {
        manifest.push_str("\n[profile.dev]\npanic = \"abort\"\n");
    }
    for (name, parent, profile) in [
        (
            "terrane-debug",
            "dev",
            crate::debugging::DEBUG_ARTIFACT_PROFILE,
        ),
        (
            "terrane-profile",
            "release",
            crate::profiling::CPU_ARTIFACT_PROFILE,
        ),
    ] {
        writeln!(manifest, "\n[profile.{name}]\ninherits = {parent:?}")
            .expect("writing to a string cannot fail");
        writeln!(manifest, "opt-level = {}", profile.optimization)
            .expect("writing to a string cannot fail");
        writeln!(manifest, "debug = {}", profile.cargo_debug)
            .expect("writing to a string cannot fail");
        writeln!(manifest, "strip = {:?}", profile.stripping)
            .expect("writing to a string cannot fail");
        writeln!(manifest, "lto = {:?}", profile.lto).expect("writing to a string cannot fail");
        writeln!(manifest, "codegen-units = {}", profile.codegen_units)
            .expect("writing to a string cannot fail");
        if panic == crate::PanicProfile::Abort {
            manifest.push_str("panic = \"abort\"\n");
        }
    }
    manifest.push_str("\n[profile.release]\nopt-level = 3\nlto = \"fat\"\ncodegen-units = 1\n");
}

fn remove_obsolete_generated_sources(
    root: &Path,
    files: &[crate::rust_ir::RenderedFile],
) -> std::io::Result<()> {
    for entry in fs::read_dir(root.join("src"))? {
        let entry = entry?;
        let path = entry.path();
        let relative = path
            .strip_prefix(root)
            .expect("generated source entry belongs to its crate");
        if path.extension().is_some_and(|extension| extension == "rs")
            && entry.file_type()?.is_file()
            && !files.iter().any(|file| Path::new(&file.path) == relative)
        {
            fs::remove_file(path)?;
        }
    }
    Ok(())
}

/// Write a role-owned generated crate, preserving unchanged inputs and retiring
/// obsolete source/support files.
///
/// # Errors
///
/// Returns filesystem failures while preparing the native workspace.
pub fn write_generated_crate(
    directory: &Path,
    rust_files: &[crate::rust_ir::RenderedFile],
    units: &[crate::SourceUnit],
    rust_dependencies: &[crate::RustDependency],
    options: GeneratedCrateOptions,
) -> Result<(), NativeBuildError> {
    fs::create_dir_all(directory.join("src")).map_err(|error| {
        NativeBuildError::backend(format!("cannot create generated crate: {error}"))
    })?;
    remove_obsolete_generated_sources(directory, rust_files).map_err(|error| {
        NativeBuildError::backend(format!("cannot remove obsolete source: {error}"))
    })?;
    for (name, required) in [
        ("terrane-platform-support", options.uses_platform_support),
        ("terrane-signal-support", options.uses_process_signals),
        ("terrane-regex-support", options.uses_regex_support),
    ] {
        let obsolete = directory.join("support").join(name);
        if !required && obsolete.is_dir() {
            fs::remove_dir_all(obsolete).map_err(|error| {
                NativeBuildError::backend(format!(
                    "cannot remove obsolete generated support: {error}"
                ))
            })?;
        }
    }
    let mut manifest = base_generated_manifest(options.unsafe_code, options.role);
    write_runtime_dependencies(&mut manifest, rust_dependencies, options);
    let target_tables = rust_dependencies
        .iter()
        .map(crate::RustDependency::cargo_manifest_table)
        .filter(|table| table != "dependencies")
        .collect::<BTreeSet<_>>();
    for table in target_tables {
        writeln!(manifest, "\n[{table}]").expect("writing to a string cannot fail");
        for dependency in rust_dependencies
            .iter()
            .filter(|dependency| dependency.cargo_manifest_table() == table)
        {
            write_rust_dependency(&mut manifest, dependency);
        }
    }
    if options.artifact == crate::ArtifactKind::DynamicLibrary {
        manifest.push_str("\n[lib]\ncrate-type = [\"cdylib\"]\n");
    }
    append_workspace_feature(&mut manifest, directory)?;
    append_build_profiles(&mut manifest, options.panic);
    manifest.push_str("\n[workspace]\n");
    write_if_changed(&directory.join("Cargo.toml"), manifest.as_bytes()).map_err(|error| {
        NativeBuildError::backend(format!("cannot write generated manifest: {error}"))
    })?;
    let toolchain_path = directory.join("rust-toolchain.toml");
    if options.build_toolchain == crate::BuildToolchain::Pinned {
        let toolchain = format!(
            "[toolchain]\nchannel = {:?}\nprofile = \"minimal\"\n",
            crate::BUILD_TOOLCHAIN
        );
        write_if_changed(&toolchain_path, toolchain.as_bytes()).map_err(|error| {
            NativeBuildError::backend(format!("cannot write generated toolchain pin: {error}"))
        })?;
    } else if toolchain_path.exists() {
        fs::remove_file(&toolchain_path).map_err(|error| {
            NativeBuildError::backend(format!("cannot remove generated toolchain pin: {error}"))
        })?;
    }
    write_generated_support(directory, options).map_err(|error| {
        NativeBuildError::backend(format!("cannot write generated runtime support: {error}"))
    })?;
    for rust_file in rust_files {
        let path = directory.join(&rust_file.path);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|error| {
                NativeBuildError::backend(format!(
                    "cannot create generated source directory: {error}"
                ))
            })?;
        }
        write_if_changed(&path, rust_file.contents.as_bytes()).map_err(|error| {
            NativeBuildError::backend(format!("cannot write generated Rust: {error}"))
        })?;
    }
    let mut sources = String::from("version = 1\n\n");
    for unit in units {
        write!(
            sources,
            "[[sources]]\npath = {:?}\n",
            unit.relative_path.to_string_lossy()
        )
        .expect("writing to a String cannot fail");
    }
    writeln!(
        sources,
        "rust-toolchain = {:?}",
        match options.build_toolchain {
            crate::BuildToolchain::Pinned => crate::BUILD_TOOLCHAIN,
            crate::BuildToolchain::System => "system",
        }
    )
    .expect("writing to a String cannot fail");
    write_if_changed(&directory.join("terrane-build.toml"), sources.as_bytes()).map_err(
        |error| NativeBuildError::backend(format!("cannot write build metadata: {error}")),
    )?;
    Ok(())
}

fn write_runtime_dependencies(
    manifest: &mut String,
    rust_dependencies: &[crate::RustDependency],
    options: GeneratedCrateOptions,
) {
    if options.uses_platform_support {
        manifest.push_str("terrane-platform-support = { path = \"support/terrane-platform-support\", default-features = false");
        match (options.uses_child_process, options.uses_process_signals) {
            (true, true) => {
                manifest.push_str(", features = [\"child-process\", \"process-signals\"]");
            }
            (true, false) => manifest.push_str(", features = [\"child-process\"]"),
            (false, true) => manifest.push_str(", features = [\"process-signals\"]"),
            (false, false) => {}
        }
        manifest.push_str(" }\n");
    }
    if options.uses_regex_support {
        manifest.push_str("terrane-regex-support = { path = \"support/terrane-regex-support\" }\n");
    }
    let dependencies =
        if options.uses_async_runtime || options.uses_tokio_blocking || options.uses_tokio_sync {
            let mut required_features = vec!["rt"];
            if options.uses_async_runtime {
                required_features.extend(["macros", "rt-multi-thread", "time"]);
            }
            if options.uses_tokio_sync {
                required_features.push("sync");
            }
            crate::with_tokio_runtime(rust_dependencies, &required_features)
        } else {
            rust_dependencies.to_vec()
        };
    for dependency in dependencies
        .iter()
        .filter(|dependency| dependency.cargo_manifest_table() == "dependencies")
    {
        write_rust_dependency(manifest, dependency);
    }
}

fn write_rust_dependency(manifest: &mut String, dependency: &crate::RustDependency) {
    manifest.push_str(&dependency.cargo_dependency_spec());
}

fn write_generated_support(
    directory: &Path,
    options: GeneratedCrateOptions,
) -> std::io::Result<()> {
    let int = directory.join("support/terrane-int-support");
    let collection = directory.join("support/terrane-collection-support");
    let scalar = directory.join("support/terrane-scalar-support");
    let string = directory.join("support/terrane-string-support");
    let document = directory.join("support/terrane-document-support");
    let stream = directory.join("support/terrane-stream-abi");
    fs::create_dir_all(int.join("src"))?;
    fs::create_dir_all(collection.join("src"))?;
    fs::create_dir_all(scalar.join("src"))?;
    fs::create_dir_all(string.join("src"))?;
    fs::create_dir_all(document.join("src"))?;
    fs::create_dir_all(stream.join("src"))?;
    write_if_changed(
        &int.join("Cargo.toml"),
        format!("[package]\nname = \"terrane-int-support\"\nversion = \"0.1.0\"\nedition = \"2024\"\nrust-version = {:?}\n\n[dependencies]\nnum-bigint = {{ version = \"0.4\", features = [\"std\"] }}\nnum-integer = \"0.1\"\nnum-traits = \"0.2\"\n", crate::BUILD_TOOLCHAIN).as_bytes(),
    )?;
    write_if_changed(
        &collection.join("Cargo.toml"),
        crate::collection_support_manifest().as_bytes(),
    )?;
    write_if_changed(
        &collection.join("src/lib.rs"),
        include_bytes!("../../terrane-collection-support/src/lib.rs"),
    )?;
    write_if_changed(
        &int.join("src/lib.rs"),
        include_bytes!("../../terrane-int-support/src/lib.rs"),
    )?;
    write_if_changed(
        &scalar.join("Cargo.toml"),
        format!("[package]\nname = \"terrane-scalar-support\"\nversion = \"0.1.0\"\nedition = \"2024\"\nrust-version = {:?}\n\n[dependencies]\nterrane-int-support = {{ path = \"../terrane-int-support\" }}\n", crate::BUILD_TOOLCHAIN).as_bytes(),
    )?;
    write_if_changed(
        &scalar.join("src/lib.rs"),
        include_bytes!("../../terrane-scalar-support/src/lib.rs"),
    )?;
    write_if_changed(
        &string.join("Cargo.toml"),
        crate::string_support_manifest().as_bytes(),
    )?;
    write_if_changed(
        &string.join("src/lib.rs"),
        include_bytes!("../../terrane-string-support/src/lib.rs"),
    )?;
    write_if_changed(
        &document.join("Cargo.toml"),
        format!("[package]\nname = \"terrane-document-support\"\nversion = \"0.1.0\"\nedition = \"2024\"\nrust-version = {:?}\n\n[dependencies]\nserde = \"1\"\nserde_json = {{ version = \"1\", features = [\"raw_value\"] }}\njson-event-parser = \"=0.2.3\"\nurl = \"2.5\"\nyaml-rust2 = \"=0.10.4\"\n", crate::BUILD_TOOLCHAIN).as_bytes(),
    )?;
    write_if_changed(
        &document.join("src/lib.rs"),
        include_bytes!("../../terrane-document-support/src/lib.rs"),
    )?;
    write_if_changed(
        &document.join("src/yaml_events.rs"),
        include_bytes!("../../terrane-document-support/src/yaml_events.rs"),
    )?;
    write_if_changed(
        &document.join("src/native.rs"),
        include_bytes!("../../terrane-document-support/src/native.rs"),
    )?;
    write_if_changed(
        &document.join("src/native_serialize.rs"),
        include_bytes!("../../terrane-document-support/src/native_serialize.rs"),
    )?;
    write_if_changed(
        &stream.join("Cargo.toml"),
        format!("[package]\nname = \"terrane-stream-abi\"\nversion = \"0.1.0\"\nedition = \"2024\"\nrust-version = {:?}\n\n[dependencies]\nlibc = \"0.2\"\nrustix = {{ version = \"1\", features = [\"fs\"] }}\n", crate::BUILD_TOOLCHAIN).as_bytes(),
    )?;
    write_if_changed(
        &stream.join("src/lib.rs"),
        include_bytes!("../../terrane-stream-abi/src/lib.rs"),
    )?;
    if options.uses_platform_support {
        crate::write_platform_support(&directory.join("support"), options.uses_process_signals)?;
    }
    if options.uses_regex_support {
        write_regex_support(&directory.join("support"))?;
    }
    Ok(())
}

/// Publishes the bundled regex adapter beside the other generated support crates.
///
/// # Errors
///
/// Returns an I/O error if the support directory cannot be written.
///
/// # Panics
///
/// Panics if the embedded support manifest has no dependency section.
pub fn write_regex_support(directory: &Path) -> std::io::Result<()> {
    let regex = directory.join("terrane-regex-support");
    fs::create_dir_all(regex.join("src"))?;
    write_if_changed(
        &regex.join("Cargo.toml"),
        crate::regex_support_manifest().as_bytes(),
    )?;
    write_if_changed(
        &regex.join("src/lib.rs"),
        include_bytes!("../../terrane-regex-support/src/lib.rs"),
    )
}

/// Select compatible Cargo intermediates, not a final executable target.
/// The cache chooses an idle build directory for this graph and retains
/// exclusive use of it through artifact publication.
fn intermediate_directory(
    root: &Path,
    compilation: &crate::Compilation,
    contained: bool,
    profile: Option<&str>,
    verified: Option<terrane_rust_analysis::cargo_graph::Metadata>,
) -> std::io::Result<CargoBuild> {
    let placement = compilation
        .dependency_snapshot
        .as_deref()
        .filter(|_| profile.is_some() && std::env::var_os("TERRANE_COVERAGE_DIR").is_none())
        .map(|snapshot| &snapshot.placement);
    if let Some(policy @ crate::shared_cache::overlap::Placement::Registry { configuration, .. }) =
        placement
        && let Some(scope) = overlap::scope(root, contained, configuration)
        && let Some(build) = policy.try_build(&scope)?
    {
        return Ok(build);
    }
    let mut identity = crate::cache_io::HashWriter::new();
    identity.part(crate::BUILD_TOOLCHAIN.as_bytes());
    identity.part(if contained { b"contained" } else { b"host" });
    if let Some(graph) = compilation.native_dependency_identity() {
        identity.part(graph.as_bytes());
    } else if !compilation.rust_dependencies.is_empty() {
        identity.part(root.as_os_str().as_encoded_bytes());
    }
    // A workspace-supplied Cargo config can replace registry sources or
    // compiler commands independently of the package manifest.
    for ancestor in root.ancestors() {
        for config in [".cargo/config.toml", ".cargo/config"] {
            let path = ancestor.join(config);
            if path.is_file() {
                identity.part(path.as_os_str().as_encoded_bytes());
                identity.part(&fs::read(path)?);
            }
        }
    }
    let mut build = crate::shared_cache::native_build(identity.finish_hex())?;
    if contained
        && let (Some(crate::shared_cache::overlap::Placement::Mixed(plan)), Some(profile)) =
            (placement, profile)
    {
        overlap::attach(root, plan, &mut build, profile, verified)?;
    }
    Ok(build)
}

/// Cargo's two output trees are writable only while the lane is leased.
#[derive(Debug)]
pub struct NativeOutputs {
    pub target: PathBuf,
    pub intermediates: CargoBuild,
    _permit: terrane_rust_analysis::TestBuild,
}

/// Prepare a native Cargo process using the same fetch, containment and toolchain
/// policy for ordinary artifacts and host-side consumer executables.
/// The caller must hold the role's workspace lock for a shared project crate.
/// Keep the returned cache lease alive through publication of the finished artifact.
///
/// # Errors
///
/// Returns dependency-fetch or generated workspace preparation failures.
pub fn prepare_cargo_command(
    crate_dir: &Path,
    compilation: &crate::Compilation,
    role: GeneratedCrateRole,
    profile: &str,
) -> Result<(Command, NativeOutputs), NativeBuildError> {
    prepare_cargo_command_in(crate_dir, compilation, role, profile, None)
}

/// The tool slot, not the source package, owns the generated crate and its
/// lock. Preserve the provider's Cargo configuration for every Cargo command.
pub(crate) fn prepare_tool_cargo_command(
    crate_dir: &Path,
    target_dir: &Path,
    compilation: &crate::Compilation,
    cwd: &Path,
) -> Result<(Command, NativeOutputs), NativeBuildError> {
    prepare_cargo_command_in(
        crate_dir,
        compilation,
        GeneratedCrateRole::ConsumerTool,
        "debug",
        Some((cwd, target_dir)),
    )
}

fn prepare_cargo_command_in(
    crate_dir: &Path,
    compilation: &crate::Compilation,
    role: GeneratedCrateRole,
    profile: &str,
    tool: Option<(&Path, &Path)>,
) -> Result<(Command, NativeOutputs), NativeBuildError> {
    let has_rust_dependencies = !compilation.rust_dependencies.is_empty();
    let containment = compilation.dependency_containment;
    let contained = has_rust_dependencies
        && containment == crate::rust_interop::projection::Containment::Enforced;
    let root = crate_dir.canonicalize().map_err(|error| {
        NativeBuildError::backend(format!("cannot canonicalize generated crate: {error}"))
    })?;
    let cwd = tool.map_or(root.as_path(), |(cwd, _)| cwd);
    let mut verified = None;
    if has_rust_dependencies {
        if let Some(snapshot) = &compilation.dependency_snapshot {
            verified = prepare_locked_workspace(&root, cwd, role, snapshot)
                .map_err(NativeBuildError::backend)?;
        } else {
            require_cargo_success(
                run_workspace_cargo(cwd, &root, &root, &["fetch"])
                    .map_err(NativeBuildError::backend)?,
                "dependency fetch",
            )
            .map_err(NativeBuildError::backend)?;
        }
        if !contained {
            eprintln!(
                "warning: generated dependency build containment is unavailable; using declared host tier"
            );
        }
    }
    let permit = terrane_rust_analysis::TestBuild::acquire().map_err(|error| {
        NativeBuildError::backend(format!("cannot schedule native build: {error}"))
    })?;
    let intermediates = intermediate_directory(
        cwd,
        compilation,
        contained,
        tool.is_none().then_some(profile),
        verified,
    )
    .map_err(|error| {
        NativeBuildError::backend(format!("cannot access native build cache: {error}"))
    })?;
    // Cargo links its final output into the target directory. Keep those
    // links on the same filesystem even when the project is on another mount.
    // Consumer tools retain their own staged workspace and executable.
    let target = if let Some((_, target_dir)) = tool {
        fs::create_dir_all(target_dir).and_then(|()| target_dir.canonicalize())
    } else {
        crate::shared_cache::native_target(&intermediates)
    }
    .map_err(|error| {
        NativeBuildError::backend(format!("cannot prepare Cargo target directory: {error}"))
    })?;
    let mut cargo = if contained {
        let mut command = Command::new("bwrap");
        command.args([
            "--die-with-parent",
            "--unshare-all",
            "--ro-bind",
            "/",
            "/",
            "--dev",
            "/dev",
            "--proc",
            "/proc",
            "--tmpfs",
            "/tmp",
        ]);
        if cwd != root && cwd.starts_with("/tmp") {
            // The private /tmp otherwise hides the provider's Cargo config.
            command.arg("--ro-bind").arg(cwd).arg(cwd);
        }
        command.arg("--bind").arg(&root).arg(&root);
        intermediates.bind(&mut command);
        // Separate bind mounts break hard links even on one filesystem.
        // Only the consumer's target lives outside the leased build tree.
        if tool.is_some() {
            command.arg("--bind").arg(&target).arg(&target);
        }
        command.args(["--", "cargo"]);
        command
    } else {
        Command::new("cargo")
    };
    crate::rust_interop::configure_cargo_command(&mut cargo);
    permit.configure(&mut cargo);
    configure_generated_toolchain(&mut cargo, crate_dir);
    cargo
        .current_dir(cwd)
        .env("CARGO_TARGET_DIR", &target)
        .env("CARGO_BUILD_BUILD_DIR", &intermediates.directory);
    Ok((
        cargo,
        NativeOutputs {
            target,
            intermediates,
            _permit: permit,
        },
    ))
}

fn prepare_locked_workspace(
    root: &Path,
    cwd: &Path,
    role: GeneratedCrateRole,
    snapshot: &DependencySnapshot,
) -> Result<Option<terrane_rust_analysis::cargo_graph::Metadata>, String> {
    let lock_path = root.join("Cargo.lock");
    let existing = match fs::read_to_string(&lock_path) {
        Ok(lock) => Some(lock),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
        Err(error) => return Err(format!("cannot read generated dependency lock: {error}")),
    };
    let compatible = existing
        .as_deref()
        .filter(|lock| verify_generated_lock(&snapshot.lock, lock, role.cargo_name()).is_ok());
    if compatible.is_some()
        && run_workspace_cargo(cwd, root, root, &["fetch", "--locked"])?
            .status
            .success()
    {
        return verify_local_manifests(cwd, root, root, snapshot);
    }

    // Resolve in a private copy, still using the effective Cargo configuration
    // of the real build and the toolchain selected by the generated crate.
    let staging = Scratch::create(root)?;
    let stage = staging.path();
    let staged_lock = stage.join("Cargo.lock");
    fs::copy(root.join("Cargo.toml"), stage.join("Cargo.toml"))
        .and_then(|_| std::os::unix::fs::symlink(root.join("src"), stage.join("src")))
        .and_then(|()| std::os::unix::fs::symlink(root.join("support"), stage.join("support")))
        // Reuse existing runtime-only pins if the lock still agrees with the snapshot.
        .and_then(|()| fs::write(&staged_lock, compatible.unwrap_or(&snapshot.lock)))
        .map_err(|error| format!("cannot stage generated dependency lock: {error}"))?;

    require_cargo_success(
        run_workspace_cargo(cwd, root, stage, &["fetch"])?,
        "dependency fetch",
    )?;
    let resolved = fs::read_to_string(&staged_lock)
        .map_err(|error| format!("cannot read staged generated dependency lock: {error}"))?;
    verify_generated_lock(&snapshot.lock, &resolved, role.cargo_name())?;
    verify_local_manifests(cwd, root, stage, snapshot)?;
    fs::rename(staged_lock, lock_path)
        .map(|()| None) // Staged metadata is not the final workspace's resolution.
        .map_err(|error| format!("cannot publish generated dependency lock: {error}"))
}

fn verify_local_manifests(
    cwd: &Path,
    root: &Path,
    workspace: &Path,
    snapshot: &DependencySnapshot,
) -> Result<Option<terrane_rust_analysis::cargo_graph::Metadata>, String> {
    if snapshot.local_manifests.is_empty() {
        return Ok(None);
    }
    let output = require_cargo_success(
        run_workspace_cargo(
            cwd,
            root,
            workspace,
            &["metadata", "--format-version", "1", "--frozen"],
        )?,
        "dependency metadata",
    )?;
    let metadata: terrane_rust_analysis::cargo_graph::Metadata =
        serde_json::from_slice(&output.stdout)
            .map_err(|error| format!("cannot decode generated Cargo metadata: {error}"))?;
    let actual = local_manifests(&metadata)?;
    if let Some(changed) = snapshot.local_manifests.difference(&actual).next() {
        return Err(format!(
            "generated Cargo workspace changed projected local dependency `{} {}` (expected manifest `{}`)",
            changed.name,
            changed.version,
            changed.manifest_path.display(),
        ));
    }
    Ok(Some(metadata))
}

fn run_workspace_cargo(
    cwd: &Path,
    root: &Path,
    workspace: &Path,
    args: &[&str],
) -> Result<Output, String> {
    let mut cargo = Command::new("cargo");
    crate::rust_interop::configure_cargo_command(&mut cargo);
    configure_generated_toolchain(&mut cargo, root);
    cargo
        .args(args)
        .arg("--manifest-path")
        .arg(workspace.join("Cargo.toml"))
        .current_dir(cwd)
        .output()
        .map_err(|error| {
            format!(
                "cannot run Cargo {} for generated dependencies: {error}",
                args[0]
            )
        })
}

fn require_cargo_success(output: Output, operation: &str) -> Result<Output, String> {
    if output.status.success() {
        Ok(output)
    } else {
        Err(format!(
            "Cargo {operation} failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        ))
    }
}

fn generated_toolchain(crate_dir: &Path) -> Option<String> {
    let metadata = fs::read_to_string(crate_dir.join("terrane-build.toml")).ok()?;
    metadata.lines().find_map(|line| {
        line.strip_prefix("rust-toolchain = ")
            .map(|value| value.trim_matches('"').to_owned())
    })
}

fn configure_generated_toolchain(command: &mut Command, crate_dir: &Path) {
    if let Some(toolchain) = generated_toolchain(crate_dir)
        && toolchain != "system"
    {
        command
            .arg(format!("+{toolchain}"))
            .env("RUSTUP_AUTO_INSTALL", "0");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::native_snapshot::LocalManifest;

    fn write(root: &Path, path: &str, content: &str) {
        let path = root.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, content).unwrap();
    }

    fn vendor_runtime(root: &Path, version: &str) {
        let path = root.join("vendor").join(format!("runtime-pin-{version}"));
        write(
            &path,
            "Cargo.toml",
            &format!("[package]\nname = 'runtime-pin'\nversion = '{version}'\nedition = '2024'\n"),
        );
        write(&path, "src/lib.rs", "");
        write(
            &path,
            ".cargo-checksum.json",
            &format!(r#"{{"files":{{}},"package":"{}"}}"#, "a".repeat(64)),
        );
    }

    #[test]
    fn generated_host_inputs() {
        use sha2::{Digest as _, Sha256};
        let fixture = Scratch::create(&std::env::temp_dir()).unwrap();
        let root = fixture.path();
        write(root, "src/main.rs", "fn main() {}\n");
        write(
            root,
            "terrane-build.toml",
            &format!("rust-toolchain = \"{}\"\n", crate::BUILD_TOOLCHAIN),
        );
        let configuration: [u8; 32] =
            Sha256::digest(crate::cache_identity::cargo_configuration(root).unwrap()).into();
        let fingerprint = || {
            overlap::scope(root, true, &configuration).map(crate::cache_io::HashWriter::finish_hex)
        };
        let graph = |dependencies, debug| {
            write(
                root,
                "Cargo.toml",
                &format!(
                    "[package]\nname='app'\nversion='0.0.0'\nedition='2024'\n[workspace]\n[profile.dev]\ndebug={debug}\n[dependencies]\n{dependencies}\n"
                ),
            );
            let locked =
                run_workspace_cargo(root, root, root, &["generate-lockfile", "--offline"]).unwrap();
            assert!(
                locked.status.success(),
                "{}",
                String::from_utf8_lossy(&locked.stderr)
            );
            fingerprint().unwrap()
        };
        let base = graph("serde_core='=1.0.228'", 1);
        assert_eq!(base, graph("serde_core='=1.0.228'\nitoa='=1.0.18'", 1));
        assert_ne!(base, graph("serde_core='=1.0.228'", 0));
        assert_ne!(
            base,
            graph("serde_core={version='=1.0.228',default-features=false}", 1)
        );
        assert_ne!(
            base,
            graph("serde_core='=1.0.228'\nserde_derive='=1.0.228'", 1)
        );
        write(
            root,
            ".cargo/config.toml",
            "[build]\nrustflags=['--cfg=other']\n",
        );
        assert!(fingerprint().is_none());
        fs::remove_file(root.join(".cargo/config.toml")).unwrap();
        write(root, "terrane-build.toml", "rust-toolchain = \"system\"\n");
        assert!(fingerprint().is_none());
    }

    #[test]
    fn workspace_keeps_runtime_pins() {
        let fixture = Scratch::create(&std::env::temp_dir()).unwrap();
        let root = fixture.path().canonicalize().unwrap();
        write(
            &root,
            ".cargo/config.toml",
            "[source.crates-io]\nreplace-with = 'fixture'\n[source.fixture]\ndirectory = 'vendor'\n",
        );
        write(&root, "src/main.rs", "fn main() {}\n");
        let projected = "support/projected";
        write(
            &root.join(projected),
            "Cargo.toml",
            "[package]\nname = 'projected'\nversion = '1.0.0'\nedition = '2024'\n",
        );
        write(&root.join(projected), "src/lib.rs", "");
        let role = GeneratedCrateRole::Application;
        let manifest = format!(
            "[package]\nname = '{}'\nversion = '0.0.0'\nedition = '2024'\n\n\
             [workspace]\n\n[dependencies]\nruntime-pin = '1'\n",
            role.cargo_name(),
        );
        let with_projected = format!("{manifest}projected.path = '{projected}'\n");
        write(&root, "Cargo.toml", &with_projected);
        let snapshot = DependencySnapshot {
            lock: concat!(
                "version = 4\n[[package]]\nname = 'projected'\nversion = '1.0.0'\n",
                "[[package]]\nname = 'terrane_dependency_projection'\nversion = '0.0.0'\n",
                "dependencies = ['projected']\n",
            )
            .into(),
            local_manifests: BTreeSet::from([LocalManifest {
                name: "projected".into(),
                version: "1.0.0".into(),
                manifest_path: root.join(projected).join("Cargo.toml"),
            }]),
            build_identity: "fixture".to_owned(),
            shared_probe_inputs: None,
            placement: crate::shared_cache::overlap::Placement::Exact,
        };
        let assert_locked = |lock: &str, name: &str, version: &str| {
            let lock: toml::Value = lock.parse().unwrap();
            assert!(
                lock["package"].as_array().unwrap().iter().any(|package| {
                    package["name"].as_str() == Some(name)
                        && package["version"].as_str() == Some(version)
                }),
                "missing locked package {name} {version}: {lock}"
            );
        };

        vendor_runtime(&root, "1.0.0");
        prepare_locked_workspace(&root, &root, role, &snapshot).unwrap();
        let lock_path = root.join("Cargo.lock");
        let pinned = fs::read_to_string(&lock_path).unwrap();
        assert_locked(&pinned, "runtime-pin", "1.0.0");

        // A subsequent artifact miss must not resolve the broader runtime
        // graph from scratch, even though a newer runtime crate is now visible.
        vendor_runtime(&root, "1.1.0");
        prepare_locked_workspace(&root, &root, role, &snapshot).unwrap();
        assert_eq!(fs::read_to_string(&lock_path).unwrap(), pinned);

        write(
            &root.join("support/extra"),
            "Cargo.toml",
            "[package]\nname = 'extra'\nversion = '1.0.0'\nedition = '2024'\n",
        );
        write(&root, "support/extra/src/lib.rs", "");
        write(
            &root,
            "Cargo.toml",
            &format!("{with_projected}extra.path = 'support/extra'\n"),
        );
        prepare_locked_workspace(&root, &root, role, &snapshot).unwrap();
        let reconciled = fs::read_to_string(&lock_path).unwrap();
        assert_locked(&reconciled, "extra", "1.0.0");
        assert_locked(&reconciled, "runtime-pin", "1.0.0");

        write(&root, "Cargo.toml", &manifest);
        let Err(error) = prepare_locked_workspace(&root, &root, role, &snapshot) else {
            panic!("changed local manifest was accepted");
        };
        assert!(error.contains("`projected 1.0.0`"), "{error}");
        assert_eq!(fs::read_to_string(lock_path).unwrap(), reconciled);
    }
}
