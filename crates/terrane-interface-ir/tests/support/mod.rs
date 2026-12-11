use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
    sync::atomic::{AtomicU64, Ordering},
};

pub struct Fixture(pub PathBuf);
impl Fixture {
    pub fn with_dependencies(name: &str, src: &Path, dependencies: &[PathBuf]) -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let dir = std::env::temp_dir().join(format!(
            "terrane-interface-ir-{name}-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&dir).unwrap();
        let fixture = Self(dir);
        let toolchain = format!("+{}", terrane_rust_analysis::RUSTDOC_TOOLCHAIN);
        let mut rustdoc = fixture.document_command(&toolchain, name);
        for path in dependencies {
            let dep = path.file_stem().unwrap().to_str().unwrap();
            let metadata = fixture.0.join(format!("lib{dep}.rmeta"));
            let result = Command::new("rustc")
                .arg(&toolchain)
                .args([
                    "--edition=2024",
                    "--crate-type=lib",
                    "--emit=metadata",
                    "--crate-name",
                    dep,
                    "-o",
                ])
                .arg(&metadata)
                .arg(path)
                .output()
                .unwrap();
            assert!(
                result.status.success(),
                "{}: {}",
                path.display(),
                String::from_utf8_lossy(&result.stderr)
            );
            let result = fixture
                .document_command(&toolchain, dep)
                .arg(path)
                .output()
                .unwrap();
            assert!(
                result.status.success(),
                "{}",
                String::from_utf8_lossy(&result.stderr)
            );
            rustdoc.args(["--extern", &format!("{dep}={}", metadata.display())]);
        }
        let result = rustdoc.arg(src).output().unwrap();
        assert!(
            result.status.success(),
            "{}: {}",
            src.display(),
            String::from_utf8_lossy(&result.stderr)
        );
        fixture
    }

    fn document_command(&self, toolchain: &str, name: &str) -> Command {
        let mut cmd = Command::new("rustdoc");
        cmd.arg(toolchain)
            .args([
                "--edition=2024",
                "--crate-type=lib",
                "--crate-name",
                name,
                "-Z",
                "unstable-options",
                "--output-format=json",
                "-o",
            ])
            .arg(&self.0);
        cmd
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
