use std::fs::File;
use std::io::Read;
use std::path::PathBuf;

pub struct Source {
    path: PathBuf,
}

pub struct LoadedSource {
    buffer: String,
}

pub struct ClosedSource;

impl Source {
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }

    pub fn load(self) -> Result<LoadedSource, std::io::Error> {
        let mut file = File::open(&self.path)?;
        let mut buffer = String::new();
        file.read_to_string(&mut buffer)?;

        Ok(LoadedSource { buffer })
    }
}

impl LoadedSource {
    pub fn close(self) -> ClosedSource {
        ClosedSource
    }

    pub fn buffer(&self) -> &str {
        &self.buffer
    }
}
