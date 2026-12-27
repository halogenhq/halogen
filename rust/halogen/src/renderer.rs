use std::borrow::Cow;
use std::collections::{HashMap, VecDeque};
use std::path::Path;
use std::sync::{Arc, LazyLock, Mutex, PoisonError};

use laravel::embed::Embedded;
use laravel::routing::Router;
use serde::Deserialize;

use crate::boot::short_name;
use crate::plugin::{SHARED_MODULES, is_plain_name};
use crate::schema::{self, PageComponent};

pub(crate) const ENTRY: &str = "app.js";

pub(crate) const VERSION_FILE: &str = "version.json";

// Where a renderer's screen document takes the panel's words.
pub(crate) const SCREEN_WORDS: &str = r#"<script type="application/json"></script>"#;

pub(crate) const BUNDLE: [&str; 5] = [ENTRY, "app.css", "fonts.css", "manifest.json", VERSION_FILE];

pub(crate) const STUBS: [&str; 6] = [
    "component.field",
    "component.column",
    "component.entry",
    "page.custom",
    "extensions.vite.config",
    "theme.css",
];

/// A frontend that renders the panel's schema: an npm package's built bundle, which a crate embeds,
/// and what Halogen's generators and import map need to know of it. The panel chooses one with
/// [`Panel::renderer`](crate::Panel::renderer), and serves its bundle at `/vendor/halogen-{ID}/`.
///
/// ```ignore
/// pub struct Fixture;
///
/// impl halogen::Renderer for Fixture {
///     const ID: &'static str = "fixture";
///     const PATH: &'static str = "fixture_renderer::Fixture";
///     const PACKAGE: &'static str = "@example/fixture-renderer";
///     const STYLESHEET: &'static str = "@example/fixture-renderer/app.css";
///     const ASSETS: Embedded = laravel::embed!("dist");
///     const DIST: &'static str = concat!(env!("CARGO_MANIFEST_DIR"), "/dist");
///     const SHARED_MODULES: &'static [(&'static str, &'static str)] = &[("fixture", "runtime/fixture.js")];
///     const EXTENSION: &'static str = "js";
///     const PAGES: &'static str = "src/pages";
///     const STUBS: &'static [(&'static str, &'static str)] = &[];
/// }
/// ```
pub trait Renderer: Send + Sync + 'static {
    /// The renderer's ID, a plain name such as `fixture`: it names the renderer in boot errors, its
    /// asset modules' target, and its vendor namespace, `halogen-fixture`.
    const ID: &'static str;

    /// The path that the host's code names it by, which `halogen:install` writes, such as
    /// `fixture_renderer::Fixture`.
    const PATH: &'static str;

    /// Its npm package, which `make:halogen-theme` installs.
    const PACKAGE: &'static str;

    /// The stylesheet that a host's theme imports, a file of [`PACKAGE`](Self::PACKAGE), such as
    /// `@example/fixture-renderer/app.css`.
    const STYLESHEET: &'static str;

    /// Its built bundle, which `laravel::embed!` embeds: `app.js`, `app.css`, `fonts.css`, Vite's
    /// `manifest.json`, `version.json` with the schema version that `@halogenhq/core` built it for,
    /// such as `{"schema": 1}`, and an entry for each shared module, Halogen's and its own. The
    /// panel fails to boot when the version isn't this Halogen's [`schema::VERSION`].
    ///
    /// A file may have a copy that the build compressed with Brotli beside it, `app.js.br` beside
    /// `app.js`, which a browser that accepts Brotli gets. The panel compresses a file without one
    /// on each request.
    const ASSETS: Embedded;

    /// The module that renders the pages on the server, for [`Panel::ssr`](crate::Panel::ssr), which
    /// `include_bytes!` embeds. A renderer has none by default, and offers its own behind a Cargo
    /// feature, since only a panel with `ssr()` needs its bytes in the binary.
    ///
    /// It is one ES module that runs on Node with no other package, and reads `halogen.json` beside
    /// itself, where `halogen:ssr` writes `messages`, the catalog at each `panel.catalogUrl`, and
    /// `versions`, the asset version of each panel. It exports `serve({ host, port })`, which starts
    /// Inertia's SSR server on `127.0.0.1:13714` unless told otherwise, and `render(page)`, which
    /// answers Inertia's `{ head, body }`, or `null` for a page that it leaves to the browser.
    const SSR: Option<&'static [u8]> = None;

    /// The HTML document that draws a panel's screens as cards in an AI client's chat, which `include_str!`
    /// embeds. A panel whose renderer has none, the default, doesn't offer `show-screen` on its MCP server.
    ///
    /// It is one file that loads nothing, with an empty `<script type="application/json"></script>`, where
    /// the panel writes its build, its locale and its messages.
    const SCREEN: Option<&'static str> = None;

    /// The directory that [`ASSETS`](Self::ASSETS) embeds, `concat!(env!("CARGO_MANIFEST_DIR"), "/dist")`.
    /// With `APP_DEBUG` on, the panel reads the bundle's files from there while it exists, as
    /// `embed!` does, so that a watching build shows without a Rust rebuild.
    const DIST: &'static str;

    /// The framework's bare specifiers that a host's asset module imports, and the bundle's entry
    /// that the import map resolves each one to, beside Halogen's own (`@halogenhq/core`,
    /// `@halogenhq/core/registry`, `@inertiajs/core` and `@tiptap/core`).
    const SHARED_MODULES: &'static [(&'static str, &'static str)];

    /// The file extension of its components and pages, such as `js`.
    const EXTENSION: &'static str;

    /// The directory of its pages' sources, as its Vite manifest keys them, such as `src/pages`: the
    /// page `Halogen/Resources/Index` is the manifest's entry `src/pages/Resources/Index.js`, whose
    /// chunks the root view preloads when the panel opens on it, and prefetches otherwise.
    const PAGES: &'static str;

    /// Its generator stubs, by the contract's names: `component.field`, `component.column`,
    /// `component.entry`, `page.custom`, `extensions.vite.config` and `theme.css`.
    const STUBS: &'static [(&'static str, &'static str)];
}

