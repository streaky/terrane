//! Private protocol with `tools/native_build_budget.py`. No coordinator, job
//! override or filesystem work for ordinary compiler and editor invocations.
use std::ffi::OsString;
use std::io::{self, Read as _};
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::process::{Command, Output};

/// Admission covers native work only. Acquire before selecting a build
/// directory so queued requests can reuse newly warmed intermediates.
#[derive(Debug, Default)]
#[must_use]
pub struct TestBuild {
    admission: Option<UnixStream>,
    jobserver: Option<OsString>,
}

impl TestBuild {
    /// Private run address, never an input to a generated Cargo workspace.
    pub const POOL: &str = "TERRANE_TEST_BUILD_POOL";

    /// # Errors
    /// Returns an error if the selected test driver cannot admit the build.
    pub fn acquire() -> io::Result<Self> {
        let Some(directory) = std::env::var_os(Self::POOL) else {
            return Ok(Self::default());
        };
        let directory = Path::new(&directory);
        let mut admission = UnixStream::connect(directory.join("admit"))?;
        let mut mode = [0];
        admission.read_exact(&mut mode)?;
        let jobserver = match mode[0] {
            b'+' => {
                let mut flags = OsString::from("-j --jobserver-auth=fifo:");
                flags.push(directory.join("jobs"));
                Some(flags)
            }
            b'-' => None,
            _ => return Err(io::Error::other("invalid test build admission")),
        };
        Ok(Self {
            admission: Some(admission),
            jobserver,
        })
    }

    /// Children borrow jobserver tokens, not another top-level admission.
    pub fn configure(&self, command: &mut Command) {
        if self.admission.is_some() {
            command.env_remove(Self::POOL);
        }
        if let Some(flags) = &self.jobserver {
            command.env("CARGO_MAKEFLAGS", flags);
        }
    }

    /// For commands without a separate build-directory lease.
    ///
    /// # Errors
    /// Returns admission and process execution errors.
    pub fn output(command: &mut Command) -> io::Result<Output> {
        let permit = Self::acquire()?;
        permit.configure(command);
        command.output()
    }
}
