use std::borrow::Cow;
use std::fmt;
use std::path::PathBuf;
use std::sync::{Arc, OnceLock};

use brotli::enc::BrotliEncoderParams;
use laravel::config::app::App;
use laravel::storage::Bytes;

use crate::hash::content_hash;

// A file of the host's public directory that the panel's pages load, read once, or with `APP_DEBUG` on each call.
#[derive(Debug, Clone)]
pub(crate) struct PublicFile {
    url: Cow<'static, str>,
    is_named_by_content: bool,
    read: Arc<OnceLock<Arc<Contents>>>,
}

pub(crate) struct Contents {
    pub(crate) plain: Bytes,
    pub(crate) hash: String,
    brotli: OnceLock<Option<Bytes>>,
}

impl PublicFile {
    pub(crate) fn new(url: impl Into<Cow<'static, str>>) -> Self {
        Self {
            url: url.into(),
            is_named_by_content: false,
            read: Arc::default(),
        }
    }

    // A chunk of Vite's, whose name holds the hash of its content.
    pub(crate) fn chunk(path: &str) -> Self {
        Self {
            is_named_by_content: true,
            ..Self::new(format!("/{path}"))
        }
    }

    pub(crate) fn url(&self) -> &str {
        &self.url
    }

    pub(crate) fn is_named_by_content(&self) -> bool {
        self.is_named_by_content
    }

    pub(crate) fn is_public_path(&self) -> bool {
        self.url.starts_with('/') && !self.url.starts_with("//") && !self.url.contains(['?', '#'])
    }

    // Where the file should be, when it isn't there.
    pub(crate) fn missing_from(&self, app: &App) -> Option<PathBuf> {
        let path = self.path(app);
        (!path.is_file()).then_some(path)
    }

    pub(crate) fn contents(&self) -> Option<Arc<Contents>> {
        let config = laravel::config();
        let read = || {
            let plain = std::fs::read(self.path(&config.app)).ok()?;
            Some(Arc::new(Contents::new(plain)))
        };
        if config.app.debug {
            return read();
        }
        // A read that fails is tried again by the next request.
        if let Some(contents) = self.read.get() {
            return Some(Arc::clone(contents));
        }
        let contents = read()?;
        Some(Arc::clone(self.read.get_or_init(|| contents)))
    }

    pub(crate) fn hash(&self) -> Option<String> {
        self.contents().map(|contents| contents.hash.clone())
    }

    pub(crate) fn versioned_url(&self) -> String {
        match self.hash() {
            Some(hash) => format!("{}?id={hash}", self.url),
            None => self.url.to_string(),
        }
    }

    fn path(&self, app: &App) -> PathBuf {
        app.public_path(self.url.trim_start_matches('/'))
    }
}

impl Contents {
    pub(crate) fn new(plain: Vec<u8>) -> Self {
        Self {
            hash: content_hash(&plain),
            plain: plain.into(),
            brotli: OnceLock::new(),
        }
    }

    // Compressed for the first browser that asks, and kept. Quality 11 takes 40 times as long as 9 on The Forge's theme,
    // for 7% less.
    pub(crate) fn brotli(&self) -> Option<Bytes> {
        self.brotli
            .get_or_init(|| {
                let params = BrotliEncoderParams {
                    quality: 9,
                    size_hint: self.plain.len(),
                    ..Default::default()
                };
                let mut compressed = Vec::new();
                brotli::BrotliCompress(&mut &self.plain[..], &mut compressed, &params).ok()?;
                (compressed.len() < self.plain.len()).then(|| compressed.into())
            })
            .clone()
    }
}

// The file's bytes would fill a panel's debug output.
impl fmt::Debug for Contents {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Contents")
            .field("hash", &self.hash)
            .finish_non_exhaustive()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_public_path_starts_with_one_slash_and_has_no_query() {
        assert!(PublicFile::new("/build/halogen/theme.css").is_public_path());
        for url in [
            "build/halogen/theme.css",
            "https://cdn.example.com/theme.css",
            "//cdn.example.com/theme.css",
            "/build/halogen/theme.css?v=2",
            "/build/halogen/theme.css#top",
        ] {
            assert!(!PublicFile::new(url).is_public_path(), "{url}");
        }
    }

    #[test]
    fn a_files_brotli_copy_is_smaller_and_reads_back_as_the_file() {
        let css = ".border{border-width:1px}".repeat(200);
        let contents = Contents::new(css.clone().into_bytes());
        let compressed = contents.brotli().expect("a smaller copy");
        assert!(compressed.len() < css.len() / 10, "{} bytes", compressed.len());
        let mut plain = Vec::new();
        brotli::BrotliDecompress(&mut &compressed[..], &mut plain).expect("a Brotli stream");
        assert_eq!(plain, css.into_bytes());
        // Brotli's own frame would make an almost empty file larger.
        assert_eq!(Contents::new(b"a".to_vec()).brotli(), None);
    }
}
