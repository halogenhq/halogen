//! Plugins (D32): a type that adds resources, pages, navigation items, render hooks and asset
//! modules to a panel, checked at boot.
//!
//! ```ignore
//! #[derive(Clone, laravel::config::Section)]
//! pub struct RedirectsConfig {
//!     #[env("REDIRECTS_STATUS", default = 301)]
//!     pub status: u16,
//! }
//!
//! #[derive(Default)]
//! pub struct Redirects;
//!
//! impl Plugin<User> for Redirects {
//!     const ID: &'static str = "redirects";
//!     const SCHEMA: u32 = halogen::schema::VERSION;
//!     type Config = RedirectsConfig;
//!
//!     fn register(&self, panel: Panel<User>, config: &RedirectsConfig) -> Panel<User> {
//!         panel
//!             .resource::<RedirectResource>()
//!             .render_hook::<RedirectsNotice>(RenderHook::SidebarNavEnd, RedirectsNoticeProps { status: config.status })
//!             .asset_module(AssetModule::embedded("redirects", laravel::embed!("dist"), "redirects.js").components(["RedirectsNotice"]))
//!     }
//! }
//!
//! Panel::new(AdminPolicy::view_panel).plugin::<Redirects>()
//! ```
//!
//! The panel registers its plugins as it registers itself, once the application's configuration is
//! final, so that each one receives its section. Its boot then fails, naming the plugin, when the
//! plugin was built for another schema version, when two plugins share an ID, when one of its slugs
//! is another resource's or page's, and when it renders a component that none of its asset modules
//! lists. [`assert_plugin_conforms`](crate::testing::assert_plugin_conforms) runs the same checks in
//! a test.

use std::borrow::Cow;
use std::collections::VecDeque;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::{Arc, OnceLock};

use laravel::config::Config;
use laravel::config::app::App;
use laravel::embed::Embedded;
use laravel::view::Html;
use serde_json::{Value, json};

use crate::Panel;
use crate::boot::short_name;
use crate::branding::attribute;

/// A plugin of panels whose users are `U`: what it adds to a panel, under its own ID. The panel
/// builds it with `Default` as it adds it, with `.plugin::<Redirects>()`, and configures it through
/// its config section rather than through fields set in code.
///
/// `Config` is the plugin's config section, a struct that derives `laravel::config::Section`. A
/// plugin in the application's crate has its section discovered with the application's; a plugin
/// crate discovers its own from its service provider's `config`, which the host adds, with
/// `config.discover(env!("CARGO_CRATE_NAME"), env)`. A panel whose plugin's section isn't set fails
/// to boot.
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't a plugin of panels whose users are `{U}`",
    label = "no `impl halogen::Plugin<{U}>` for this type"
)]
pub trait Plugin<U>: Send + Sync + 'static {
    /// The plugin's ID, unique among the panel's plugins, such as `redirects`.
    const ID: &'static str;

    /// The plugin's config section, which [`register`](Self::register) receives.
    type Config: Default + Send + Sync + 'static;

    /// The version of the schema that the plugin was built for: [`schema::VERSION`](crate::schema::VERSION)
    /// as the plugin's crate compiled it.
    const SCHEMA: u32;

    /// Adds the plugin's resources, pages, navigation items, render hooks and asset modules to
    /// `panel`, with the panel's own builder methods.
    fn register(&self, panel: Panel<U>, config: &Self::Config) -> Panel<U>;
}

/// The host's ES module that registers components and pages with the panel (see
/// [`Panel::asset_module`]), with the manifest of what it registers: the names that it passes
/// `registerHalogenComponent` and `registerHalogenPage`. A plugin's boot checks that one of its
/// modules lists each component and page that it renders.
///
/// The page loads the module at a URL that carries its version as `?id=`: a hash of its contents and
/// of every file that it imports by a relative path, such as `./chunk.js`, and that those import in
/// turn. The page's import map loads each of those files at its own content hash, and the version is
/// part of the panel's Inertia version, so that a deploy that changes the module or any file it
/// imports reloads the pages that the browsers have open, as one that changes Halogen's own bundle
/// does, and never runs a stale file.
#[derive(Debug, Clone)]
pub struct AssetModule {
    pub(crate) source: Source,
    pub(crate) components: Vec<&'static str>,
    pub(crate) pages: Vec<&'static str>,
    /// The files of the module and of what it imports, once read.
    graph: Arc<OnceLock<Vec<ModuleFile>>>,
}

