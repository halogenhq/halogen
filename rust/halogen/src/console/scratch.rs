//! A project in a temporary directory, for the generators' tests.

use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

use super::project::Project;

/// A project that is deleted when it is dropped.
pub(super) struct Scratch(pub(super) PathBuf);

impl Scratch {
    /// A project with `files`, each a path and its contents.
    pub(super) fn new(files: &[(&str, &str)]) -> Self {
        static PROJECTS: AtomicUsize = AtomicUsize::new(0);
        let project = PROJECTS.fetch_add(1, Ordering::Relaxed);
        let base = std::env::temp_dir().join(format!("halogen-console-{}-{project}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(&base).unwrap();
        let scratch = Self(base);
        for (file, contents) in files {
            scratch.write(file, contents);
        }
        scratch
    }

    pub(super) fn project(&self) -> Project<'_> {
        Project { base: &self.0 }
    }

    pub(super) fn write(&self, file: &str, contents: &str) {
        let path = self.0.join(file);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, contents).unwrap();
    }

    pub(super) fn read(&self, file: &str) -> String {
        fs::read_to_string(self.0.join(file)).unwrap_or_else(|error| panic!("{file}: {error}"))
    }

    pub(super) fn exists(&self, file: &str) -> bool {
        self.0.join(file).exists()
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
