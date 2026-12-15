//! The frontend that draws a panel's pages from its schema (D57): a crate that embeds a renderer's
//! built bundle and implements [`Renderer`], which the panel chooses with
//! [`Panel::renderer`](crate::Panel::renderer). Halogen serves the bundle under the renderer's
//! namespace, links its files from the root view with a preload of the first page's chunks from its
//! Vite manifest, and resolves the import map's specifiers to its entries; its boot checks that the
//! bundle holds every file of the contract and was built for this Halogen's schema version.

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

/// The script that boots the panel, the entry of the bundle's Vite manifest whose file it is.
pub(crate) const ENTRY: &str = "app.js";

/// The file of the bundle that declares the schema version it renders, `{"schema": 1}`, which its
/// build writes from `@halogenhq/core`'s `VERSION`.
pub(crate) const VERSION_FILE: &str = "version.json";

/// The files that every renderer's bundle builds, by these names: the script that boots the panel,
/// its stylesheet, the fonts' stylesheet, Vite's manifest of every chunk and the schema version.
pub(crate) const BUNDLE: [&str; 5] = [ENTRY, "app.css", "fonts.css", "manifest.json", VERSION_FILE];

/// The names of the stubs that every renderer has, which the generators write from.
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
    const ASSETS: Embedded;

    /// The directory that [`ASSETS`](Self::ASSETS) embeds, `concat!(env!("CARGO_MANIFEST_DIR"), "/dist")`.
    /// With `APP_DEBUG` on, the panel reads the bundle's files from there while it exists, as
    /// `embed!` does, so that a watching build shows without a Rust rebuild.
    const DIST: &'static str;

    /// The framework's bare specifiers that a host's asset module imports, and the bundle's entry
    /// that the import map resolves each one to, beside Halogen's own (`@halogenhq/core`,
    /// `@halogenhq/core/registry` and `@inertiajs/core`).
    const SHARED_MODULES: &'static [(&'static str, &'static str)];

    /// The file extension of its components and pages, such as `js`.
    const EXTENSION: &'static str;

    /// The directory of its pages' sources, as its Vite manifest keys them, such as `src/pages`: the
    /// page `Halogen/Resources/Index` is the manifest's entry `src/pages/Resources/Index.js`, whose
    /// chunks the root view preloads with the first page.
    const PAGES: &'static str;

    /// Its generator stubs, by the contract's names: `component.field`, `component.column`,
    /// `component.entry`, `page.custom`, `extensions.vite.config` and `theme.css`.
    const STUBS: &'static [(&'static str, &'static str)];
}

/// The renderer that a panel chose, erased of its type, so that the panel isn't generic over it.
#[derive(Debug, Clone, Copy)]
pub(crate) struct PanelRenderer {
    id: &'static str,
    /// The type's name, which the boot's problems name it by.
    name: &'static str,
    /// The path that the host's code names it by, which `halogen:install` writes.
    #[cfg(feature = "generators")]
    pub(crate) path: &'static str,
    /// Its npm package, which `make:halogen-theme` installs.
    #[cfg(feature = "generators")]
    pub(crate) package: &'static str,
    /// Its stylesheet, which `make:halogen-theme` imports.
    #[cfg(feature = "generators")]
    pub(crate) stylesheet: &'static str,
    /// The file extension of its components, which the generators write them in.
    #[cfg(feature = "generators")]
    pub(crate) extension: &'static str,
    #[cfg(feature = "generators")]
    stubs: &'static [(&'static str, &'static str)],
    assets: Embedded,
    shared_modules: &'static [(&'static str, &'static str)],
    /// The files of the bundle that the first page of a component loads before it paints.
    preloads: fn(&str) -> Vec<String>,
    /// Registers the route of the renderer's bundle.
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
            shared_modules: R::SHARED_MODULES,
            preloads: preloads::<R>,
            routes: crate::http::routes::assets::<R>,
        }
    }

    /// The renderer's ID, such as `fixture`.
    pub(crate) fn id(&self) -> &'static str {
        self.id
    }

    /// The renderer's type name, such as `Fixture`.
    pub(crate) fn name(&self) -> &'static str {
        self.name
    }

    /// The renderer's stub of the contract's `name`, such as `component.field`, by the name of the
    /// file that `halogen:stubs` publishes it as.
    #[cfg(feature = "generators")]
    pub(crate) fn stub(&self, name: &str) -> Option<(String, &'static str)> {
        self.stubs().find(|(file, _)| file.starts_with(&format!("{name}.")))
    }

    /// Every stub of the renderer, by the name of its published file: `{name}.{extension}.stub` for a
    /// component or a page, such as `component.field.js.stub`, and `{name}.stub` for the others.
    #[cfg(feature = "generators")]
    pub(crate) fn stubs(&self) -> impl Iterator<Item = (String, &'static str)> {
        self.stubs.iter().map(|(name, stub)| {
            let file = match name.starts_with("component.") || name.starts_with("page.") {
                true => format!("{name}.{}.stub", self.extension),
                false => format!("{name}.stub"),
            };
            (file, *stub)
        })
    }

    /// The namespace of the renderer's bundle, `halogen-{id}`, under `/vendor/`.
    pub(crate) fn namespace(&self) -> String {
        namespace(self.id)
    }

    pub(crate) fn assets(&self) -> Embedded {
        self.assets
    }

    /// The URL of the bundle's `file`, with its content hash as `?id=`.
    pub(crate) fn url(&self, file: &str) -> String {
        laravel::url::vendor_asset(&self.namespace(), file)
    }

    /// The content hash of the bundle's `file`, which its URL carries.
    pub(crate) fn hash(&self, file: &str) -> Option<String> {
        self.url(file).split_once("?id=").map(|(_, hash)| hash.to_owned())
    }

    /// The URLs of the chunks that the first page of `component` loads before it paints, which the
    /// root view preloads: those of the bundle's entry, then the page's own and those it imports. Each
    /// is the URL that the entry's relative import resolves to, without the `?id=` of
    /// [`url`](Self::url), so that the browser fetches it once.
    pub(crate) fn preloads(&self, component: &str) -> Vec<String> {
        let namespace = self.namespace();
        (self.preloads)(component)
            .into_iter()
            .map(|file| laravel::url::to(&format!("/vendor/{namespace}/{file}")))
            .collect()
    }

    /// The import map's specifiers and the bundle's entry of each: Halogen's, then the renderer's.
    pub(crate) fn shared_modules(&self) -> impl Iterator<Item = (&'static str, &'static str)> {
        SHARED_MODULES.into_iter().chain(self.shared_modules.iter().copied())
    }

    /// What keeps the renderer from serving the panel: an ID that isn't a plain name, a bundle built
    /// for another schema version, or whose `version.json` doesn't say, and a file of the contract or
    /// a shared module's entry that its bundle lacks.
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