/// A file that an asset module is made of: its path in the directory that holds the module, and its
/// content hash.
#[derive(Debug, Clone, PartialEq)]
struct ModuleFile {
    path: String,
    hash: String,
}

/// An asset module as the page loads it.
pub(crate) struct Versioned {
    /// The module's URL, with its version as `?id=`.
    pub(crate) url: String,
    /// The hash of the module's files, or none when its file can't be read.
    pub(crate) version: Option<String>,
    /// The import map's entries that load each file the module imports at its content hash: the
    /// file's URL, and the URL with the hash.
    pub(crate) imports: Vec<(String, String)>,
}

/// Where an asset module's file is.
#[derive(Debug, Clone)]
pub(crate) enum Source {
    /// A file of the application's `public` directory, at its URL path.
    Public { url: Cow<'static, str> },
    /// A file of a plugin's bundle, which the panel serves at `/vendor/{namespace}/{path}`.
    Embedded {
        namespace: &'static str,
        files: Embedded,
        path: &'static str,
    },
}

impl AssetModule {
    /// The module at `url`, a file of the application's `public` directory such as
    /// `/build/halogen-extensions.js`, with an empty manifest. The panel reads the file and those it
    /// imports for their content hashes, once, or with `APP_DEBUG` on each request, and fails to boot
    /// when there is none.
    pub fn new(url: impl Into<Cow<'static, str>>) -> Self {
        Self::of(Source::Public { url: url.into() })
    }

    /// The module at `path` of `files`, the bundle that a plugin embeds with `laravel::embed!`, with
    /// an empty manifest. The panel serves the bundle's files at `/vendor/{namespace}/{path}`, as a
    /// package's assets, so the module imports its chunks by relative paths, and the content hash
    /// comes with the embedded file:
    ///
    /// ```ignore
    /// AssetModule::embedded("redirects", laravel::embed!("dist"), "redirects.js").components(["RedirectsNotice"])
    /// ```
    ///
    /// The panel fails to boot when `namespace` isn't a plain name, such as `redirects`, or is
    /// Halogen's own `halogen`, and when `files` has no `path`.
    pub fn embedded(namespace: &'static str, files: Embedded, path: &'static str) -> Self {
        Self::of(Source::Embedded { namespace, files, path })
    }

    fn of(source: Source) -> Self {
        Self {
            source,
            components: Vec::new(),
            pages: Vec::new(),
            graph: Arc::default(),
        }
    }

    /// Lists the components that the module registers with `registerHalogenComponent`: those of
    /// custom fields, columns and entries, and of render hooks.
    pub fn components(mut self, names: impl IntoIterator<Item = &'static str>) -> Self {
        self.components.extend(names);
        self
    }

    /// Lists the page components that the module registers with `registerHalogenPage`, those of
    /// [`CustomPage`](crate::custom::CustomPage)s.
    pub fn pages(mut self, names: impl IntoIterator<Item = &'static str>) -> Self {
        self.pages.extend(names);
        self
    }

