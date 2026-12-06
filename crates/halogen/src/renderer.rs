//! The frontend that draws a panel's pages from its schema (D57): a crate that embeds a renderer's
//! built bundle and implements [`Renderer`], which the panel chooses with
//! [`Panel::renderer`](crate::Panel::renderer). Halogen serves the bundle under the renderer's
//! namespace, links its files from the root view, and resolves the import map's specifiers to its
//! entries; its boot checks that the bundle holds every file of the contract.

use laravel::embed::Embedded;
use laravel::routing::Router;

use crate::boot::short_name;
use crate::plugin::{SHARED_MODULES, is_plain_name};
use crate::schema;

/// The files that every renderer's bundle builds, by these names: the script that boots the panel,
/// its stylesheet, the fonts' stylesheet and Vite's manifest of every chunk.
pub(crate) const BUNDLE: [&str; 4] = ["app.js", "app.css", "fonts.css", "manifest.json"];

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
///     const SCHEMA: u32 = halogen::schema::VERSION;
///     const ASSETS: Embedded = laravel::embed!("dist");
///     const DIST: &'static str = concat!(env!("CARGO_MANIFEST_DIR"), "/dist");
///     const SHARED_MODULES: &'static [(&'static str, &'static str)] = &[("fixture", "runtime/fixture.js")];
///     const EXTENSION: &'static str = "js";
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

    /// The schema version that its bundle renders: [`schema::VERSION`] as its crate compiled it.
    const SCHEMA: u32;

    /// Its built bundle, which `laravel::embed!` embeds: `app.js`, `app.css`, `fonts.css`, Vite's
    /// `manifest.json`, and an entry for each shared module, Halogen's and its own.
    const ASSETS: Embedded;

    /// The directory that [`ASSETS`](Self::ASSETS) embeds, `concat!(env!("CARGO_MANIFEST_DIR"), "/dist")`.
    /// With `APP_DEBUG` on, the panel reads the bundle's files from there while it exists, as
    /// `embed!` does, so that a watching build shows without a Rust rebuild.
    const DIST: &'static str;

    /// The framework's bare specifiers that a host's asset module imports, and the bundle's entry
    /// that the import map resolves each one to, beside Halogen's own (`@halogenhq/core`,
    /// `@halogenhq/core/registry` and `@inertiajs/core`).
    const SHARED_MODULES: &'static [(&'static str, &'static str)];

    /// The file extension of its components, such as `js`.
    const EXTENSION: &'static str;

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
    schema: u32,
    assets: Embedded,
    shared_modules: &'static [(&'static str, &'static str)],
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
            schema: R::SCHEMA,
            assets: R::ASSETS,
            shared_modules: R::SHARED_MODULES,
            routes: crate::routes::assets::<R>,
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

    /// The import map's specifiers and the bundle's entry of each: Halogen's, then the renderer's.
    pub(crate) fn shared_modules(&self) -> impl Iterator<Item = (&'static str, &'static str)> {
        SHARED_MODULES.into_iter().chain(self.shared_modules.iter().copied())
    }

    /// What keeps the renderer from serving the panel: an ID that isn't a plain name, another schema
    /// version, and a file of the contract or a shared module's entry that its bundle lacks.
    pub(crate) fn problems(&self) -> Vec<String> {
        let (id, name) = (self.id, self.name);
        if !is_plain_name(id) {
            return vec![format!(
                "the renderer {name}'s ID `{id}` isn't a plain name, such as `fixture`, which its vendor namespace \
                 needs"
            )];
        }
        let mut problems = Vec::new();
        if self.schema != schema::VERSION {
            problems.push(format!(
                "the renderer `{id}` ({name}) was built for schema version {}, but this Halogen's is version {}: \
                 update it to a release built for version {}",
                self.schema,
                schema::VERSION,
                schema::VERSION,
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

/// The vendor namespace of the renderer `id`'s bundle.
pub(crate) fn namespace(id: &str) -> String {
    format!("halogen-{id}")
}

#[cfg(test)]
#[path = "../tests/support/renderer/mod.rs"]
pub(crate) mod fixture;