/// The schema version that a bundle's `version.json` declares.
#[derive(Deserialize)]
struct BundleVersion {
    schema: u32,
}

/// The schema version in `file`, a bundle's `version.json`, or none when it isn't `{"schema": N}`.
fn bundle_version(file: &[u8]) -> Option<u32> {
    serde_json::from_slice::<BundleVersion>(file)
        .ok()
        .map(|version| version.schema)
}

/// The vendor namespace of the renderer `id`'s bundle.
pub(crate) fn namespace(id: &str) -> String {
    format!("halogen-{id}")
}

/// A chunk of a Vite manifest, with what Vite's backend integration guide reads of it: its file,
/// whether it is an entry, and the chunks that it imports, statically and with `import()`.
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

/// A Vite manifest, by the key of each chunk: an entry's source path, such as
/// `src/pages/Resources/Index.js`, or `_` and a shared chunk's file name.
pub(crate) type Manifest = HashMap<String, Chunk>;

/// The file at `path` of the renderer `R`'s bundle, if `path` is a plain path to one: from
/// [`Renderer::DIST`] with `APP_DEBUG` on while the directory exists, as `embed!` reads it, or else
/// the embedded file.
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

/// The renderers' manifests, by renderer ID, each read once: an embedded bundle doesn't change while
/// the application runs.
static MANIFESTS: LazyLock<Mutex<HashMap<&'static str, Arc<Manifest>>>> = LazyLock::new(Mutex::default);

/// The renderer `R`'s manifest, if its bundle has one that parses. With `APP_DEBUG` on, the bundle
/// is read from disk on each call, since a watching build rewrites it.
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

/// The manifest's key of the page `component` of a renderer whose pages are in `pages` with the
/// file extension `extension`, as `src/pages/Resources/Index.{extension}` for `Halogen/Resources/Index`.
pub(crate) fn page_entry(pages: &str, extension: &str, component: &str) -> Option<String> {
    let name = component.strip_prefix("Halogen/")?;
    Some(format!("{pages}/{name}.{extension}"))
}

/// The files of the renderer `R`'s bundle that the first page of `component` loads before it paints,
/// in the order that Vite's backend integration guide preloads them: the chunks that the entry
/// imports, then for one of Halogen's pages, the page's chunk and the chunks it imports, each once.
/// The error page adds none, since its layout depends on whether the panel admits the user, and
/// neither does a host's page, whose chunks its own build holds.
fn preloads<R: Renderer>(component: &str) -> Vec<String> {
    let Some(manifest) = manifest::<R>() else {
        return Vec::new();
    };
    let mut files = Vec::new();
    if let Some(entry) = manifest.values().find(|chunk| chunk.is_entry && chunk.file == ENTRY) {
        imported(&manifest, entry, Imports::Static, &mut files);
    }
    let page = page_entry(R::PAGES, R::EXTENSION, component)
        .filter(|_| component != PageComponent::Error.as_str())
        .and_then(|key| manifest.get(&key));
    if let Some(page) = page.filter(|page| !files.contains(&page.file)) {
        files.push(page.file.clone());
        imported(&manifest, page, Imports::Static, &mut files);
    }
    files
}

/// Which of a chunk's imports [`imported`] follows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Imports {
    /// Its static imports, which load before it runs and which a page preloads.
    Static,
    /// Its static imports and those it loads with `import()`.
    All,
}

/// Adds the file of each chunk that `chunk` imports, directly or through another chunk, to `files`,
/// each once. An entry, the script's or a shared module's, loads at its versioned URL, so it isn't
/// one of them.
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

/// The first key that `chunk` imports, statically or with `import()`, directly or through a chunk
/// that [`imported`] follows, and that `manifest` has no chunk of.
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

    /// The fixture, whose bundle is a `version.json` of schema version 0 alone.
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

    /// The fixture, whose bundle is a `version.json` that names no version alone.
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
