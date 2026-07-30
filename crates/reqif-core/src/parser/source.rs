use std::fs::File;
use std::io::Read;
use std::path::PathBuf;

pub struct Idle {
    _marker: std::marker::PhantomData<()>,
}

pub struct Loaded {
    _marker: std::marker::PhantomData<()>,
}

pub struct Closed {
    _marker: std::marker::PhantomData<()>,
}

pub struct Source<T> {
    path: PathBuf,
    buffer: Option<String>,
    _marker: std::marker::PhantomData<T>,
}

impl Source<Idle> {
    pub fn new(path: PathBuf) -> Self {
        Self {
            path,
            buffer: None,
            _marker: std::marker::PhantomData,
        }
    }

    pub fn load(self) -> Result<Source<Loaded>, std::io::Error> {
        let mut file = File::open(&self.path)?;
        let mut buffer = String::new();
        file.read_to_string(&mut buffer)?;
        Ok(Source {
            path: self.path,
            buffer: Some(buffer),
            _marker: std::marker::PhantomData,
        })
    }
}

impl Source<Loaded> {
    pub fn close(self) -> Source<Closed> {
        Source {
            path: self.path,
            buffer: None,
            _marker: std::marker::PhantomData,
        }
    }

    pub fn buffer(&self) -> &str {
        self.buffer
            .as_ref()
            .expect("Buffer shall be present in this state of Source")
            .as_str()
    }
}