// Erased of its type, so that the panel isn't generic over it.
#[derive(Debug, Clone, Copy)]
pub(crate) struct PanelRenderer {
    id: &'static str,
    name: &'static str,
    #[cfg(feature = "generators")]
    pub(crate) path: &'static str,
    #[cfg(feature = "generators")]
    pub(crate) package: &'static str,
    #[cfg(feature = "generators")]
    pub(crate) stylesheet: &'static str,
    #[cfg(feature = "generators")]
    pub(crate) extension: &'static str,
    #[cfg(feature = "generators")]
    stubs: &'static [(&'static str, &'static str)],
    assets: Embedded,
    pub(crate) ssr: Option<&'static [u8]>,
    pub(crate) screen: Option<&'static str>,
    shared_modules: &'static [(&'static str, &'static str)],
    chunks: fn(&str) -> PageChunks,
    pub(crate) routes: fn(&mut Router),
}

impl PanelRenderer {
    pub(crate) fn of<R: Renderer>() -> Self {
        Self {
            id: R::ID,
            name: short_name::<R>(),
            #[cfg(feature = "generators")]
            path: R::PATH,
            #[cfg(feature = "generators")]
            package: R::PACKAGE,
            #[cfg(feature = "generators")]
            stylesheet: R::STYLESHEET,
            #[cfg(feature = "generators")]
            extension: R::EXTENSION,
            #[cfg(feature = "generators")]
            stubs: R::STUBS,
            assets: R::ASSETS,
            ssr: R::SSR,
            screen: R::SCREEN,
            shared_modules: R::SHARED_MODULES,
            chunks: chunks::<R>,
            routes: crate::http::routes::assets::<R>,
        }
    }