    /// What keeps the module from loading, which the panel's builder notes: a URL that isn't a path
    /// of the public directory, or an embedded bundle that the panel can't serve.
    pub(crate) fn problems(&self) -> Vec<String> {
        match &self.source {
            Source::Public { url, .. }
                if !url.starts_with('/') || url.starts_with("//") || url.contains(['?', '#']) =>
            {
                vec![format!(
                    "the asset module `{url}` isn't a path of the public directory, such as `/build/extensions.js`, \
                     whose file the panel hashes: serve it from there, or embed it with `AssetModule::embedded`"
                )]
            }
            Source::Embedded { namespace, .. } if !is_plain_name(namespace) || *namespace == "halogen" => {
                vec![format!(
                    "the embedded asset module's namespace `{namespace}` isn't a plain name of its own, such as \
                     `redirects`: name it after the plugin"
                )]
            }
            Source::Embedded { namespace, files, path } if files.get(path).is_none() => vec![format!(
                "the embedded asset module `{namespace}/{path}` isn't in its bundle: embed the directory that holds it"
            )],
            _ => Vec::new(),
        }
    }

    /// The problem of a module of the public directory whose file `app`'s public directory doesn't
    /// have, which the boot reports.
    pub(crate) fn file_problem(&self, app: &App) -> Option<String> {
        let Source::Public { url, .. } = &self.source else {
            return None;
        };
        let path = app.public_path(url.trim_start_matches('/'));
        (!path.is_file()).then(|| {
            format!(
                "the asset module `{url}` isn't in the public directory, at `{}`: build it before the server starts",
                path.display(),
            )
        })
    }

    /// The module as the page loads it. The files of a module of the public directory are read once,
    /// unless the application runs in debug mode.
    pub(crate) fn versioned(&self) -> Versioned {
        let graph = match self.source {
            Source::Public { .. } if laravel::config().app.debug => self.read_graph(),
            _ => self.graph.get_or_init(|| self.read_graph()).clone(),
        };
        let version = (!graph.is_empty()).then(|| {
            let hashes: Vec<&str> = graph.iter().map(|file| file.hash.as_str()).collect();
            content_hash(hashes.join(",").as_bytes())
        });
        let imports = graph.iter().skip(1);
        match &self.source {
            Source::Embedded { namespace, path, .. } => Versioned {
                // The vendor route serves a file as immutable at its own hash only.
                url: laravel::url::vendor_asset(namespace, path),
                version,
                imports: imports
                    .map(|file| {
                        let url = laravel::url::vendor_asset(namespace, &file.path);
                        (
                            url.split_once('?').map_or(url.as_str(), |(url, _)| url).to_owned(),
                            url.clone(),
                        )
                    })
                    .collect(),
            },
            Source::Public { url } => Versioned {
                url: match &version {
                    Some(version) => format!("{url}?id={version}"),
                    None => url.to_string(),
                },
                version,
                imports: imports
                    .map(|file| (format!("/{}", file.path), format!("/{}?id={}", file.path, file.hash)))
                    .collect(),
            },
        }
    }

