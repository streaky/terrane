use std::collections::BTreeMap;
use std::fs;
use std::io::{self, Read as _, Write};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Deserializer};
use serde_json::value::RawValue;
use sha2::{Digest as _, Sha256};

use super::{MAX_OUTPUT, PROTOCOL_FORMAT, valid_generated_identity};
use crate::cache_io::HashWriter;

pub(super) const MANIFEST_NAME: &str = "manifest.json";
const MANIFEST_FORMAT: u32 = 1;
pub(super) const MAX_MANIFEST: usize = 1024 * 1024;

#[derive(serde::Serialize)]
#[serde(transparent)]
pub(super) struct Metadata(Box<RawValue>);

impl<'de> Deserialize<'de> for Metadata {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let raw = Box::<RawValue>::deserialize(deserializer)?;
        if raw.get().starts_with('{') {
            Ok(Self(raw))
        } else {
            Err(serde::de::Error::custom(
                "cache metadata must be a JSON object",
            ))
        }
    }
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Manifest<'a> {
    checksum: &'a str,
    #[serde(borrow)]
    payload: &'a RawValue,
}

#[derive(serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Payload {
    format: u32,
    protocol: u32,
    tool_identity: String,
    entries: BTreeMap<String, Entry>,
}

#[derive(serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Entry {
    sha256: String,
    metadata: Metadata,
}

impl Entry {
    pub(super) fn new(body: &str, metadata: Metadata) -> Self {
        Self {
            sha256: digest(body.as_bytes()),
            metadata,
        }
    }
}

pub(super) struct OfferedBody {
    sha256: String,
    text: String,
}

#[derive(Default)]
pub(super) struct Offers {
    pub(super) metadata: BTreeMap<String, Metadata>,
    pub(super) bodies: BTreeMap<String, OfferedBody>,
}

pub(super) fn tool_key(
    executable_identity: &str,
    package: &str,
    consumer: &str,
    arguments: &[String],
) -> String {
    let mut hash = HashWriter::new();
    hash.part(executable_identity.as_bytes());
    hash.part(package.as_bytes());
    hash.part(consumer.as_bytes());
    for argument in arguments {
        hash.part(argument.as_bytes());
    }
    hash.finish_hex()
}

pub(super) fn owned_directory(path: &Path) -> io::Result<bool> {
    match fs::symlink_metadata(path) {
        Ok(metadata) if metadata.is_dir() => Ok(true),
        Ok(_) => Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "not an owned directory",
        )),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error),
    }
}

pub(super) fn source_path(directory: &Path, identity: &str) -> PathBuf {
    directory.join(format!("{identity}.trn"))
}

pub(super) fn load(root: &Path, consumer: &str, tool_identity: &str) -> Offers {
    let mut directory = root.to_path_buf();
    for segment in [".trn", "generated", consumer] {
        directory.push(segment);
        if !owned_directory(&directory).unwrap_or(false) {
            return Offers::default();
        }
    }
    let Some(bytes) = read_regular(&directory.join(MANIFEST_NAME), MAX_MANIFEST) else {
        return Offers::default();
    };
    let Ok(manifest) = serde_json::from_slice::<Manifest<'_>>(&bytes) else {
        return Offers::default();
    };
    if manifest.checksum != digest(manifest.payload.get().as_bytes()) {
        return Offers::default();
    }
    let Ok(payload) = serde_json::from_str::<Payload>(manifest.payload.get()) else {
        return Offers::default();
    };
    if payload.format != MANIFEST_FORMAT
        || payload.protocol != PROTOCOL_FORMAT
        || payload.tool_identity != tool_identity
    {
        return Offers::default();
    }

    let mut offers = Offers::default();
    let mut remaining = MAX_OUTPUT;
    for (identity, entry) in payload.entries {
        if !valid_generated_identity(&identity) {
            continue;
        }
        let Some(bytes) = read_regular(&source_path(&directory, &identity), remaining) else {
            continue;
        };
        // Charge even invalid bodies so corrupt files cannot defeat the aggregate read budget.
        remaining -= bytes.len();
        if digest(&bytes) == entry.sha256
            && let Ok(text) = String::from_utf8(bytes)
        {
            offers.metadata.insert(identity.clone(), entry.metadata);
            offers.bodies.insert(
                identity,
                OfferedBody {
                    sha256: entry.sha256,
                    text,
                },
            );
        }
    }
    offers
}

pub(super) fn encode(tool_identity: String, entries: BTreeMap<String, Entry>) -> Option<Vec<u8>> {
    if entries.is_empty() {
        return None;
    }
    const PREFIX: &[u8] = b"{\"checksum\":\"";
    let mut bounded = LimitedBytes::new(MAX_MANIFEST);
    bounded.write_all(PREFIX).ok()?;
    bounded.write_all(&[b'0'; 64]).ok()?;
    bounded.write_all(b"\",\"payload\":").ok()?;
    let payload_start = bounded.bytes.len();
    serde_json::to_writer(
        &mut bounded,
        &Payload {
            format: MANIFEST_FORMAT,
            protocol: PROTOCOL_FORMAT,
            tool_identity,
            entries,
        },
    )
    .ok()?;
    let checksum = digest(&bounded.bytes[payload_start..]);
    bounded.bytes[PREFIX.len()..PREFIX.len() + 64].copy_from_slice(checksum.as_bytes());
    bounded.write_all(b"}").ok()?;
    Some(bounded.into_inner())
}

impl OfferedBody {
    pub(super) fn into_source(self, metadata: Metadata) -> (String, Entry) {
        (
            self.text,
            Entry {
                sha256: self.sha256,
                metadata,
            },
        )
    }
}

fn read_regular(path: &Path, max: usize) -> Option<Vec<u8>> {
    let metadata = fs::symlink_metadata(path).ok()?;
    let len = usize::try_from(metadata.len()).ok()?;
    if !metadata.is_file() || len > max {
        return None;
    }
    let mut bytes = Vec::with_capacity(len);
    fs::File::open(path)
        .ok()?
        .take(max as u64 + 1)
        .read_to_end(&mut bytes)
        .ok()?;
    (bytes.len() <= max).then_some(bytes)
}

pub(super) fn regular_matches(path: &Path, bytes: &[u8]) -> bool {
    if !fs::symlink_metadata(path)
        .is_ok_and(|metadata| metadata.is_file() && metadata.len() == bytes.len() as u64)
    {
        return false;
    }
    let Ok(mut file) = fs::File::open(path) else {
        return false;
    };
    let mut buffer = [0; 8192];
    for chunk in bytes.chunks(buffer.len()) {
        let buffer = &mut buffer[..chunk.len()];
        if file.read_exact(buffer).is_err() || &*buffer != chunk {
            return false;
        }
    }
    matches!(file.read(&mut buffer[..1]), Ok(0))
}

fn digest(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

pub(super) struct LimitedBytes {
    limit: usize,
    bytes: Vec<u8>,
}

impl LimitedBytes {
    pub(super) fn new(limit: usize) -> Self {
        Self {
            limit,
            bytes: Vec::new(),
        }
    }

    pub(super) fn into_inner(self) -> Vec<u8> {
        self.bytes
    }
}

impl Write for LimitedBytes {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        if bytes.len() > self.limit - self.bytes.len() {
            return Err(io::Error::other("serialization limit exceeded"));
        }
        self.bytes.extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
