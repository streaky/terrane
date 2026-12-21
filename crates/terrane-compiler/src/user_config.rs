//! Independent sections of the per-user Terrane configuration.

use std::collections::BTreeMap;
use std::fs::File;
use std::io::{self, Read as _};
use std::path::Path;
use terrane_document_support::Document;

pub const DEFAULT_LSP_MEMORY_LIMIT: u64 = 16 << 30;

pub(crate) fn section(path: &Path, name: &str) -> Result<BTreeMap<String, Document>, String> {
    const LIMIT: usize = 64 * 1024;
    let file = match File::open(path) {
        Ok(file) => file,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(BTreeMap::new()),
        Err(error) => return Err(error.to_string()),
    };
    let mut text = String::new();
    file.take(LIMIT as u64 + 1)
        .read_to_string(&mut text)
        .map_err(|error| error.to_string())?;
    if text.len() > LIMIT {
        return Err("configuration exceeds 64 KiB".into());
    }
    if text.trim().is_empty() {
        return Ok(BTreeMap::new());
    }
    let Document::Map(mut document) =
        terrane_document_support::parse_yaml_document(&text, 8, LIMIT, 0)
            .map_err(|error| error.message)?
    else {
        return Err("expected a YAML mapping".into());
    };
    match document.remove(name) {
        None => Ok(BTreeMap::new()),
        Some(Document::Map(values)) => Ok(values),
        Some(_) => Err(format!("{name} must be a mapping")),
    }
}

pub(crate) fn quantity(text: &str, units: &[(&str, u64)]) -> Option<u64> {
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
}

pub(crate) fn bytes(text: &str) -> Option<u64> {
    quantity(
        text,
        &[
            ("GiB", 1 << 30),
            ("MiB", 1 << 20),
            ("KiB", 1 << 10),
            ("B", 1),
        ],
    )
}

/// Soft memory budget in bytes for one language-server process.
///
/// # Errors
/// Returns a description of malformed YAML or invalid language-server settings.
pub fn lsp_memory_limit() -> Result<u64, String> {
    let Some(home) = std::env::home_dir().filter(|path| path.is_absolute()) else {
        return Ok(DEFAULT_LSP_MEMORY_LIMIT);
    };
    memory_limit_at(&home.join(".terrane/config.yaml"))
}

fn memory_limit_at(path: &Path) -> Result<u64, String> {
    let mut settings = section(path, "lsp")?;
    let limit = settings.remove("memory-limit");
    if let Some(name) = settings.keys().next() {
        return Err(format!("unknown lsp setting `{name}`"));
    }
    let Some(value) = limit else {
        return Ok(DEFAULT_LSP_MEMORY_LIMIT);
    };
    if let Document::String(text) = value
        && let Some(size) = bytes(&text).or_else(|| quantity(&text, &[("G", 1 << 30)]))
    {
        return Ok(size);
    }
    Err("lsp.memory-limit must be a positive byte size, for example 16GiB".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn editor_budget_is_independent_of_disk_collection() {
        let dir = crate::native_hydration::Scratch::create(&std::env::temp_dir()).unwrap();
        let config = dir.path().join("config.yaml");
        assert_eq!(memory_limit_at(&config).unwrap(), 16 << 30);
        let read = |yaml: &str| {
            std::fs::write(&config, yaml).unwrap();
            memory_limit_at(&config)
        };
        assert_eq!(read("cache:\n  max-size: 1GiB").unwrap(), 16 << 30);
        assert_eq!(
            read("cache:\n  max-size: 20GiB\nlsp:\n  memory-limit: 512 MiB").unwrap(),
            512 << 20
        );
        assert_eq!(read("lsp:\n  memory-limit: 3G").unwrap(), 3 << 30);
        for invalid in ["0GiB", "2", "-1B", "18446744073709551615GiB", "1GB"] {
            assert!(read(&format!("lsp:\n  memory-limit: {invalid}")).is_err());
        }
        assert!(read("lsp:\n  max-size: 1GiB").is_err());
    }
}