    fn read_graph(&self) -> Vec<ModuleFile> {
        match &self.source {
            Source::Public { url } => {
                let config = laravel::config();
                module_graph(url.trim_start_matches('/'), |path| {
                    std::fs::read(config.app.public_path(path)).ok()
                })
            }
            Source::Embedded { files, path, .. } => module_graph(path, |path| files.get(path).map(<[u8]>::to_vec)),
        }
    }
}

/// The files of the module at `entry`, a path that `read` reads, and of every file that it imports by
/// a relative specifier, and those import in turn, each once, the module's first. None when the
/// module can't be read; a file it imports that can't be read is left out.
fn module_graph(entry: &str, read: impl Fn(&str) -> Option<Vec<u8>>) -> Vec<ModuleFile> {
    let mut files: Vec<ModuleFile> = Vec::new();
    let mut queue = VecDeque::from([entry.to_owned()]);
    while let Some(path) = queue.pop_front() {
        if files.iter().any(|file| file.path == path) {
            continue;
        }
        let Some(contents) = read(&path) else {
            continue;
        };
        let code = String::from_utf8_lossy(&contents);
        queue.extend(
            relative_imports(&code)
                .into_iter()
                .filter_map(|specifier| resolve(&path, specifier)),
        );
        files.push(ModuleFile {
            hash: content_hash(&contents),
            path,
        });
    }
    files
}

/// The relative specifiers, such as `./chunk.js`, that the JavaScript `code` imports or exports
/// from, or loads with `import()`: the string literals that start with `./` or `../` after `from`,
/// `import` or `import(`, outside comments.
fn relative_imports(code: &str) -> Vec<&str> {
    let bytes = code.as_bytes();
    let mut found = Vec::new();
    let mut at = 0;
    while at < bytes.len() {
        match bytes[at] {
            b'/' if bytes.get(at + 1) == Some(&b'/') => {
                at = code[at..].find('\n').map_or(bytes.len(), |end| at + end);
            }
            b'/' if bytes.get(at + 1) == Some(&b'*') => {
                at = code[at + 2..].find("*/").map_or(bytes.len(), |end| at + end + 4);
            }
            quote @ (b'\'' | b'"' | b'`') => {
                let mut end = at + 1;
                while end < bytes.len() && bytes[end] != quote {
                    end += if bytes[end] == b'\\' { 2 } else { 1 };
                }
                let literal = &code[at + 1..end.min(bytes.len())];
                if (literal.starts_with("./") || literal.starts_with("../"))
                    && !literal.contains("${")
                    && follows_import(&code[..at])
                {
                    found.push(literal);
                }
                at = end + 1;
            }
            _ => at += 1,
        }
    }
    found
}

/// Whether `code` ends with the keyword `from` or `import`, or with `import(`.
fn follows_import(code: &str) -> bool {
    let code = code.trim_end();
    let code = code.strip_suffix('(').map_or(code, str::trim_end);
    ["from", "import"].into_iter().any(|keyword| {
        code.strip_suffix(keyword)
            .is_some_and(|before| !before.ends_with(|char: char| char.is_alphanumeric() || "_$.".contains(char)))
    })
}

/// The path that the relative `specifier` names from the file at `path`, or none when it leaves the
/// directory that holds the module.
fn resolve(path: &str, specifier: &str) -> Option<String> {
    let specifier = specifier.split(['?', '#']).next().unwrap_or_default();
    let mut segments: Vec<&str> = path.split('/').collect();
    segments.pop();
    for segment in specifier.split('/') {
        match segment {
            "" | "." => {}
            ".." => {
                segments.pop()?;
            }
            segment => segments.push(segment),
        }
    }
    Some(segments.join("/"))
}

/// Whether `name` is a plain name, such as `redirects`, which an asset namespace must be.
fn is_plain_name(name: &str) -> bool {
    !name.is_empty()
        && !name.starts_with('.')
        && name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"-_.".contains(&byte))
}

/// A hash of `contents`, in hex.
pub(crate) fn content_hash(contents: &[u8]) -> String {
    let mut hasher = DefaultHasher::new();
    contents.hash(&mut hasher);
    format!("{:016x}", hasher.finish())
}

impl From<&'static str> for AssetModule {
    fn from(url: &'static str) -> Self {
        Self::new(url)
    }
}

/// A plugin that [`Panel::plugin`] added, erased of its type.
pub(crate) trait AnyPlugin<U>: Send + Sync {
    /// Registers the plugin with `panel`, with its section of `config`, or its default section
    /// without one, as in a test.
    fn register(&self, panel: Panel<U>, config: Option<&Config>) -> Panel<U>;
}

pub(crate) struct Registered<P>(pub(crate) P);

impl<U, P: Plugin<U>> AnyPlugin<U> for Registered<P> {
    fn register(&self, mut panel: Panel<U>, config: Option<&Config>) -> Panel<U> {
        let name = short_name::<P>();
        if !panel.checks.start_plugin(P::ID, name, P::SCHEMA) {
            return panel;
        }
        let default;
        let section = match config {
            None => {
                default = P::Config::default();
                &default
            }
            Some(config) => match config.get::<P::Config>() {
                Some(section) => section,
                None => {
                    panel.checks.problem(format!(
                        "its config section `{}` isn't set: derive `laravel::config::Section` for it, and discover \
                         it from the plugin crate's service provider",
                        short_name::<P::Config>(),
                    ));
                    panel.checks.end_plugin();
                    return panel;
                }
            },
        };
        panel = self.0.register(panel, section);
        panel.checks.end_plugin();
        panel
    }
}