    pub(crate) fn id(&self) -> &'static str {
        self.id
    }

    pub(crate) fn name(&self) -> &'static str {
        self.name
    }

    #[cfg(feature = "generators")]
    pub(crate) fn stub(&self, name: &str) -> Option<(String, &'static str)> {
        self.stubs().find(|(file, _)| file.starts_with(&format!("{name}.")))
    }

    #[cfg(feature = "generators")]
    pub(crate) fn stubs(&self) -> impl Iterator<Item = (String, &'static str)> {
        self.stubs.iter().map(|(name, stub)| {
            let file = if name.starts_with("component.") || name.starts_with("page.") {
                format!("{name}.{}.stub", self.extension)
            } else {
                format!("{name}.stub")
            };
            (file, *stub)
        })
    }

    pub(crate) fn namespace(&self) -> String {
        namespace(self.id)
    }

    pub(crate) fn assets(&self) -> Embedded {
        self.assets
    }

    pub(crate) fn url(&self, file: &str) -> String {
        laravel::url::vendor_asset(&self.namespace(), file)
    }

    pub(crate) fn hash(&self, file: &str) -> Option<String> {
        self.url(file).split_once("?id=").map(|(_, hash)| hash.to_owned())
    }

    // Without the `?id=` of `url`, as the entry's relative imports resolve, so that the browser fetches each once.
    pub(crate) fn chunks(&self, component: &str) -> PageChunks {
        let namespace = self.namespace();
        let urls = |files: Vec<String>| -> Vec<String> {
            files
                .into_iter()
                .map(|file| laravel::url::to(&format!("/vendor/{namespace}/{file}")))
                .collect()
        };
        let PageChunks { preloads, prefetches } = (self.chunks)(component);
        PageChunks {
            preloads: urls(preloads),
            prefetches: urls(prefetches),
        }
    }

    pub(crate) fn shared_modules(&self) -> impl Iterator<Item = (&'static str, &'static str)> {
        SHARED_MODULES.into_iter().chain(self.shared_modules.iter().copied())
    }

    pub(crate) fn problems(&self) -> Vec<String> {
        let (id, name) = (self.id, self.name);
        if !is_plain_name(id) {
            return vec![format!(
                "the renderer {name}'s ID `{id}` isn't a plain name, such as `fixture`, which its vendor namespace \
                 needs"
            )];
        }
        let mut problems = Vec::new();
        match self.assets.get(VERSION_FILE).map(bundle_version) {
            None | Some(Some(schema::VERSION)) => {}
            Some(Some(built)) => problems.push(format!(
                "the renderer `{id}` ({name}) was built for schema version {built}, but this Halogen's is version {}: \
                 update it to a release built for version {}",
                schema::VERSION,
                schema::VERSION,
            )),
            Some(None) => problems.push(format!(
                "the renderer `{id}` ({name})'s `{VERSION_FILE}` isn't `{{\"schema\": N}}`, the schema version that \
                 its build writes: rebuild it with the `@halogenhq/core` of this Halogen"
            )),
        }
        if self.screen.is_some_and(|document| !document.contains(SCREEN_WORDS)) {
            problems.push(format!(
                "the renderer `{id}` ({name})'s `SCREEN` has no `{SCREEN_WORDS}` for the panel's words: build it with one"
            ));
        }
        let missing: Vec<String> = BUNDLE
            .into_iter()
            .filter(|file| self.assets.get(file).is_none())
            .map(|file| format!("`{file}`"))
            .chain(
                self.shared_modules()
                    .filter(|(_, entry)| self.assets.get(entry).is_none())
                    .map(|(specifier, entry)| format!("`{entry}`, the entry of `{specifier}`")),
            )
            .collect();
        if !missing.is_empty() {
            problems.push(format!(
                "the renderer `{id}` ({name})'s bundle has no {}: build it, and embed the directory that holds it",
                missing.join(", "),
            ));
        }
        problems
    }
}

#[derive(Deserialize)]
struct BundleVersion {
    schema: u32,
}

fn bundle_version(file: &[u8]) -> Option<u32> {
    serde_json::from_slice::<BundleVersion>(file)
        .ok()
        .map(|version| version.schema)
}

