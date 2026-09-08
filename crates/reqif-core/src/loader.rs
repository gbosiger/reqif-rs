//! Bounded resource loading with worker-owned fragments and deterministic output.

use std::{
    num::NonZeroUsize,
    path::PathBuf,
    sync::{
        atomic::{AtomicUsize, Ordering},
        mpsc,
    },
    thread,
};

use crate::{
    source::{LoadedSource, Source},
    store::{Diagnostic, ResourceStore},
};

/// Input adapters parse independently; cross-resource resolution belongs to
/// `Store::join`. Adapters must not depend on the order of concurrent calls.
pub trait ResourceLoader: Sync {
    fn load(&self, source: LoadedSource) -> Result<ResourceStore, Vec<Diagnostic>>;
}

pub struct LoadRequest<'a> {
    pub path: PathBuf,
    /// Optional source-locator path; diagnostics and I/O always use `path`.
    pub locator_path: Option<PathBuf>,
    pub loader: &'a dyn ResourceLoader,
}

/// Reads and parses at most `workers` resources concurrently. Results and errors
/// are returned in request order, regardless of worker completion order.
///
/// Any input error discards the batch's successful fragments. A backend panic is
/// a programming failure and propagates; it is not disguised as invalid input.
/// Memory usage is proportional to the batch, not just the worker count.
pub fn load_resources(
    requests: &[LoadRequest<'_>],
    workers: NonZeroUsize,
) -> Result<Vec<ResourceStore>, Vec<Diagnostic>> {
    let next = AtomicUsize::new(0);
    let results = thread::scope(|scope| {
        let (send, receive) = mpsc::channel();
        for _ in 0..workers.get().min(requests.len()) {
            let send = send.clone();
            let next = &next;
            scope.spawn(move || {
                loop {
                    let index = next.fetch_add(1, Ordering::Relaxed);
                    let Some(request) = requests.get(index) else {
                        break;
                    };
                    let source = Source::new(request.path.clone());
                    let source = match &request.locator_path {
                        Some(locator_path) => source.with_locator_path(locator_path.clone()),
                        None => source,
                    };
                    let result = match source.load() {
                        Ok(source) => request.loader.load(source),
                        Err(error) => {
                            Err(vec![Diagnostic::at(&request.path, None, error.to_string())])
                        }
                    };
                    send.send((index, result))
                        .expect("collector outlives workers");
                }
            });
        }
        drop(send);
        let mut results: Vec<_> = receive.into_iter().collect();
        results.sort_unstable_by_key(|(index, _)| *index);
        results
    });
    let mut fragments = Vec::with_capacity(requests.len());
    let mut errors = Vec::new();
    for (index, result) in results {
        match result {
            Ok(fragment) => fragments.push(fragment),
            Err(diagnostics) if diagnostics.is_empty() => errors.push(Diagnostic::at(
                &requests[index].path,
                None,
                "loader failed without providing diagnostics",
            )),
            Err(diagnostics) => errors.extend(diagnostics),
        }
    }
    if errors.is_empty() {
        Ok(fragments)
    } else {
        Err(errors)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Condvar, Mutex};

    struct ReversedLoader {
        finished_second: (Mutex<bool>, Condvar),
        completed: Mutex<Vec<PathBuf>>,
        fail: bool,
    }

    impl ResourceLoader for ReversedLoader {
        fn load(&self, source: LoadedSource) -> Result<ResourceStore, Vec<Diagnostic>> {
            let (lock, ready) = &self.finished_second;
            if source.path().ends_with("Cargo.toml") {
                drop(
                    ready
                        .wait_while(lock.lock().unwrap(), |finished| !*finished)
                        .unwrap(),
                );
                self.completed.lock().unwrap().push(source.path().into());
            } else {
                self.completed.lock().unwrap().push(source.path().into());
                *lock.lock().unwrap() = true;
                ready.notify_all();
            }
            if self.fail {
                Err(vec![Diagnostic::at(source.path(), None, "test failure")])
            } else {
                Ok(ResourceStore::new(source))
            }
        }
    }

    #[test]
    fn completion_order_does_not_change_results_or_diagnostics() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        for fail in [false, true] {
            let loader = ReversedLoader {
                finished_second: (Mutex::new(false), Condvar::new()),
                completed: Mutex::new(Vec::new()),
                fail,
            };
            let requests = [
                LoadRequest {
                    path: root.join("Cargo.toml"),
                    locator_path: None,
                    loader: &loader,
                },
                LoadRequest {
                    path: root.join("src/lib.rs"),
                    locator_path: None,
                    loader: &loader,
                },
            ];
            let result = load_resources(&requests, NonZeroUsize::new(2).unwrap());
            assert_eq!(
                *loader.completed.lock().unwrap(),
                [requests[1].path.clone(), requests[0].path.clone()]
            );
            let paths: Vec<_> = match result {
                Ok(fragments) => fragments
                    .into_iter()
                    .map(|f| f.source.path().to_owned())
                    .collect(),
                Err(errors) => errors
                    .into_iter()
                    .map(|e| e.location.unwrap().path)
                    .collect(),
            };
            assert_eq!(paths, [requests[0].path.clone(), requests[1].path.clone()]);
        }
    }

    struct EmptyLoader;
    impl ResourceLoader for EmptyLoader {
        fn load(&self, source: LoadedSource) -> Result<ResourceStore, Vec<Diagnostic>> {
            Ok(ResourceStore::new(source))
        }
    }

    #[test]
    fn empty_batch_and_worker_limits() {
        assert!(load_resources(&[], NonZeroUsize::MIN).unwrap().is_empty());
        let request = LoadRequest {
            path: PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml"),
            locator_path: None,
            loader: &EmptyLoader,
        };
        for workers in [1, 4] {
            assert_eq!(
                load_resources(
                    std::slice::from_ref(&request),
                    NonZeroUsize::new(workers).unwrap()
                )
                .unwrap()
                .len(),
                1
            );
        }
    }

    #[test]
    fn request_locator_path_reaches_the_loaded_source() {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml");
        let request = LoadRequest {
            path: path.clone(),
            locator_path: Some("manifest.toml".into()),
            loader: &EmptyLoader,
        };

        let resource = load_resources(&[request], NonZeroUsize::MIN)
            .unwrap()
            .pop()
            .unwrap();
        assert_eq!(resource.source.path(), path);
        assert_eq!(
            resource.source.locator_path(),
            std::path::Path::new("manifest.toml")
        );
    }

    #[test]
    fn worker_count_bounds_concurrent_backend_calls() {
        struct CountingLoader {
            active: AtomicUsize,
            peak: AtomicUsize,
            barrier: std::sync::Barrier,
        }
        impl ResourceLoader for CountingLoader {
            fn load(&self, source: LoadedSource) -> Result<ResourceStore, Vec<Diagnostic>> {
                let active = self.active.fetch_add(1, Ordering::SeqCst) + 1;
                self.peak.fetch_max(active, Ordering::SeqCst);
                self.barrier.wait();
                self.active.fetch_sub(1, Ordering::SeqCst);
                Ok(ResourceStore::new(source))
            }
        }
        let loader = CountingLoader {
            active: AtomicUsize::new(0),
            peak: AtomicUsize::new(0),
            barrier: std::sync::Barrier::new(2),
        };
        let requests: Vec<_> = (0..6)
            .map(|_| LoadRequest {
                path: PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml"),
                locator_path: None,
                loader: &loader,
            })
            .collect();
        assert_eq!(
            load_resources(&requests, NonZeroUsize::new(2).unwrap())
                .unwrap()
                .len(),
            6
        );
        assert_eq!(loader.peak.load(Ordering::SeqCst), 2);
        assert_eq!(loader.active.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn io_errors_discard_the_batch() {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml");
        let requests = [
            LoadRequest {
                path: path.clone(),
                locator_path: None,
                loader: &EmptyLoader,
            },
            LoadRequest {
                path: path.join("not-a-file"),
                locator_path: None,
                loader: &EmptyLoader,
            },
        ];
        let Err(errors) = load_resources(&requests, NonZeroUsize::MIN) else {
            panic!("expected IO error")
        };
        assert_eq!(errors.len(), 1);
        assert_eq!(errors[0].location.as_ref().unwrap().path, requests[1].path);
    }

    #[test]
    fn failure_without_diagnostics_is_not_success() {
        struct FailingLoader;
        impl ResourceLoader for FailingLoader {
            fn load(&self, _: LoadedSource) -> Result<ResourceStore, Vec<Diagnostic>> {
                Err(Vec::new())
            }
        }
        let request = LoadRequest {
            path: PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml"),
            locator_path: None,
            loader: &FailingLoader,
        };
        let Err(errors) = load_resources(&[request], NonZeroUsize::MIN) else {
            panic!("expected backend failure");
        };
        assert_eq!(errors.len(), 1);
    }
}