impl<U> Panel<U> {
    /// The panel with its plugins registered, in the order they were added, with their sections of
    /// `config`, or their default sections without one. A plugin may add another, which registers
    /// after it.
    pub(crate) fn with_plugins(&self, config: Option<&Config>) -> Self {
        let mut panel = self.clone();
        loop {
            let plugins = std::mem::take(&mut panel.plugins);
            if plugins.is_empty() {
                return panel;
            }
            for plugin in plugins {
                panel = plugin.register(panel, config);
            }
        }
    }
}

/// The bare specifiers that a host's asset module imports, and the panel's own module of each in
/// `dist`, which an import map resolves them to, so that the host's components share the panel's
/// module instances: one React, one Inertia router and one registry. UI SDK isn't among them: a
/// host composes the primitives that `@halogenhq/react` exports, which run on the panel's one copy
/// of UI SDK's core, as UI SDK requires, and keep the host on Halogen's API rather than on a beta's.
const SHARED_MODULES: [(&str, &str); 6] = [
    ("react", "runtime/react.js"),
    ("react/jsx-runtime", "runtime/react-jsx-runtime.js"),
    ("react-dom", "runtime/react-dom.js"),
    ("@inertiajs/react", "runtime/inertia-react.js"),
    ("@halogenhq/react", "runtime/halogen.js"),
    ("@halogenhq/react/registry", "runtime/halogen-registry.js"),
];

