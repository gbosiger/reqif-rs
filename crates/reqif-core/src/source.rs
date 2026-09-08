use std::path::{Path, PathBuf};

#[derive(Debug)]
pub struct Source {
    path: PathBuf,
}

#[derive(Clone, Debug)]
pub struct LoadedSource {
    path: PathBuf,
    buffer: String,
}

impl Source {
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }

    pub fn load(self) -> Result<LoadedSource, std::io::Error> {
        let buffer = std::fs::read_to_string(&self.path)?;

        Ok(LoadedSource::new(self.path, buffer))
    }
}

impl LoadedSource {
    /// Creates a source from text, using a path or logical name for diagnostics.
    pub fn new(path: PathBuf, buffer: String) -> Self {
        Self { path, buffer }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn buffer(&self) -> &str {
        &self.buffer
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn in_memory_source_preserves_name_and_text() {
        let source = LoadedSource::new("memory.reqif".into(), "<REQ-IF/>\n".into());

        assert_eq!(source.path(), Path::new("memory.reqif"));
        assert_eq!(source.buffer(), "<REQ-IF/>\n");
    }

    #[test]
    fn loaded_file_preserves_path_and_text() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/source.rs");
        let source = Source::new(path.clone()).load().unwrap();

        assert_eq!(source.path(), path);
        assert_eq!(source.buffer(), include_str!("source.rs"));
    }

    #[test]
    fn loading_missing_file_returns_io_error() {
        // A regular file cannot have a child path.
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml/missing.reqif");
        assert!(Source::new(path).load().is_err());
    }
}
