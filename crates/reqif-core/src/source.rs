use std::{
    path::{Path, PathBuf},
    sync::{Arc, OnceLock},
};

#[derive(Debug)]
pub struct Source {
    path: PathBuf,
    locator_path: Option<PathBuf>,
}

#[derive(Clone, Debug)]
pub struct LoadedSource {
    path: PathBuf,
    locator_path: PathBuf,
    buffer: String,
    line_starts: OnceLock<Arc<[usize]>>,
}

impl Source {
    pub fn new(path: PathBuf) -> Self {
        Self {
            path,
            locator_path: None,
        }
    }

    /// Sets the path used in generated source locators while retaining `path`
    /// for I/O and diagnostics.
    pub fn with_locator_path(mut self, locator_path: PathBuf) -> Self {
        self.locator_path = Some(locator_path);
        self
    }

    pub fn load(self) -> Result<LoadedSource, std::io::Error> {
        let buffer = std::fs::read_to_string(&self.path)?;

        let mut source = LoadedSource::new(self.path, buffer);
        if let Some(locator_path) = self.locator_path {
            source = source.with_locator_path(locator_path);
        }
        Ok(source)
    }
}

impl LoadedSource {
    /// Creates a source from text, using a path or logical name for diagnostics.
    pub fn new(path: PathBuf, buffer: String) -> Self {
        Self {
            locator_path: path.clone(),
            path,
            buffer,
            line_starts: OnceLock::new(),
        }
    }

    /// Sets the path used in generated source locators while retaining `path`
    /// for diagnostics.
    pub fn with_locator_path(mut self, locator_path: PathBuf) -> Self {
        self.locator_path = locator_path;
        self
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn locator_path(&self) -> &Path {
        &self.locator_path
    }

    pub fn buffer(&self) -> &str {
        &self.buffer
    }

    /// Returns the one-based line and Unicode character column of an original byte offset.
    ///
    /// LF, CRLF, and bare CR each end a line. An offset at the end of the buffer
    /// is valid; offsets beyond it or inside a UTF-8 character return `None`.
    pub fn try_line_column(&self, offset: usize) -> Option<(usize, usize)> {
        self.buffer
            .is_char_boundary(offset)
            .then(|| self.line_column(offset))
    }

    /// Returns one-based line and character column for a validated byte offset.
    /// LF, CRLF, and bare CR each end a line.
    pub(crate) fn line_column(&self, offset: usize) -> (usize, usize) {
        let starts = self.line_starts.get_or_init(|| {
            let bytes = self.buffer.as_bytes();
            let line_starts = bytes
                .iter()
                .enumerate()
                .filter_map(|(index, byte)| match byte {
                    b'\n' => Some(index + 1),
                    b'\r' if bytes.get(index + 1) != Some(&b'\n') => Some(index + 1),
                    _ => None,
                });
            std::iter::once(0)
                .chain(line_starts)
                .collect::<Vec<_>>()
                .into()
        });
        let line = starts.partition_point(|&start| start <= offset);
        let column = self.buffer[starts[line - 1]..offset].chars().count() + 1;
        (line, column)
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn in_memory_source_preserves_name_and_text() {
        let source = LoadedSource::new("memory.reqif".into(), "<REQ-IF/>\n".into());

        assert_eq!(source.path(), Path::new("memory.reqif"));
        assert_eq!(source.locator_path(), Path::new("memory.reqif"));
        assert_eq!(source.buffer(), "<REQ-IF/>\n");
    }

    #[test]
    fn loaded_file_preserves_path_and_text() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/source.rs");
        let source = Source::new(path.clone()).load().unwrap();

        assert_eq!(source.path(), path);
        assert_eq!(source.locator_path(), source.path());
        assert_eq!(source.buffer(), include_str!("source.rs"));
    }

    #[test]
    fn loading_missing_file_returns_io_error() {
        // A regular file cannot have a child path.
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml/missing.reqif");
        assert!(Source::new(path).load().is_err());
    }

    #[test]
    fn locator_path_can_differ_from_diagnostic_path() {
        let source = LoadedSource::new("/tmp/project/input.toml".into(), "text".into())
            .with_locator_path("input.toml".into());

        assert_eq!(source.path(), Path::new("/tmp/project/input.toml"));
        assert_eq!(source.locator_path(), Path::new("input.toml"));
    }

    #[test]
    fn line_column_counts_cr_lf_and_crlf_with_unicode_columns() {
        let source = LoadedSource::new("design.md".into(), "é\r🧪x\r\nβ\n\r".into());

        assert_eq!(source.line_column(3), (2, 1));
        assert_eq!(source.line_column(7), (2, 2));
        assert_eq!(source.line_column(9), (2, 4));
        assert_eq!(source.line_column(10), (3, 1));
        assert_eq!(source.line_column(13), (4, 1));
        assert_eq!(source.line_column(14), (5, 1));
    }
}
