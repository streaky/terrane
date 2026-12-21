use std::path::{Path, PathBuf};
use std::sync::Arc;

pub use terrane_lexer::Span;

#[derive(Clone, Copy, Debug)]
enum Origin {
    Unverified,
    Disk,
    EditorGenerated,
}

#[cfg(test)]
thread_local! {
    static ELIGIBILITY_READS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

fn editor_output(path: &Path) -> bool {
    path.ancestors()
        .any(|dir| dir.ends_with(".trn/editor-generated"))
}

#[derive(Clone, Debug, serde::Serialize)]
pub struct SourceFile {
    id: u32,
    path: PathBuf,
    text: Arc<str>,
    #[serde(skip)]
    line_starts: Arc<[usize]>,
    #[serde(skip)]
    origin: Origin,
    /// Keep verified dependency paths available while a loaded graph is in use.
    #[serde(skip)]
    pub(crate) package_lease: Option<crate::shared_cache::Lease>,
}
impl<'de> serde::Deserialize<'de> for SourceFile {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(serde::Deserialize)]
        struct Stored {
            id: u32,
            path: PathBuf,
            text: String,
        }
        let stored = <Stored as serde::Deserialize>::deserialize(deserializer)?;
        Ok(Self::new(stored.id, stored.path, stored.text))
    }
}

impl SourceFile {
    #[must_use]
    pub fn new(id: u32, path: PathBuf, text: String) -> Self {
        Self::from_shared(id, path, text.into())
    }

    /// Construct unverified editor input without copying the buffer.
    #[must_use]
    pub fn from_shared(id: u32, path: PathBuf, text: Arc<str>) -> Self {
        let line_starts = std::iter::once(0)
            .chain(text.match_indices('\n').map(|(offset, _)| offset + 1))
            .collect::<Vec<_>>();
        Self {
            id,
            path,
            text,
            origin: Origin::Unverified,
            line_starts: line_starts.into(),
            package_lease: None,
        }
    }
    pub(crate) fn loaded(id: u32, path: PathBuf, text: String) -> Self {
        Self {
            origin: Origin::Disk,
            ..Self::new(id, path, text)
        }
    }

    #[must_use]
    pub const fn id(&self) -> u32 {
        self.id
    }
    pub(crate) fn with_id(mut self, id: u32) -> Self {
        self.id = id;
        self
    }

    /// Resolve an existing source's filesystem identity without rebuilding its text.
    ///
    /// # Errors
    ///
    /// Returns the filesystem error if the path cannot be resolved.
    pub fn canonicalize_path(&mut self) -> std::io::Result<()> {
        let path = self.path.canonicalize()?;
        if path != self.path && editor_output(&self.path) {
            self.origin = Origin::EditorGenerated;
        }
        self.path = path;
        Ok(())
    }

    pub(crate) fn set_editor_output(&mut self, path: PathBuf) {
        self.origin = Origin::EditorGenerated;
        self.path = path;
    }

    // A retained editor snapshot also owns these sources for later edit
    // previews. Identical bytes alone do not identify their provenance.
    pub(crate) fn origin_tag(&self) -> u8 {
        self.origin as u8
    }

    #[cfg(test)]
    pub(crate) fn eligibility_reads() -> usize {
        ELIGIBILITY_READS.with(std::cell::Cell::get)
    }

    pub(crate) fn allows_persistence(&self, canonical: &Path) -> bool {
        // Another session can reopen published output through an ordinary file
        // URI (even a symlink), with no retained editor snapshot or origin tag.
        if editor_output(canonical) || (self.path != canonical && editor_output(&self.path)) {
            return false;
        }
        match self.origin {
            Origin::Disk => true,
            Origin::Unverified if canonical.is_file() => {
                #[cfg(test)]
                ELIGIBILITY_READS.with(|reads| reads.set(reads.get() + 1));
                std::fs::read(canonical).is_ok_and(|bytes| bytes == self.text.as_bytes())
            }
            Origin::EditorGenerated | Origin::Unverified => false,
        }
    }

    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }
    #[must_use]
    pub fn text(&self) -> &str {
        &self.text
    }

    pub(crate) fn shared_text(&self) -> Arc<str> {
        Arc::clone(&self.text)
    }
    /// UTF-8 byte offsets of line starts, including the empty line after a final newline.
    #[must_use]
    pub fn line_starts(&self) -> &[usize] {
        &self.line_starts
    }

    #[must_use]
    pub fn line_column(&self, offset: usize) -> (usize, usize) {
        let mut offset = offset.min(self.text.len());
        while !self.text.is_char_boundary(offset) {
            offset -= 1;
        }
        let line_index = self
            .line_starts
            .partition_point(|start| *start <= offset)
            .saturating_sub(1);
        let line_start = self.line_starts[line_index];
        (
            line_index + 1,
            self.text[line_start..offset].chars().count() + 1,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn line_columns_bound_invalid_offsets_to_source_text() {
        let source = SourceFile::new(1, PathBuf::from("source.trn"), "a🙂\nnext".to_owned());
        assert_eq!(source.line_column(2), (1, 2));
        assert_eq!(source.line_column(usize::MAX), (2, 5));
    }

    #[test]
    fn cached_source_rebuilds_line_index_for_unicode_diagnostics() {
        let source = SourceFile::new(7, PathBuf::from("cached.trn"), "🙂\nαβ\nend".to_owned());
        let encoded = serde_json::to_vec(&source).unwrap();
        let restored: SourceFile = serde_json::from_slice(&encoded).unwrap();
        assert_eq!(restored.line_column(7), (2, 2));
        assert_eq!(restored.line_column(10), (3, 1));
    }
}