pub(crate) fn namespace(id: &str) -> String {
    format!("halogen-{id}")
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Chunk {
    pub(crate) file: String,
    #[serde(default)]
    pub(crate) imports: Vec<String>,
    #[serde(default)]
    pub(crate) dynamic_imports: Vec<String>,
    #[serde(default)]
    pub(crate) is_entry: bool,
}

pub(crate) type Manifest = HashMap<String, Chunk>;

pub(crate) fn bundle_file<R: Renderer>(path: &str) -> Option<Cow<'static, [u8]>> {
    let plain = path
        .split('/')
        .all(|part| !part.is_empty() && !part.starts_with('.') && !part.contains(['\\', ':']));
    if !plain {
        return None;
    }
    let dist = Path::new(R::DIST);
    if laravel::config().app.debug && dist.is_dir() {
        return std::fs::read(dist.join(path)).ok().map(Cow::Owned);
    }
    R::ASSETS.get(path).map(Cow::Borrowed)
}

// An embedded bundle doesn't change while the application runs.
static MANIFESTS: LazyLock<Mutex<HashMap<&'static str, Arc<Manifest>>>> = LazyLock::new(Mutex::default);

// With `APP_DEBUG` on, the bundle is read from disk on each call, since a watching build rewrites it.
fn manifest<R: Renderer>() -> Option<Arc<Manifest>> {
    let read = || {
        let manifest = bundle_file::<R>("manifest.json")?;
        serde_json::from_slice::<Manifest>(&manifest).ok().map(Arc::new)
    };
    if laravel::config().app.debug {
        return read();
    }
    let mut manifests = MANIFESTS.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(manifest) = manifests.get(R::ID) {
        return Some(Arc::clone(manifest));
    }
    let manifest = read()?;
    manifests.insert(R::ID, Arc::clone(&manifest));
    Some(manifest)
}

pub(crate) fn page_entry(pages: &str, extension: &str, component: &str) -> Option<String> {
    let name = component.strip_prefix("Halogen/")?;
    Some(format!("{pages}/{name}.{extension}"))
}

#[derive(Debug, Default)]
pub(crate) struct PageChunks {
    // What the first page loads before it paints.
    pub(crate) preloads: Vec<String>,
    // What a visit to another of the panel's pages loads beyond them, which the browser fetches once it is idle.
    pub(crate) prefetches: Vec<String>,
}

// In the order of Vite's backend integration guide. The error page preloads none of its own, since its layout depends
// on whether the panel admits the user.
fn chunks<R: Renderer>(component: &str) -> PageChunks {
    let Some(manifest) = manifest::<R>() else {
        return PageChunks::default();
    };
    let page = |component: &str, files: &mut Vec<String>| {
        let chunk = page_entry(R::PAGES, R::EXTENSION, component).and_then(|key| manifest.get(&key));
        if let Some(chunk) = chunk.filter(|chunk| !files.contains(&chunk.file)) {
            files.push(chunk.file.clone());
            imported(&manifest, chunk, Imports::Static, files);
        }
    };
    let mut preloads = Vec::new();
    if let Some(entry) = manifest.values().find(|chunk| chunk.is_entry && chunk.file == ENTRY) {
        imported(&manifest, entry, Imports::Static, &mut preloads);
    }
    if component != PageComponent::Error.as_str() {
        page(component, &mut preloads);
    }
    let mut files = preloads.clone();
    for other in PageComponent::ALL.map(PageComponent::as_str) {
        if is_panel_page(other) {
            page(other, &mut files);
        }
    }
    let prefetches = files.split_off(preloads.len());
    PageChunks { preloads, prefetches }
}

