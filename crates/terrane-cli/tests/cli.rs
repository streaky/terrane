use std::fs;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT_TEMPORARY_DIRECTORY: AtomicUsize = AtomicUsize::new(0);

struct TemporaryDirectory(PathBuf);

impl TemporaryDirectory {
    fn new(label: &str) -> Self {
        let path = std::env::temp_dir().join(format!(
            "terrane-{label}-{}-{}",
            std::process::id(),
            NEXT_TEMPORARY_DIRECTORY.fetch_add(1, Ordering::Relaxed)
        ));
        if path.exists() {
            fs::remove_dir_all(&path).unwrap();
        }
        Self(path)
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TemporaryDirectory {
    fn drop(&mut self) {
        if self.0.exists() {
            fs::remove_dir_all(&self.0).unwrap();
        }
    }
}

fn staged_fixture(name: &str) -> TemporaryDirectory {
    let source = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/conformance/run")
        .join(name);
    let directory = TemporaryDirectory::new(name);
    fs::create_dir_all(directory.path()).unwrap();
    for name in ["case.trn", "stdout.txt"] {
        fs::copy(source.join(name), directory.path().join(name)).unwrap();
    }
    directory
}

fn staged_hello() -> TemporaryDirectory {
    staged_fixture("hello")
}

#[test]
fn uncertain_function_variables_fail_at_the_unavailable_runtime_use() {
    for (label, source, binding) in [
        (
            "branch",
            "namespace availability\nfunction value int; choose bool\n    if choose\n        x int = 3\n    return x\nfunction main;\n    print; 'before'\n    print; (value; false)\n    print; 'after'\n",
            "x",
        ),
        (
            "zero-loop",
            "namespace availability\nfunction value int; choose bool\n    while choose\n        x int = 3\n        choose = false\n    return x\nfunction main;\n    print; 'before'\n    print; (value; false)\n    print; 'after'\n",
            "x",
        ),
        (
            "catch",
            "namespace availability\nfrom /core/errors import coercion-error\nfunction value string; choose bool\n    try\n        if choose\n            throw coercion-error\n    catch coercion-error as caught\n        print; 'caught'\n    return caught.message\nfunction main;\n    print; 'before'\n    print; (value; false)\n    print; 'after'\n",
            "caught",
        ),
        (
            "loop-body-first-read-for",
            "namespace availability\nfunction main;\n    print; 'before'\n    for current in 'ab'\n        print; item\n        item = current\n    print; 'after'\n",
            "item",
        ),
        (
            "loop-body-first-read-while",
            "namespace availability\nfunction main;\n    print; 'before'\n    choose = true\n    while choose\n        print; item\n        item = 'a'\n        choose = false\n    print; 'after'\n",
            "item",
        ),
        (
            "loop-body-first-read-rhs",
            "namespace availability\nfunction main;\n    print; 'before'\n    for current in 'ab'\n        observed = item\n        print; observed\n        item = current\n    print; 'after'\n",
            "item",
        ),
    ] {
        let directory = TemporaryDirectory::new(label);
        fs::create_dir_all(directory.path()).unwrap();
        let path = directory.path().join("case.trn");
        fs::write(&path, source).unwrap();
        let output = Command::new(env!("CARGO_BIN_EXE_terrane"))
            .arg("run")
            .arg(&path)
            .output()
            .unwrap();
        let stderr = String::from_utf8(output.stderr).unwrap();
        assert_eq!(output.status.code(), Some(1), "{label}: {stderr}");
        assert_eq!(output.stdout, b"before\n", "{label}: {stderr}");
        assert!(stderr.contains("error[T0007]"), "{label}: {stderr}");
        assert!(
            stderr.contains(&format!("`{binding}`")),
            "{label}: {stderr}"
        );
        if label.starts_with("loop-body-first-read-") {
            let offset = source.find(binding).unwrap();
            let prefix = &source[..offset];
            let line = prefix.bytes().filter(|byte| *byte == b'\n').count() + 1;
            let column = prefix.rsplit('\n').next().unwrap().chars().count() + 1;
            assert!(
                stderr.contains(&format!(":{line}:{column}: error[T0007]")),
                "{label}: {stderr}"
            );
        }
    }
}

#[test]
fn all_commands_share_the_hello_pipeline() {
    let binary = env!("CARGO_BIN_EXE_terrane");
    let directory = staged_hello();
    let hello = directory.path().join("case.trn");
    let rust = Command::new(binary)
        .args(["rust", hello.to_str().unwrap()])
        .output()
        .unwrap();
    let rust_again = Command::new(binary)
        .args(["rust", hello.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(rust.status.success());
    assert!(rust_again.status.success());
    assert_eq!(rust.stdout, rust_again.stdout);
    let displayed_rust = String::from_utf8(rust.stdout)
        .unwrap()
        .replace(terrane_compiler::VERSION, "<version>");
    let source = fs::read_to_string(&hello).unwrap();
    let standalone_rust = terrane_compiler::compile(&hello, source)
        .unwrap()
        .rust
        .replace(terrane_compiler::VERSION, "<version>");
    assert!(displayed_rust.starts_with(&standalone_rust));
    assert!(displayed_rust.contains("// Generated Rust form: standalone"));
    assert!(displayed_rust.contains("// Vendored support crates: terrane-int-support"));

    let check = Command::new(binary)
        .args(["check", hello.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(check.status.success());

    let build = Command::new(binary)
        .args(["build", hello.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(build.status.success());
    let executable = String::from_utf8(build.stdout).unwrap();
    assert!(Path::new(executable.trim()).is_file());
    let source_root = directory.path().canonicalize().unwrap();
    assert!(Path::new(executable.trim()).starts_with(source_root.join(".trn")));

    let run = Command::new(binary)
        .args(["run", hello.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(run.status.success());
    assert_eq!(
        run.stdout,
        fs::read(directory.path().join("stdout.txt")).unwrap()
    );
}

#[cfg(unix)]
#[test]
fn executable_shebang_script_runs_through_implicit_command() {
    use std::os::unix::fs::PermissionsExt as _;

    let binary = PathBuf::from(env!("CARGO_BIN_EXE_terrane"));
    let directory = TemporaryDirectory::new("executable-script");
    fs::create_dir_all(directory.path()).unwrap();
    let binary_directory = directory.path().join("bin");
    fs::create_dir(&binary_directory).unwrap();
    fs::copy(&binary, binary_directory.join("terrane")).unwrap();
    let script = directory.path().join("thing.trn");
    fs::write(
        &script,
        "#!/usr/bin/env terrane\nfrom /core/process import current-process-id\n\nfunction main;\n    print; (current-process-id;)\n",
    )
    .unwrap();
    let mut permissions = fs::metadata(&script).unwrap().permissions();
    permissions.set_mode(0o755);
    fs::set_permissions(&script, permissions).unwrap();
    let mut path_entries = vec![binary_directory];
    if let Some(path) = std::env::var_os("PATH") {
        path_entries.extend(std::env::split_paths(&path));
    }
    let child = Command::new(&script)
        .env("PATH", std::env::join_paths(path_entries).unwrap())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    let pid = child.id();
    let output = child.wait_with_output().unwrap();

    assert!(output.status.success(), "{output:?}");
    assert_eq!(output.stdout, format!("{pid}\n").as_bytes());
    assert_eq!(output.stderr, b"", "{output:?}");
}

#[test]
fn extensionless_source_and_package_paths_dispatch_consistently() {
    let binary = env!("CARGO_BIN_EXE_terrane");
    let directory = TemporaryDirectory::new("implicit-paths");
    fs::create_dir_all(directory.path()).unwrap();

    let script = directory.path().join("script");
    fs::write(
        &script,
        "#!/usr/bin/env terrane\nfunction main;\n  print; >source\n",
    )
    .unwrap();
    let source = Command::new(binary).arg(&script).output().unwrap();
    assert!(source.status.success(), "{source:?}");
    assert_eq!(source.stdout, b"source\n");

    for command in ["check", "rust", "build", "run"] {
        let explicit = Command::new(binary)
            .arg(command)
            .arg(&script)
            .output()
            .unwrap();
        assert!(explicit.status.success(), "{command}: {explicit:?}");
        if command == "run" {
            assert_eq!(explicit.stdout, source.stdout);
        }
    }

    let package_root = directory.path().join("package");
    fs::create_dir_all(package_root.join("src")).unwrap();
    fs::write(
        package_root.join("package.toml"),
        "package = \"implicit-package\"\n\n[namespaces]\napp = \"src\"\n",
    )
    .unwrap();
    fs::write(
        package_root.join("src/main.trn"),
        "namespace app\nfunction main;\n  print; >package\n",
    )
    .unwrap();
    let package = Command::new(binary)
        .arg(package_root.join("package.toml"))
        .output()
        .unwrap();
    assert!(package.status.success(), "{package:?}");
    assert_eq!(package.stdout, b"package\n");

    let directory_argument = Command::new(binary).arg(&package_root).output().unwrap();
    assert_eq!(directory_argument.status.code(), Some(2));
    assert_eq!(directory_argument.stdout, b"");
}

#[test]
fn rust_output_writes_clean_authored_lowering_and_support_sidecar() {
    let binary = env!("CARGO_BIN_EXE_terrane");
    let directory = TemporaryDirectory::new("rust-output");
    let fixture = staged_fixture("structured-error-origin-and-frames");
    let source = fixture.path().join("case.trn");
    let output = directory.path().join("nested/application.rs");
    let lowered = Command::new(binary)
        .args([
            "rust",
            "--output",
            output.to_str().unwrap(),
            source.to_str().unwrap(),
        ])
        .output()
        .unwrap();

    assert!(lowered.status.success(), "{lowered:?}");
    assert_eq!(lowered.stdout, b"");
    let entrypoint = fs::read_to_string(&output).unwrap();
    let support = fs::read_to_string(output.with_file_name("application.support.rs")).unwrap();
    assert!(entrypoint.contains("include!(\"application.support.rs\");"));
    assert!(entrypoint.contains("// Namespace: structured-error-origin-and-frames"));
    assert!(entrypoint.contains("fn main()"));
    assert!(!entrypoint.contains("struct TerraneError"));
    assert!(support.contains("struct TerraneError"));
    assert!(support.contains("static SITES:"));
}

#[test]
fn rust_output_removes_only_an_omitted_generated_support_sidecar() {
    let binary = env!("CARGO_BIN_EXE_terrane");
    let fixture = staged_fixture("structured-error-origin-and-frames");
    let source = fixture.path().join("case.trn");
    let directory = TemporaryDirectory::new("rust-output-empty-support");
    let output = directory.path().join("application.rs");
    let sidecar = directory.path().join("application.support.rs");
    let unrelated = directory.path().join("notes.rs");

    let with_support = Command::new(binary)
        .args([
            "rust",
            "--output",
            output.to_str().unwrap(),
            source.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(with_support.status.success(), "{with_support:?}");
    assert!(sidecar.is_file());

    let hello = staged_hello();
    fs::copy(hello.path().join("case.trn"), &source).unwrap();
    fs::write(&unrelated, "keep me\n").unwrap();
    let without_support = Command::new(binary)
        .args([
            "rust",
            "--output",
            output.to_str().unwrap(),
            source.to_str().unwrap(),
        ])
        .output()
        .unwrap();

    assert!(without_support.status.success(), "{without_support:?}");
    assert!(output.is_file());
    assert!(!sidecar.exists());
    assert_eq!(fs::read_to_string(unrelated).unwrap(), "keep me\n");
}

#[test]
fn invalid_rust_output_path_is_not_reported_as_a_canonical_compiler_defect() {
    let fixture = staged_hello();
    let source = fixture.path().join("case.trn");
    let output = Command::new(env!("CARGO_BIN_EXE_terrane"))
        .args(["rust", "--output", "", source.to_str().unwrap()])
        .output()
        .unwrap();
    let stderr = String::from_utf8(output.stderr).unwrap();

    assert_eq!(output.status.code(), Some(5));
    assert!(stderr.contains("error[S9002]"));
    assert!(!stderr.contains("error[S9004]"));
    assert!(stderr.contains("generated Rust output path has no file name"));
}

#[test]
fn output_options_are_rejected_outside_rust_and_when_repeated() {
    let binary = env!("CARGO_BIN_EXE_terrane");
    let fixture = staged_hello();
    let source = fixture.path().join("case.trn");
    for command in ["check", "build", "run"] {
        for flag in ["-o", "--output"] {
            let output = Command::new(binary)
                .args([command, flag, "generated.rs", source.to_str().unwrap()])
                .output()
                .unwrap();
            assert_eq!(output.status.code(), Some(2), "{command} {flag}");
            assert!(String::from_utf8(output.stderr).unwrap().contains("usage:"));
        }
    }
    let repeated = Command::new(binary)
        .args([
            "rust",
            "-o",
            "first.rs",
            "--output",
            "second.rs",
            source.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert_eq!(repeated.status.code(), Some(2));
    assert!(
        String::from_utf8(repeated.stderr)
            .unwrap()
            .contains("usage:")
    );
}

#[test]
fn help_succeeds_and_extra_arguments_are_rejected() {
    let binary = env!("CARGO_BIN_EXE_terrane");
    let fixture = staged_hello();
    let source = fixture.path().join("case.trn");
    let help = Command::new(binary).arg("--help").output().unwrap();
    assert!(help.status.success());
    let help = String::from_utf8(help.stdout).unwrap();
    assert!(help.contains("commands:"));
    assert!(help.starts_with("usage: terrane <check|rust|build|run> "));
    assert!(help.contains("<file-or-manifest>"));
    assert!(!help.contains("<source.trn>"));

    let extra = Command::new(binary)
        .args(["check", source.to_str().unwrap(), "unexpected"])
        .output()
        .unwrap();
    assert_eq!(extra.status.code(), Some(2));
    assert!(
        String::from_utf8(extra.stderr)
            .unwrap()
            .starts_with("usage:")
    );
}

fn initialize_tagged_repository(path: &Path) {
    for args in [
        ["init"].as_slice(),
        ["config", "user.email", "terrane@example.invalid"].as_slice(),
        ["config", "user.name", "Terrane Test"].as_slice(),
        ["add", "."].as_slice(),
        ["commit", "-m", "library"].as_slice(),
        ["tag", "v1.0.0"].as_slice(),
    ] {
        assert!(
            Command::new("git")
                .args(args)
                .current_dir(path)
                .status()
                .unwrap()
                .success()
        );
    }
}

#[test]
fn package_install_requires_a_current_application_manifest() {
    let directory = TemporaryDirectory::new("package-install-no-manifest");
    fs::create_dir_all(directory.path()).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_terrane"))
        .args(["package", "install", "library"])
        .current_dir(directory.path())
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(3));
    assert!(
        String::from_utf8(output.stderr)
            .unwrap()
            .contains("requires package.toml in the current directory")
    );
}

#[test]
fn package_install_rejects_flat_owner_entries_without_changing_manifest() {
    let workspace = TemporaryDirectory::new("invalid-owner-install");
    let library = workspace.path().join("library");
    let app = workspace.path().join("app");
    fs::create_dir_all(library.join("src")).unwrap();
    fs::create_dir_all(app.join("src")).unwrap();
    fs::write(
        library.join("package.toml"),
        "package = \"acme/x\"\nartifact = \"library\"\n[namespaces]\n\"acme/x\" = \"src\"\n",
    )
    .unwrap();
    fs::write(
        library.join("src/lib.trn"),
        "namespace acme/x\nconstant answer = 42\n",
    )
    .unwrap();
    fs::write(
        app.join("src/main.trn"),
        "namespace app\nfunction main;\n  none\n",
    )
    .unwrap();
    for declaration in [
        "[terrane-dependencies.acme]\npath = \"../old\"\n",
        "[terrane-dependencies]\nacme = { path = \"../old\" }\n",
        "[terrane-dependencies]\nacme = 42\n",
    ] {
        let manifest =
            format!("package = \"example/app\"\n[namespaces]\napp = \"src\"\n{declaration}");
        fs::write(app.join("package.toml"), &manifest).unwrap();
        let output = Command::new(env!("CARGO_BIN_EXE_terrane"))
            .args(["package", "install", "../library"])
            .current_dir(&app)
            .output()
            .unwrap();
        assert!(!output.status.success());
        assert_eq!(
            fs::read_to_string(app.join("package.toml")).unwrap(),
            manifest
        );
    }
    for declaration in [
        "[terrane-dependencies.acme]\nother = { path = \"../other\" }\n",
        "[terrane-dependencies]\nacme = { other = { path = \"../other\" } }\n",
    ] {
        let manifest =
            format!("package = \"example/app\"\n[namespaces]\napp = \"src\"\n{declaration}");
        fs::write(app.join("package.toml"), &manifest).unwrap();
        let output = Command::new(env!("CARGO_BIN_EXE_terrane"))
            .args(["package", "install", "../library"])
            .current_dir(&app)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let installed: toml::Value =
            toml::from_str(&fs::read_to_string(app.join("package.toml")).unwrap()).unwrap();
        assert_eq!(
            installed["terrane-dependencies"]["acme"]["x"]["path"].as_str(),
            Some("../library")
        );
        assert_eq!(
            installed["terrane-dependencies"]["acme"]["other"]["path"].as_str(),
            Some("../other")
        );
    }
}

#[expect(
    clippy::too_many_lines,
    reason = "Exercises local and Git installation, execution, and duplicate-write atomicity together."
)]
#[test]
fn package_hash_and_install_support_local_and_tagged_git_libraries() {
    let binary = env!("CARGO_BIN_EXE_terrane");
    let workspace = TemporaryDirectory::new("package-commands");
    let library = workspace.path().join("library");
    let app = workspace.path().join("app");
    let owner = library.join("src");
    fs::create_dir_all(&owner).unwrap();
    fs::write(
        library.join("package.toml"),
        "package = \"streaky/http-server\"\nartifact = \"library\"\n[namespaces]\n\"streaky/http-server\" = \"src\"\n",
    )
    .unwrap();
    fs::write(
        owner.join("library.trn"),
        "namespace streaky/http-server\nfunction answer int;\n  return 42\n",
    )
    .unwrap();
    fs::create_dir_all(app.join("src")).unwrap();
    fs::write(
        app.join("package.toml"),
        "package = \"example.app\"\n[namespaces]\napp = \"src\"\n",
    )
    .unwrap();
    fs::write(
        app.join("src/main.trn"),
        "namespace app\nfrom /streaky/http-server import answer\nfunction main;\n  print; (answer;)\n",
    )
    .unwrap();

    let expected = terrane_compiler::source_tree_hash(&library).unwrap();
    let local_hash = Command::new(binary)
        .args(["package", "hash"])
        .arg(&library)
        .output()
        .unwrap();
    assert!(local_hash.status.success());
    assert_eq!(
        String::from_utf8(local_hash.stdout).unwrap().trim(),
        expected
    );

    let local_install = Command::new(binary)
        .args(["package", "install", "../library"])
        .current_dir(&app)
        .output()
        .unwrap();
    assert!(
        local_install.status.success(),
        "{}",
        String::from_utf8_lossy(&local_install.stderr)
    );
    let installed = fs::read_to_string(app.join("package.toml")).unwrap();
    let manifest: toml::Value = toml::from_str(&installed).unwrap();
    assert_eq!(
        manifest["terrane-dependencies"]["streaky"]["http-server"]["path"].as_str(),
        Some("../library")
    );
    let loaded = terrane_compiler::Package::load(&app).unwrap();
    assert_eq!(loaded.terrane_dependencies[0].name, "streaky/http-server");
    let run = Command::new(binary)
        .args(["run", "package.toml"])
        .current_dir(&app)
        .output()
        .unwrap();
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    assert_eq!(run.stdout, b"42\n");
    let before_duplicate = fs::read_to_string(app.join("package.toml")).unwrap();
    let duplicate = Command::new(binary)
        .args(["package", "install", "../library"])
        .current_dir(&app)
        .output()
        .unwrap();
    assert!(!duplicate.status.success());
    assert_eq!(
        fs::read_to_string(app.join("package.toml")).unwrap(),
        before_duplicate
    );
    let alias = Command::new(binary)
        .args(["package", "install", "../library", "--name", "alias"])
        .current_dir(&app)
        .output()
        .unwrap();
    assert!(!alias.status.success());
    assert_eq!(
        fs::read_to_string(app.join("package.toml")).unwrap(),
        before_duplicate
    );

    for declaration in [
        "[terrane-dependencies.streaky.http-server]\npath = \"../library\"\n",
        "[terrane-dependencies.\"streaky/http-server\"]\npath = \"../library\"\n",
    ] {
        let original =
            format!("package = \"example.app\"\n[namespaces]\napp = \"src\"\n{declaration}");
        fs::write(app.join("package.toml"), &original).unwrap();
        let duplicate = Command::new(binary)
            .args(["package", "install", "../library"])
            .current_dir(&app)
            .output()
            .unwrap();
        assert!(!duplicate.status.success());
        assert_eq!(
            fs::read_to_string(app.join("package.toml")).unwrap(),
            original
        );
    }
    fs::write(
        app.join("package.toml"),
        "package = \"example.app\"\n[namespaces]\napp = \"src\"\n",
    )
    .unwrap();
    initialize_tagged_repository(&library);
    let git_hash = Command::new(binary)
        .args([
            "package",
            "hash",
            "--git",
            library.to_str().unwrap(),
            "--tag",
            "v1.0.0",
        ])
        .output()
        .unwrap();
    assert!(
        git_hash.status.success(),
        "{}",
        String::from_utf8_lossy(&git_hash.stderr)
    );
    assert_eq!(String::from_utf8(git_hash.stdout).unwrap().trim(), expected);

    let git_install = Command::new(binary)
        .args([
            "package",
            "install",
            "--git",
            library.to_str().unwrap(),
            "--tag",
            "v1.0.0",
        ])
        .current_dir(&app)
        .output()
        .unwrap();
    assert!(
        git_install.status.success(),
        "{}",
        String::from_utf8_lossy(&git_install.stderr)
    );
    let installed: toml::Value =
        toml::from_str(&fs::read_to_string(app.join("package.toml")).unwrap()).unwrap();
    let dependency = &installed["terrane-dependencies"]["streaky"]["http-server"];
    assert_eq!(dependency["tag"].as_str(), Some("v1.0.0"));
    assert_eq!(dependency["hash"].as_str(), Some(expected.as_str()));
    assert_eq!(
        terrane_compiler::Package::load(&app)
            .unwrap()
            .terrane_dependencies[0]
            .name,
        "streaky/http-server"
    );
}

#[test]
fn canonical_rust_requirement_preserves_successful_rust_output() {
    let binary = env!("CARGO_BIN_EXE_terrane");
    let fixture = staged_hello();
    let source = fixture.path().join("case.trn");
    let ordinary = Command::new(binary)
        .args(["rust", source.to_str().unwrap()])
        .output()
        .unwrap();
    let canonical = Command::new(binary)
        .args(["rust", "--require-canonical-rust", source.to_str().unwrap()])
        .output()
        .unwrap();

    assert!(ordinary.status.success());
    assert!(canonical.status.success());
    assert_eq!(canonical.stdout, ordinary.stdout);
    assert_eq!(canonical.stderr, b"");
}

#[cfg(unix)]
#[test]
fn check_reports_compiler_timing_phases_and_consumer_outcomes() {
    let fixture = TemporaryDirectory::new("compiler-timing");
    let root = fixture.path();
    fs::create_dir_all(root.join("src")).unwrap();
    fs::write(
        root.join("package.toml"),
        "\
package = 'timing-test'
prelude = false
[namespaces]
app = 'src'
[consumers.rule]
command = '/bin/sh'
args = ['consumer.sh']
declarations = ['/app::main']
",
    )
    .unwrap();
    fs::write(
        root.join("src/main.trn"),
        "namespace app\nfunction main;\n    return\n",
    )
    .unwrap();
    fs::write(
        root.join("consumer.sh"),
        r#"cat >/dev/null
printf '%s\n' '{"format":1,"generated_sources":[],"diagnostics":[{"message":"timing witness rejected"}]}'
"#,
    )
    .unwrap();

    // The check stops in the consumer, before the generated Rust reaches Cargo.
    let output = Command::new(env!("CARGO_BIN_EXE_terrane"))
        .arg("check")
        .arg(root)
        .env("TERRANE_COMPILER_TIMINGS", "1")
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(3), "{output:?}");
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.contains("timing witness rejected"), "{stderr}");
    let timings: Vec<serde_json::Value> = stderr
        .lines()
        .filter_map(|line| line.strip_prefix("terrane-timing "))
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    for timing in &timings {
        assert!(timing["elapsed_ns"].is_u64(), "{timing}");
    }
    for (phase, consumer, expected) in [
        ("declarations", None, "ok"),
        ("consumer_tool_resolve", Some("rule"), "ok"),
        ("consumer_selection", Some("rule"), "ok"),
        ("consumer_tool_executable", Some("rule"), "ok"),
        ("consumer_request", Some("rule"), "ok"),
        ("consumer_generator", Some("rule"), "rejected"),
        ("compile", None, "error"),
    ] {
        let outcomes: Vec<_> = timings
            .iter()
            .filter(|timing| timing["phase"] == phase)
            .map(|timing| {
                assert_eq!(timing["package"], "timing-test", "{timing}");
                assert_eq!(
                    timing.get("consumer").map(|name| name.as_str().unwrap()),
                    consumer
                );
                timing["outcome"].as_str().unwrap()
            })
            .collect();
        assert_eq!(outcomes, [expected], "{phase}: {stderr}");
    }
}

#[test]
fn failures_use_distinct_exit_codes_and_compiler_diagnostics() {
    let binary = env!("CARGO_BIN_EXE_terrane");
    let missing = Command::new(binary)
        .args(["check", "missing.trn"])
        .output()
        .unwrap();
    assert_eq!(missing.status.code(), Some(3));
    let missing_stderr = String::from_utf8(missing.stderr).unwrap();
    assert!(missing_stderr.contains("missing.trn: error[S0000]"));
    assert!(!missing_stderr.contains("missing.trn:1:1"));

    let invalid_path = std::env::temp_dir().join(format!(
        "terrane-invalid-{}-{}.trn",
        std::process::id(),
        std::thread::current().name().unwrap_or("cli")
    ));
    fs::write(
        &invalid_path,
        "namespace invalid\nfunction main;\n  missing;\n",
    )
    .unwrap();
    let invalid = Command::new(binary)
        .args(["check", invalid_path.to_str().unwrap()])
        .output()
        .unwrap();
    fs::remove_file(invalid_path).unwrap();
    assert_eq!(invalid.status.code(), Some(3));
    assert!(
        String::from_utf8(invalid.stderr)
            .unwrap()
            .contains("unresolved name `missing`")
    );
}

#[test]
fn uncaught_source_errors_render_causes_and_terrane_frames() {
    let directory = std::env::temp_dir().join(format!(
        "terrane-runtime-error-{}-{}",
        std::process::id(),
        std::thread::current().name().unwrap_or("cli")
    ));
    fs::create_dir_all(&directory).unwrap();
    let source = directory.join("case.trn");
    fs::write(
        &source,
        concat!(
            "namespace runtime-error\n",
            "from /core/errors import arithmetic-overflow, coercion-error\n",
            "function inner int throws arithmetic-overflow;\n",
            "  throw arithmetic-overflow\n",
            "function outer int throws coercion-error;\n",
            "  try\n",
            "    return inner;\n",
            "  catch arithmetic-overflow\n",
            "    throw coercion-error\n",
            "function main;\n",
            "  outer;\n",
        ),
    )
    .unwrap();

    let output = Command::new(env!("CARGO_BIN_EXE_terrane"))
        .args(["run", source.to_str().unwrap()])
        .output()
        .unwrap();
    fs::remove_dir_all(&directory).unwrap();

    let stderr = String::from_utf8(output.stderr).unwrap();
    assert_eq!(output.status.code(), Some(1), "{stderr}");
    assert!(stderr.starts_with("coercion-error: coercion has no compatible result\n"));
    assert!(stderr.contains("caused by: arithmetic-overflow"));
    assert!(stderr.contains("at /runtime-error::inner (case.trn:4:3-4:28)"));
    assert!(stderr.contains("at /runtime-error::outer (case.trn:7:12-7:18)"));
    assert!(stderr.contains("at /runtime-error::outer (case.trn:9:5-9:25)"));
    assert!(stderr.contains("at /runtime-error::main (case.trn:11:3-11:9)"));
    assert!(!stderr.contains("panicked"));
    assert!(!stderr.contains("src/authored"));
}

#[test]
fn external_tooling_clients_receive_versioned_protocol_frames() {
    let binary = env!("CARGO_BIN_EXE_terrane");
    let directory = TemporaryDirectory::new("tooling-client");
    fs::create_dir_all(directory.path()).unwrap();
    let request = serde_json::json!({
        "schema_version": terrane_compiler::tooling::SCHEMA_VERSION,
        "request_id": "open-one-shot",
        "operation": "open-snapshot",
        "sources": [{
            "uri": "file:///workspace/client.trn",
            "text": "namespace client\n\nfunction main;\n"
        }],
        "options": {
            "semantic": true,
            "generated": true,
            "generated_entrypoint": "generated/client.rs"
        }
    });
    let batch = serde_json::json!([
        request.clone(),
        {
            "schema_version": terrane_compiler::tooling::SCHEMA_VERSION,
            "request_id": "syntax-one-shot",
            "operation": "syntax",
            "snapshot_id": "$last",
            "uri": "file:///workspace/client.trn"
        },
        {
            "schema_version": terrane_compiler::tooling::SCHEMA_VERSION,
            "request_id": "generated-one-shot",
            "operation": "generated-rust",
            "snapshot_id": "$last",
            "uri": "file:///workspace/client.trn",
            "node_id": 0,
            "build_id": "$last-build"
        }
    ]);
    let request_path = directory.path().join("request.json");
    fs::write(&request_path, batch.to_string()).unwrap();
    let one_shot = Command::new(binary)
        .args(["query", "--request"])
        .arg(&request_path)
        .output()
        .unwrap();
    assert!(one_shot.status.success(), "{one_shot:?}");
    assert_eq!(one_shot.stderr, b"", "{one_shot:?}");
    let responses = String::from_utf8(one_shot.stdout)
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str::<serde_json::Value>(line).unwrap())
        .collect::<Vec<_>>();
    assert_eq!(responses.len(), 3);
    assert_eq!(responses[0]["request_id"], "open-one-shot");
    assert_eq!(responses[1]["request_id"], "syntax-one-shot");
    assert_eq!(responses[2]["request_id"], "generated-one-shot");
    assert_eq!(
        responses[0]["schema_version"],
        terrane_compiler::tooling::SCHEMA_VERSION
    );
    assert!(
        responses[0]["snapshot_id"]
            .as_str()
            .unwrap()
            .starts_with("sha256:")
    );
    assert!(
        responses[0]["source_hash"]
            .as_str()
            .unwrap()
            .starts_with("sha256:")
    );
    assert_eq!(responses[1]["result"]["root"]["kind"], "CompilationUnit");
    assert!(
        responses[2]["result"]["known"]
            .as_array()
            .is_some_and(|locations| locations.iter().any(|location| {
                location["path"]
                    .as_str()
                    .is_some_and(|path| path.ends_with("generated/client.rs"))
            }))
    );
}

#[test]
fn semantic_queries_share_a_snapshot_and_report_partial_batches() {
    use serde_json::{Value, json};
    let directory = TemporaryDirectory::new("semantic-query");
    fs::create_dir_all(directory.path()).unwrap();
    let uri = "file:///workspace/client.trn";
    let text = "namespace client\nfunction take; text string\n    print; text\nfunction main;\n    item string = 'hello'\n    take; item\n    print; item\n";
    let selected = text.find("take").unwrap();
    let at = |operation: &str, offset: usize| {
        json!({
            "schema_version":"1.0","request_id":operation,"operation":operation,
            "snapshot_id":"$last","uri":uri,"offset":offset
        })
    };
    let requests = json!([
        {"schema_version":"1.0","request_id":"open","operation":"open-snapshot",
         "sources":[{"uri":uri,"text":text}],"options":{"semantic":true}},
        {"schema_version":"1.0","request_id":"status","operation":"analysis-status","snapshot_id":"$last"},
        {"schema_version":"1.0","request_id":"batch","operation":"batch-query","snapshot_id":"$last",
         "items":[{"id":"negative","uri":uri,"offset":-1},{"id":"invalid","uri":uri,"offset":text.len()+1},
                  {"id":"callee","uri":uri,"offset":selected}],
         "diagnostics":[uri,uri]},
        at("prepare-call-hierarchy", selected),
        at("incoming-calls", selected),
        at("outgoing-calls", text.find("main").unwrap()),
        at("explain-ownership", text.find("item\n").unwrap()),
        at("change-impact", selected)
    ]);
    let file = directory.path().join("requests.json");
    fs::write(&file, requests.to_string()).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_terrane"))
        .args(["query", "--request"])
        .arg(file)
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    let frames = String::from_utf8(output.stdout)
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str::<Value>(line).unwrap())
        .collect::<Vec<_>>();
    assert_eq!(frames.len(), 8);
    for frame in &frames {
        assert!(frame["error"].is_null(), "{frame}");
        assert_eq!(frame["snapshot_id"], frames[0]["snapshot_id"]);
    }
    let results = frames
        .iter()
        .map(|frame| &frame["result"])
        .collect::<Vec<_>>();
    assert_eq!(results[1]["state"], "ready");
    assert_eq!(results[2]["complete"], false);
    assert_eq!(results[2]["items"][0]["id"], "negative");
    assert_eq!(results[2]["items"][0]["error"]["code"], "invalid-position");
    assert_eq!(results[2]["items"][0]["complete"], false);
    assert_eq!(
        results[2]["items"][2]["references"]["known"][0]["span"]["start"],
        text.rfind("take").unwrap()
    );
    assert_eq!(results[2]["items"][1]["error"]["code"], "invalid-position");
    assert_eq!(results[2]["diagnostics"].as_array().unwrap().len(), 1);
    assert_eq!(results[3]["known"]["name"], "take");
    assert_eq!(results[4]["known"][0]["item"]["name"], "main");
    assert_eq!(results[5]["known"][0]["item"], results[3]["known"]);
    assert_eq!(results[6]["known"]["action"], "clone");
    assert_eq!(results[7]["impact"]["known"]["callers"][0]["distance"], 1);
}

#[test]
fn tooling_stdio_returns_envelopes_for_malformed_requests() {
    let binary = env!("CARGO_BIN_EXE_terrane");
    let request = serde_json::json!({
        "schema_version": terrane_compiler::tooling::SCHEMA_VERSION,
        "request_id": "open-stdio",
        "operation": "open-snapshot",
        "sources": [{
            "uri": "file:///workspace/client.trn",
            "text": "namespace client\n\nfunction main;\n"
        }],
        "options": {"semantic": true, "generated": true}
    });
    let mut service = Command::new(binary)
        .args(["tooling", "--stdio"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut stdin = service.stdin.take().unwrap();
    writeln!(stdin, "{request}").unwrap();
    writeln!(
        stdin,
        "{}",
        serde_json::json!({
            "schema_version": terrane_compiler::tooling::SCHEMA_VERSION,
            "request_id": "syntax-stdio",
            "operation": "syntax",
            "snapshot_id": "$last",
            "uri": "file:///workspace/client.trn"
        })
    )
    .unwrap();
    writeln!(
        stdin,
        "{}",
        serde_json::json!({
            "schema_version": terrane_compiler::tooling::SCHEMA_VERSION,
            "request_id": "generated-stdio",
            "operation": "generated-rust",
            "snapshot_id": "$last",
            "uri": "file:///workspace/client.trn",
            "node_id": 0,
            "build_id": "$last-build"
        })
    )
    .unwrap();
    writeln!(
        stdin,
        "{}",
        serde_json::json!({
            "schema_version": "999.0",
            "request_id": "future-schema",
            "operation": "unknown-future-operation"
        })
    )
    .unwrap();
    writeln!(
        stdin,
        "{}",
        serde_json::json!({
            "schema_version": terrane_compiler::tooling::SCHEMA_VERSION,
            "request_id": 42,
            "operation": "syntax",
            "snapshot_id": "sha256:missing",
            "uri": "file:///workspace/client.trn",
            "node_id": null
        })
    )
    .unwrap();
    writeln!(stdin, "{{not-json").unwrap();
    drop(stdin);
    let output = service.wait_with_output().unwrap();
    assert!(output.status.success(), "{output:?}");
    let frames = String::from_utf8(output.stdout)
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str::<serde_json::Value>(line).unwrap())
        .collect::<Vec<_>>();
    assert_eq!(frames.len(), 6);
    assert!(frames[0]["error"].is_null());
    assert_eq!(frames[1]["result"]["root"]["kind"], "CompilationUnit");
    assert!(frames[2]["result"]["known"].is_array());
    assert_eq!(frames[3]["error"]["code"], "unsupported-schema");
    assert_eq!(frames[4]["request_id"], "42");
    assert_eq!(frames[4]["error"]["code"], "invalid-json");
    assert_eq!(frames[5]["error"]["code"], "invalid-json");
}

#[test]
fn external_query_client_applies_a_multi_file_rename() {
    let binary = env!("CARGO_BIN_EXE_terrane");
    let directory = TemporaryDirectory::new("external-rename");
    let app = directory.path().join("app");
    let child_directory = app.join("child");
    fs::create_dir_all(&child_directory).unwrap();
    let manifest_path = directory.path().join("package.toml");
    let main_path = app.join("main.trn");
    let child_path = child_directory.join("child.trn");
    let request_path = directory.path().join("rename.json");
    let manifest = "package = \"external-rename\"\n[namespaces]\napp = \"app\"\n";
    let main = "namespace app\n\npublic function answer int;\n    return 1\n";
    let child = "namespace app/child\n\nfunction use-answer int;\n    return answer;\n";
    fs::write(&manifest_path, manifest).unwrap();
    fs::write(&main_path, main).unwrap();
    fs::write(&child_path, child).unwrap();
    let main_uri = format!("file://{}", main_path.display());
    let child_uri = format!("file://{}", child_path.display());
    let manifest_uri = format!("file://{}", manifest_path.display());
    let requests = serde_json::json!([
        {
            "schema_version": terrane_compiler::tooling::SCHEMA_VERSION,
            "request_id": "open-rename",
            "operation": "open-snapshot",
            "sources": [
                {"uri": main_uri, "text": main},
                {"uri": child_uri, "text": child}
            ],
            "manifest": {"uri": manifest_uri, "text": manifest},
            "options": {"semantic": true}
        },
        {
            "schema_version": terrane_compiler::tooling::SCHEMA_VERSION,
            "request_id": "propose-rename",
            "operation": "propose-rename",
            "snapshot_id": "$last",
            "uri": child_uri,
            "offset": child.rfind("answer").unwrap(),
            "new_name": "computed-answer"
        },
        {
            "schema_version": terrane_compiler::tooling::SCHEMA_VERSION,
            "request_id": "apply-rename",
            "operation": "apply-edits",
            "proposal_id": "$last-proposal"
        }
    ]);
    fs::write(&request_path, requests.to_string()).unwrap();
    let output = Command::new(binary)
        .args(["query", "--request"])
        .arg(&request_path)
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    let frames = String::from_utf8(output.stdout).unwrap();
    assert_eq!(frames.lines().count(), 3);
    assert!(
        fs::read_to_string(main_path)
            .unwrap()
            .contains("function computed-answer int")
    );
    assert!(
        fs::read_to_string(child_path)
            .unwrap()
            .contains("return computed-answer;")
    );
}

#[test]
fn source_formatter_checks_then_applies_an_idempotent_edit() {
    let binary = env!("CARGO_BIN_EXE_terrane");
    let directory = TemporaryDirectory::new("formatter");
    fs::create_dir_all(directory.path()).unwrap();
    let source = directory.path().join("format.trn");
    fs::write(&source, "function main;   \r\n    value int = 1   \r\n").unwrap();

    let check = Command::new(binary)
        .args(["fmt", "--check"])
        .arg(&source)
        .output()
        .unwrap();
    assert_eq!(check.status.code(), Some(1));
    assert_eq!(
        String::from_utf8(check.stdout).unwrap().trim(),
        source.display().to_string()
    );
    let apply = Command::new(binary)
        .arg("fmt")
        .arg(&source)
        .output()
        .unwrap();
    assert!(apply.status.success(), "{apply:?}");
    assert_eq!(
        fs::read_to_string(&source).unwrap(),
        "function main;\r\n    value int = 1\r\n"
    );
    let clean = Command::new(binary)
        .args(["fmt", "--check"])
        .arg(&source)
        .output()
        .unwrap();
    assert!(clean.status.success(), "{clean:?}");
    assert_eq!(clean.stdout, b"");
}
