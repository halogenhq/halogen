//! The JavaScript a first visit to each page loads before it renders: the renderer's entry, the page's own chunk and
//! every chunk they import statically, as the browser fetches them, which the renderer's Vite manifest lists. Chunks
//! that a page imports on demand (a modal, a chart, an icon that the schema names) come later, so they aren't counted.

use std::collections::{BTreeMap, BTreeSet};
use std::io::Write;

use flate2::Compression;
use flate2::write::GzEncoder;
use halogen::Renderer;
use serde::{Deserialize, Serialize};

/// The panel's pages, by the Inertia component that renders them.
const PAGES: [&str; 7] = [
    "Resources/Index",
    "Resources/Create",
    "Resources/Edit",
    "Resources/View",
    "Dashboard",
    "Pages/Show",
    "Auth/Login",
];

#[derive(Serialize, Deserialize)]
pub struct Page {
    pub page: String,
    pub files: usize,
    pub bytes: usize,
    pub gzip_bytes: usize,
}

/// A chunk of Vite's manifest: its file, and the manifest's keys of the chunks it imports statically.
#[derive(Deserialize)]
struct Chunk {
    file: String,
    #[serde(default)]
    imports: Vec<String>,
}

/// The initial JavaScript of each page of the renderer `R`'s bundle.
pub fn pages<R: Renderer>() -> laravel::Result<Vec<Page>> {
    let manifest: BTreeMap<String, Chunk> = serde_json::from_slice(file::<R>("manifest.json")?)?;
    let entry = manifest
        .iter()
        .find_map(|(key, chunk)| (chunk.file == "app.js").then_some(key.as_str()))
        .ok_or_else(|| laravel::Error::msg("the manifest has no app.js"))?;
    PAGES
        .iter()
        .map(|page| {
            let key = format!("src/pages/{page}.tsx");
            if !manifest.contains_key(&key) {
                return Err(laravel::Error::msg(format!("the bundle has no page {page}")));
            }
            let (mut bytes, mut gzip_bytes) = (0, 0);
            let files = graph(&manifest, [entry, key.as_str()]);
            for path in &files {
                let source = file::<R>(path)?;
                bytes += source.len();
                gzip_bytes += gzip_len(source);
            }
            Ok(Page {
                page: (*page).to_owned(),
                files: files.len(),
                bytes,
                gzip_bytes,
            })
        })
        .collect()
}

/// The size of `bytes` compressed as a server compresses them, with gzip's default level.
pub fn gzip_len(bytes: &[u8]) -> usize {
    let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
    encoder.write_all(bytes).expect("compressing into memory");
    encoder.finish().expect("compressing into memory").len()
}

/// The files of the manifest's chunks `roots` and of the chunks they import statically, themselves included.
fn graph<'a>(manifest: &'a BTreeMap<String, Chunk>, roots: impl IntoIterator<Item = &'a str>) -> BTreeSet<&'a str> {
    let (mut keys, mut files) = (BTreeSet::new(), BTreeSet::new());
    let mut pending: Vec<&str> = roots.into_iter().collect();
    while let Some(key) = pending.pop() {
        if !keys.insert(key) {
            continue;
        }
        if let Some(chunk) = manifest.get(key) {
            files.insert(chunk.file.as_str());
            pending.extend(chunk.imports.iter().map(String::as_str));
        }
    }
    files
}

/// The bundle's file at `path`, as the renderer embeds it.
fn file<R: Renderer>(path: &str) -> laravel::Result<&'static [u8]> {
    R::ASSETS
        .get(path)
        .ok_or_else(|| laravel::Error::msg(format!("the bundle has no {path}")))
}