/// What the first page's `<head>` adds before Halogen's script for a panel with asset `modules`:
/// the import map, which must precede every module script, of the [`SHARED_MODULES`] and of the
/// files that the modules import, each at its content hash, and a `modulepreload` of each module,
/// which the renderer imports before the first page of the panel's layout, at its versioned URL.
/// Nothing without modules.
pub(crate) fn head(modules: &[Versioned]) -> Html {
    if modules.is_empty() {
        return Html::raw("");
    }
    let shared = SHARED_MODULES
        .into_iter()
        .map(|(specifier, path)| (specifier.to_owned(), laravel::url::vendor_asset("halogen", path)));
    let imported = modules.iter().flat_map(|module| module.imports.iter().cloned());
    let imports: serde_json::Map<String, Value> = shared
        .chain(imported)
        .map(|(specifier, url)| (specifier, url.into()))
        .collect();
    // `<` would end the script early, and JSON reads `<` as `<`.
    let map = json!({ "imports": imports }).to_string().replace('<', "\\u003c");
    let nonce = laravel::view::csp_nonce()
        .map(|nonce| format!(r#" nonce="{}""#, attribute(&nonce)))
        .unwrap_or_default();
    let mut head = format!(r#"<script type="importmap"{nonce}>{map}</script>"#);
    for module in modules {
        head.push_str(&format!(
            r#"<link rel="modulepreload" href="{}"{nonce}>"#,
            attribute(&module.url)
        ));
    }
    Html::raw(head)
}

// The plugins of the tests add a custom page and a render hook.
#[cfg(all(test, feature = "custom-components"))]
mod tests {
    use std::marker::PhantomData;

    use laravel::auth::{Access, Authenticatable};
    use laravel::hash::PasswordHash;
    use serde::Serialize;

    use super::*;
    use crate::custom::CustomPage;
    use crate::render_hook::{HookComponent, RenderHook};
    use crate::{NavigationItem, any_user, schema};

    #[derive(Clone, Serialize)]
    struct User;

    impl Authenticatable for User {
        type Id = i64;

        fn auth_id(&self) -> i64 {
            1
        }

        fn auth_password(&self) -> Option<&PasswordHash> {
            None
        }

        fn remember_token(&self) -> Option<&str> {
            None
        }
    }

    struct ReportsPage;

    impl CustomPage for ReportsPage {
        type User = User;
        type Props = ();

        const COMPONENT: &'static str = "Reports";
        const SLUG: &'static str = "reports";
        const TITLE: &'static str = "Reports";

        async fn authorize(_user: &User) -> laravel::Result<Access> {
            Ok(Access::allow())
        }

        async fn props(_user: &User) -> laravel::Result<()> {
            Ok(())
        }
    }

    struct Notice;

    impl HookComponent for Notice {
        const COMPONENT: &'static str = "Notice";
        type Props = ();
    }

    /// A plugin that adds the custom page `ReportsPage` and a notice below the navigation, with a
    /// module that lists what its `Manifest` lists.
    #[derive(Default)]
    struct Reports<M = Full>(PhantomData<M>);

    /// What the module of a [`Reports`] lists.
    trait Manifest: Default + Send + Sync + 'static {
        const COMPONENTS: &'static [&'static str];
        const PAGES: &'static [&'static str];
    }

    /// The module lists what the plugin renders.
    #[derive(Default)]
    struct Full;

    impl Manifest for Full {
        const COMPONENTS: &'static [&'static str] = &["Notice"];
        const PAGES: &'static [&'static str] = &["Reports"];
    }

    /// The module leaves out the notice.
    #[derive(Default)]
    struct WithoutNotice;

    impl Manifest for WithoutNotice {
        const COMPONENTS: &'static [&'static str] = &[];
        const PAGES: &'static [&'static str] = &["Reports"];
    }

    /// The module leaves out the page.
    #[derive(Default)]
    struct WithoutPage;

    impl Manifest for WithoutPage {
        const COMPONENTS: &'static [&'static str] = &["Notice"];
        const PAGES: &'static [&'static str] = &[];
    }

    impl<M: Manifest> Plugin<User> for Reports<M> {
        const ID: &'static str = "reports";
        const SCHEMA: u32 = schema::VERSION;
        type Config = ();

        fn register(&self, panel: Panel<User>, _config: &()) -> Panel<User> {
            panel
                .custom_page::<ReportsPage>()
                .render_hook::<Notice>(RenderHook::SidebarNavEnd, ())
                .asset_module(
                    AssetModule::new("/build/reports.js")
                        .components(M::COMPONENTS.iter().copied())
                        .pages(M::PAGES.iter().copied()),
                )
        }
    }

    /// A plugin of the same ID as [`Reports`].
    #[derive(Default)]
    struct OtherReports;

    impl Plugin<User> for OtherReports {
        const ID: &'static str = "reports";
        const SCHEMA: u32 = schema::VERSION;
        type Config = ();

        fn register(&self, panel: Panel<User>, _config: &()) -> Panel<User> {
            panel
        }
    }

    /// A plugin built for the next schema version.
    #[derive(Default)]
    struct Stale;

    impl Plugin<User> for Stale {
        const ID: &'static str = "stale";
        const SCHEMA: u32 = schema::VERSION + 1;
        type Config = ();

        fn register(&self, panel: Panel<User>, _config: &()) -> Panel<User> {
            panel.custom_page::<ReportsPage>()
        }
    }

    fn boot_report(panel: Panel<User>) -> String {
        match panel.with_plugins(None).check() {
            Ok(()) => String::new(),
            Err(error) => error.to_string(),
        }
    }

    #[test]
    fn a_plugin_adds_to_the_panel_as_it_registers() {
        let panel = Panel::new(any_user::<User>).plugin::<Reports>();
        assert!(panel.pages.is_empty(), "the plugin registers with the panel");
        let panel = panel.with_plugins(None);
        assert_eq!(panel.pages.len(), 1);
        assert!(matches!(
            &panel.asset_modules[..],
            [AssetModule {
                source: Source::Public { url },
                ..
            }] if url == "/build/reports.js"
        ));
        assert_eq!(panel.render_hooks[0].component, "Notice");
        assert!(panel.check().is_ok());
    }

    #[test]
    fn a_plugin_for_another_schema_version_fails_the_boot() {
        let report = boot_report(Panel::new(any_user::<User>).plugin::<Stale>());
        assert!(
            report.contains(&format!(
                "the `stale` plugin (Stale) was built for schema version {}, but this Halogen's is version {}",
                schema::VERSION + 1,
                schema::VERSION,
            )),
            "{report}"
        );
    }

    #[test]
    fn two_plugins_of_one_id_fail_the_boot() {
        let report = boot_report(
            Panel::new(any_user::<User>)
                .plugin::<Reports>()
                .plugin::<OtherReports>(),
        );
        assert!(
            report.contains("the plugins Reports and OtherReports share the ID `reports`: give each its own"),
            "{report}"
        );
        let report = boot_report(Panel::new(any_user::<User>).plugin::<Reports>().plugin::<Reports>());
        assert!(
            report.contains("the `reports` plugin (Reports) is added twice"),
            "{report}"
        );
    }

    #[test]
    fn a_plugins_slug_that_the_panel_has_fails_the_boot() {
        let panel = Panel::new(any_user::<User>)
            .custom_page::<ReportsPage>()
            .plugin::<Reports>();
        let report = boot_report(panel);
        assert!(
            report.contains("ReportsPage and ReportsPage of the `reports` plugin share the slug `reports`"),
            "{report}"
        );
    }

    #[test]
    fn a_component_that_no_module_of_the_plugin_lists_fails_the_boot() {
        let report = boot_report(Panel::new(any_user::<User>).plugin::<Reports<WithoutNotice>>());
        assert!(
            report.contains(
                "the `reports` plugin's render hook `sidebarNavEnd` renders the component `Notice`, which none \
                 of the plugin's asset modules lists"
            ),
            "{report}"
        );
        assert!(!report.contains("`Reports`"), "{report}");

        let report = boot_report(Panel::new(any_user::<User>).plugin::<Reports<WithoutPage>>());
        assert!(
            report.contains("the `reports` plugin's ReportsPage renders the component `Reports`"),
            "{report}"
        );
        assert!(
            report.contains("AssetModule::new(url).pages([\"Reports\"])"),
            "{report}"
        );
    }

    #[test]
    fn the_problems_of_what_a_plugin_adds_name_it() {
        #[derive(Default)]
        struct Unlinked;
        impl Plugin<User> for Unlinked {
            const ID: &'static str = "unlinked";
            const SCHEMA: u32 = schema::VERSION;
            type Config = ();

            fn register(&self, panel: Panel<User>, _config: &()) -> Panel<User> {
                panel.navigation_item(NavigationItem::new("Nowhere"))
            }
        }
        let report = boot_report(Panel::new(any_user::<User>).plugin::<Unlinked>());
        assert!(
            report.contains("- the `unlinked` plugin: a navigation item has no URL"),
            "{report}"
        );
    }

    #[test]
    fn a_plugin_whose_section_the_application_has_not_set_fails_the_boot() {
        #[derive(Default)]
        struct ReportsConfig;
        #[derive(Default)]
        struct Configured;
        impl Plugin<User> for Configured {
            const ID: &'static str = "configured";
            const SCHEMA: u32 = schema::VERSION;
            type Config = ReportsConfig;

            fn register(&self, panel: Panel<User>, _config: &ReportsConfig) -> Panel<User> {
                panel
            }
        }
        let panel = Panel::new(any_user::<User>).plugin::<Configured>();
        let error = panel.with_plugins(Some(&Config::default())).check().unwrap_err();
        assert!(
            error
                .to_string()
                .contains("the `configured` plugin: its config section `ReportsConfig` isn't set"),
            "{error}"
        );
        assert!(panel.with_plugins(None).check().is_ok());
    }

    #[test]
    fn a_module_that_the_panel_cannot_serve_or_hash_fails_the_boot() {
        const BUNDLE: Embedded = laravel::embed!("resources/views");
        let problems = |module: AssetModule| module.problems();
        assert!(problems(AssetModule::new("/build/reports.js")).is_empty());
        assert!(problems(AssetModule::embedded("reports", BUNDLE, "app.html")).is_empty());
        for url in [
            "https://cdn.example.com/reports.js",
            "//cdn.example.com/reports.js",
            "/build/reports.js?v=2",
        ] {
            assert!(
                problems(AssetModule::new(url))[0].contains("isn't a path of the public directory"),
                "{url}"
            );
        }
        for namespace in ["halogen", "vendor/reports", ""] {
            let problem = &problems(AssetModule::embedded(namespace, BUNDLE, "app.html"))[0];
            assert!(problem.contains("isn't a plain name of its own"), "{problem}");
        }
        let problem = &problems(AssetModule::embedded("reports", BUNDLE, "reports.js"))[0];
        assert!(
            problem.contains("`reports/reports.js` isn't in its bundle"),
            "{problem}"
        );

        let app = App::default();
        let problem = AssetModule::new("/build/missing-module.js").file_problem(&app);
        assert!(problem.is_some_and(|problem| problem.contains("isn't in the public directory")));
        assert_eq!(
            AssetModule::embedded("reports", BUNDLE, "app.html").file_problem(&app),
            None
        );
    }

    #[test]
    fn a_modules_content_hash_follows_its_bytes() {
        assert_eq!(
            content_hash(b"registerHalogenComponent()"),
            content_hash(b"registerHalogenComponent()")
        );
        assert_ne!(
            content_hash(b"registerHalogenComponent()"),
            content_hash(b"registerHalogenPage()")
        );
        assert_eq!(content_hash(b"").len(), 16);
    }

    #[test]
    fn a_module_names_the_files_it_imports_by_relative_paths() {
        let code = r#"// The demo's module, which isn't 'quoted' here: import('./commented.js')
            /* nor import "./blocked.js" */
            import { lazy } from 'react';
            import './side-effect.js';
            export { Map } from "../shared/map.js";
            const reimport = './not-an-import.js';
            registerHalogenPage('Calendar', () => import(
                './halogen/calendar.js'
            ));
            lazy(() => import(`./halogen/picker.js`));
            lazy(() => import(`./halogen/${name}.js`));
            const label = "it's \"./escaped.js\"";
        "#;
        assert_eq!(
            relative_imports(code),
            [
                "./side-effect.js",
                "../shared/map.js",
                "./halogen/calendar.js",
                "./halogen/picker.js"
            ]
        );
        assert_eq!(
            resolve("build/halogen-extensions.js", "./halogen/calendar.js?v=1").as_deref(),
            Some("build/halogen/calendar.js")
        );
        assert_eq!(
            resolve("build/halogen/calendar.js", "../shared/./map.js").as_deref(),
            Some("build/shared/map.js")
        );
        assert_eq!(resolve("redirects.js", "../outside.js"), None);
    }

    #[test]
    fn a_change_to_an_imported_file_alone_changes_the_modules_version() {
        let files = |calendar: &'static str| {
            move |path: &str| {
                let contents = match path {
                    "build/extensions.js" => "import('./halogen/calendar.js'); import('./halogen/map.js');",
                    "build/halogen/calendar.js" => calendar,
                    "build/halogen/map.js" => "import { pin } from './calendar.js';",
                    _ => return None,
                };
                Some(contents.as_bytes().to_vec())
            }
        };
        let before = module_graph("build/extensions.js", files("export default 1;"));
        let after = module_graph("build/extensions.js", files("export default 2;"));
        let paths: Vec<&str> = before.iter().map(|file| file.path.as_str()).collect();
        assert_eq!(
            paths,
            [
                "build/extensions.js",
                "build/halogen/calendar.js",
                "build/halogen/map.js"
            ],
            "each file once, the module's first"
        );
        assert_eq!(before[0], after[0], "the module itself is unchanged");
        assert_ne!(before[1].hash, after[1].hash, "the imported file's own URL changes");
        assert_eq!(before[2], after[2]);
        assert!(module_graph("build/missing.js", files("")).is_empty());
    }
}
