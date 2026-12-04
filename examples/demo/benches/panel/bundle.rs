//! The JavaScript a first visit to each page loads before it renders: the embedded bundle's entry, the page's own
//! chunk and every module they import statically, as the browser fetches them. Modules that a page imports on demand
//! (a modal, a chart, an icon that the schema names) come later, so they aren't counted.

use std::collections::BTreeSet;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use flate2::Compression;
use flate2::write::GzEncoder;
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

/// The initial JavaScript of each page of the bundle in `dist`.
pub fn pages(dist: &Path) -> laravel::Result<Vec<Page>> {
    let entry = fs::canonicalize(dist.join("app.js"))?;
    let shell = graph([entry]);
    PAGES
        .iter()
        .map(|page| {
            let chunk = shell
                .iter()
                .find_map(|module| page_chunk(module, page))
                .ok_or_else(|| laravel::Error::msg(format!("the bundle in {} has no page {page}", dist.display())))?;
            let modules = graph(shell.iter().cloned().chain([chunk]));
            let (mut bytes, mut gzip_bytes) = (0, 0);
            for module in &modules {
                let source = fs::read(module)?;
                bytes += source.len();
                gzip_bytes += gzip_len(&source);
            }
            Ok(Page {
                page: (*page).to_owned(),
                files: modules.len(),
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

/// The modules `roots` import statically, themselves included.
fn graph(roots: impl IntoIterator<Item = PathBuf>) -> BTreeSet<PathBuf> {
    let mut modules = BTreeSet::new();
    let mut pending: Vec<PathBuf> = roots.into_iter().collect();
    while let Some(module) = pending.pop() {
        if !modules.insert(module.clone()) {
            continue;
        }
        let source = fs::read_to_string(&module).unwrap_or_default();
        pending.extend(
            static_imports(&source)
                .filter_map(|specifier| fs::canonicalize(module.with_file_name("").join(specifier)).ok()),
        );
    }
    modules
}

/// The relative modules that `source` imports statically: `import"./a.js"`, `import{b}from"./b.js"` and
/// `export*from"./c.js"`. A dynamic `import("./d.js")` has a parenthesis where these have a quote.
fn static_imports(source: &str) -> impl Iterator<Item = &str> {
    ["from", "import"].into_iter().flat_map(move |keyword| {
        source.match_indices(keyword).filter_map(move |(at, _)| {
            let rest = source[at + keyword.len()..].trim_start();
            let quote = rest.chars().next().filter(|quote| matches!(quote, '"' | '\'' | '`'))?;
            let specifier = &rest[1..rest[1..].find(quote)? + 1];
            ((specifier.starts_with("./") || specifier.starts_with("../")) && specifier.ends_with(".js"))
                .then_some(specifier)
        })
    })
}

/// The chunk of `page` that `module`'s page map loads, as `"./pages/Dashboard.tsx":()=>…import("./Dashboard-….js")`.
fn page_chunk(module: &Path, page: &str) -> Option<PathBuf> {
    let source = fs::read_to_string(module).ok()?;
    let key = format!("./pages/{page}.tsx\"");
    let rest = &source[source.find(&key)? + key.len()..];
    let rest = &rest[rest.find("import(")? + "import(".len()..];
    let quote = rest.chars().next()?;
    let specifier = &rest[1..rest[1..].find(quote)? + 1];
    fs::canonicalize(module.with_file_name("").join(specifier)).ok()
}