// A visit opens one without loading the document again. The others are a guest's, an OAuth client's or a failure's. The
// screens' pages load on intent, as the assistant does, so that no other page fetches their code.
fn is_panel_page(component: &str) -> bool {
    component != PageComponent::Error.as_str()
        && !component.starts_with("Halogen/Auth/")
        && !component.starts_with("Halogen/OAuth/")
        && !component.starts_with("Halogen/Screens/")
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Imports {
    Static,
    All,
}

// An entry loads at its versioned URL, so it isn't one of them.
pub(crate) fn imported(manifest: &Manifest, chunk: &Chunk, imports: Imports, files: &mut Vec<String>) {
    let dynamic = match imports {
        Imports::Static => &[][..],
        Imports::All => &chunk.dynamic_imports[..],
    };
    for name in chunk.imports.iter().chain(dynamic) {
        let Some(imported_chunk) = manifest.get(name) else {
            continue;
        };
        if imported_chunk.is_entry || files.contains(&imported_chunk.file) {
            continue;
        }
        files.push(imported_chunk.file.clone());
        imported(manifest, imported_chunk, imports, files);
    }
}

pub(crate) fn unresolved<'a>(manifest: &'a Manifest, chunk: &'a Chunk) -> Option<&'a str> {
    let mut seen = Vec::new();
    let mut pending = VecDeque::from([chunk]);
    while let Some(next) = pending.pop_front() {
        for name in next.imports.iter().chain(&next.dynamic_imports) {
            if seen.contains(&name) {
                continue;
            }
            seen.push(name);
            match manifest.get(name) {
                None => return Some(name.as_str()),
                Some(imported_chunk) if !imported_chunk.is_entry => pending.push_back(imported_chunk),
                Some(_) => {}
            }
        }
    }
    None
}

#[cfg(test)]
#[path = "../tests/support/renderer/mod.rs"]
pub(crate) mod fixture;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::renderer::fixture::Fixture;

    struct Stale;

    impl Renderer for Stale {
        const ID: &'static str = "stale";
        const PATH: &'static str = "support::renderer::Stale";
        const PACKAGE: &'static str = Fixture::PACKAGE;
        const STYLESHEET: &'static str = Fixture::STYLESHEET;
        const ASSETS: Embedded = laravel::embed!("tests/support/renderer/stale");
        const DIST: &'static str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/support/renderer/stale");
        const SHARED_MODULES: &'static [(&'static str, &'static str)] = &[];
        const EXTENSION: &'static str = Fixture::EXTENSION;
        const PAGES: &'static str = Fixture::PAGES;
        const STUBS: &'static [(&'static str, &'static str)] = Fixture::STUBS;
    }

    struct Unversioned;

    impl Renderer for Unversioned {
        const ID: &'static str = "unversioned";
        const PATH: &'static str = "support::renderer::Unversioned";
        const PACKAGE: &'static str = Fixture::PACKAGE;
        const STYLESHEET: &'static str = Fixture::STYLESHEET;
        const ASSETS: Embedded = laravel::embed!("tests/support/renderer/unversioned");
        const DIST: &'static str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/support/renderer/unversioned");
        const SHARED_MODULES: &'static [(&'static str, &'static str)] = &[];
        const EXTENSION: &'static str = Fixture::EXTENSION;
        const PAGES: &'static str = Fixture::PAGES;
        const STUBS: &'static [(&'static str, &'static str)] = Fixture::STUBS;
    }

    #[test]
    fn a_bundle_declares_its_schema_version_in_its_version_file() {
        assert_eq!(bundle_version(br#"{"schema": 1}"#), Some(1));
        assert_eq!(bundle_version(br#"{"schema": "1"}"#), None);
        assert_eq!(bundle_version(b"1"), None);
        assert_eq!(PanelRenderer::of::<Fixture>().problems(), Vec::<String>::new());
    }

    #[test]
    fn a_bundle_of_another_schema_version_fails_naming_both_versions() {
        let problems = PanelRenderer::of::<Stale>().problems();
        assert_eq!(
            problems[0],
            format!(
                "the renderer `stale` (Stale) was built for schema version 0, but this Halogen's is version {}: update \
                 it to a release built for version {}",
                schema::VERSION,
                schema::VERSION,
            )
        );
        assert!(problems[1].contains("bundle has no `app.js`"), "{problems:?}");
        assert!(!problems[1].contains("`version.json`"), "{problems:?}");
    }

    #[test]
    fn a_version_file_that_names_no_version_fails() {
        let problems = PanelRenderer::of::<Unversioned>().problems();
        assert!(
            problems[0].contains("the renderer `unversioned` (Unversioned)'s `version.json` isn't `{\"schema\": N}`"),
            "{problems:?}"
        );
    }
}
