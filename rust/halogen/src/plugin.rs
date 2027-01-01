use std::any::{Any, TypeId};
use std::borrow::Cow;
use std::collections::HashSet;
use std::pin::pin;
use std::sync::{Arc, OnceLock};
use std::task::{Context, Poll, Waker};

use laravel::config::Config;
use laravel::config::app::App;
use laravel::embed::Embedded;
use laravel::foundation::Providers;
use laravel::view::Html;
use serde_json::{Map, Value, json};

use crate::boot::{short, short_name};
use crate::csp::{ContentSecurityPolicy, Directive};
use crate::hash::content_hash;
use crate::panel::attribute;
use crate::panel::{AnyPanel, Panels, current_name};
use crate::public_file::PublicFile;
use crate::renderer::{Imports, Manifest, PanelRenderer, imported, unresolved};
use crate::resource::BoxFuture;
use crate::{Admin, Panel, PanelId};

/// A plugin of panels whose users are `U`: what it adds to a panel, under its own ID, and what it
/// installs in the application. The panel adds it by type, built with `Default`, as
/// `.plugin::<Redirects>()`, or as a value configured in code for that panel, as
/// `.plugin_with(Redirects::default().navigation_group(Desk::Administration))`, as Filament's
/// plugin objects are configured per panel.
///
/// The value is the plugin's own builder: what the application decides in code, such as the group
/// that files the plugin's items or the collections of a media library. `Config` is the plugin's
/// config section, a struct that derives `laravel::config::Section`, with what the deployment
/// decides in its environment. A plugin in the application's crate has its section discovered with
/// the application's; a plugin crate discovers its own in its service provider, which
/// [`providers`](Self::providers) adds. A panel whose plugin's section isn't set fails to boot,
/// unless the plugin has no settings: `type Config = ()` needs no section.
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't a plugin of the panel `{P}` whose users are `{U}`",
    label = "no `impl halogen::Plugin<{U}, {P}>` for this type",
    note = "a plugin of every panel implements `Plugin<{U}, P>` for each `P: PanelId`"
)]
pub trait Plugin<U, P: PanelId = Admin>: Send + Sync + 'static {
    /// The plugin's ID, unique among the panel's plugins, such as `redirects`.
    const ID: &'static str;

    /// The plugin's config section, which [`register`](Self::register) and [`boot`](Self::boot)
    /// receive.
    type Config: Default + Send + Sync + 'static;

    /// The version of the schema that the plugin's prebuilt bundle was built for, as a literal, such
    /// as `1`: the version of the `@halogenhq/core` that built it. Each of the plugin's asset modules
    /// lists the same version with [`AssetModule::schema`], and the boot fails when one differs, or
    /// when this Halogen's [`schema::VERSION`](crate::schema::VERSION) does, so that a plugin whose
    /// bundle predates a schema change never draws a page.
    const SCHEMA: u32;

    /// The version of the plugin's crate, `Some(env!("CARGO_PKG_VERSION"))` in a plugin crate,
    /// which `halogen:doctor` reports beside its ID. None by default, as for a plugin of the
    /// application's own crate.
    const VERSION: Option<&'static str> = None;

    /// The directory of the plugin's crate, `Some(env!("CARGO_MANIFEST_DIR"))` in a plugin crate,
    /// whose `resources/js/halogen/<name>.schema.json` describe the props of the components that its
    /// asset modules list. [`assert_plugin_conforms`](crate::testing::assert_plugin_conforms) reads
    /// them there in an application's tests as in the crate's own. None by default, as for a plugin
    /// of the application's own crate, whose schemas are in the crate that the tests run in.
    const MANIFEST_DIR: Option<&'static str> = None;

    /// Adds the service providers of the plugin's crate, as a package's provider adds those that it
    /// brings along: what the plugin sets and registers in the application beyond its panels, its
    /// config section, migrations, listeners, commands, services and scheduled tasks. An application
    /// installs the plugin by adding it to a panel, and lists no provider of it:
    ///
    /// ```ignore
    /// fn providers(&self, providers: &mut Providers) {
    ///     providers.add(AnnouncementsServiceProvider);
    /// }
    /// ```
    ///
    /// Laravel collects the providers before it reads the configuration, and registers one of each type,
    /// whichever panels add the plugin, with the value of the first. A plugin that adds another
    /// plugin under a setting adds that plugin's providers here too, whatever the setting says: the
    /// panel fails to boot when a plugin's provider isn't registered. Nothing by default.
    fn providers(&self, providers: &mut Providers) {
        let _ = providers;
    }

    /// Adds the plugin's resources, pages, navigation items, render hooks, widgets and asset modules
    /// to `panel`, with the panel's own builder methods, after the host's builder. A plugin adds to the
    /// host's settings with the setters that add, such as
    /// [`navigation_group`](Panel::navigation_group),
    /// [`multi_factor_authentication_provider`](Panel::multi_factor_authentication_provider) and
    /// [`content_security_policy`](Panel::content_security_policy), and sets a setting of one value,
    /// such as [`density`](Panel::density), only where the host leaves it: the panel fails to boot,
    /// naming the plugin, when the host or another plugin set it too.
    ///
    /// It also runs with the default section, before the configuration is read, to find the plugins
    /// that it adds and their [`providers`](Self::providers).
    fn register(&self, panel: Panel<U, P>, config: &Self::Config) -> Panel<U, P>;

    /// Runs once the application boots, after the panel's boot check passed, with the panel as its
    /// plugins made it, as Filament's `Plugin::boot`: such as checking a setting against the panel's
    /// [`path`](AnyPanel::path) or a plugin that it builds on with
    /// [`has_plugin`](AnyPanel::has_plugin), or warming a cache that the plugin's pages read. An
    /// error stops the application's startup. Nothing by default.
    fn boot(&self, panel: &AnyPanel<U>, config: &Self::Config) -> impl Future<Output = laravel::Result<()>> + Send {
        let _ = (panel, config);
        async { Ok(()) }
    }
}

/// The plugin `P` as the panel of the request, or of the request that dispatched the job, added
/// it: the value that [`Panel::plugin_with`] configured, or the default that [`Panel::plugin`]
/// built, as Filament's `Plugin::get()`. A plugin's pages, handlers, render hooks and jobs read
/// what the host set in code for their panel through it, while its config section, the
/// deployment's, is the application's. Outside a panel's request, it is the plugin of the first
/// panel that booted with one.
///
/// ```ignore
/// async fn mount(_user: &User) -> laravel::Result<Board> {
///     let announcements = halogen::plugin::<Announcements>().await?;
///     Ok(Board { limit: announcements.limit() })
/// }
/// ```
///
/// # Errors
///
/// Fails when the request's panel, or without one every panel, has no plugin `P`.
pub async fn plugin<P: Send + Sync + 'static>() -> laravel::Result<Arc<P>> {
    let name = current_name();
    let panels = laravel::resolve::<Panels>().await?;
    panels.plugin::<P>(name.as_deref()).ok_or_else(|| {
        laravel::Error::msg(match name {
            Some(name) => format!("the panel `{name}` has no plugin `{}`", short_name::<P>()),
            None => format!("no panel has the plugin `{}`", short_name::<P>()),
        })
    })
}

/// The plugin `P` as [`plugin`] gives it, for code that can't await, such as the props of a component,
/// which serialize as the panel builds a request's schema. `None` where [`plugin`] fails, and while
/// the application boots.
///
/// ```ignore
/// impl Serialize for BoardProps {
///     fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
///         let limit = halogen::plugin_now::<Announcements>().map(|announcements| announcements.limit());
///         json!({ "limit": limit }).serialize(serializer)
///     }
/// }
/// ```
pub fn plugin_now<P: Send + Sync + 'static>() -> Option<Arc<P>> {
    laravel::context::Context::current()?;
    // The container holds the panels from the start, so nothing waits.
    match pin!(plugin::<P>()).poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(plugin) => plugin.ok(),
        Poll::Pending => None,
    }
}

#[derive(Clone)]
pub(crate) struct InstalledPlugin {
    pub(crate) id: &'static str,
    pub(crate) type_id: TypeId,
    pub(crate) value: Arc<dyn Any + Send + Sync>,
    pub(crate) name: &'static str,
    pub(crate) version: Option<&'static str>,
    pub(crate) schema: u32,
    pub(crate) section: PluginSection,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PluginSection {
    Set,
    NoSettings,
    Default,
}

impl InstalledPlugin {
    pub(crate) fn value<P: Send + Sync + 'static>(&self) -> Option<Arc<P>> {
        Arc::clone(&self.value).downcast().ok()
    }
}

/// The host's ES module that registers components and pages with the panel (see
/// [`Panel::asset_module`]), with its target and the manifest of what it registers: the names that
/// it passes `registerHalogenComponent`, `registerHalogenElement` and `registerHalogenPage`, and, for
/// a plugin's prebuilt bundle, the schema version that it was built for.
///
/// Its target, a [`Renderer`](crate::Renderer) or [`CustomElements`](crate::CustomElements), is what
/// its components are written for: the panel loads the modules of its own renderer and the
/// custom-element modules. A host's module of another renderer fails the boot, while a plugin's is
/// left out, since a plugin may ship one module per renderer it supports, and a plugin's
/// custom-element module loads only on a panel whose renderer the plugin has no module of, so that a
/// plugin ships its components for one renderer and the same components as elements for the others.
/// The manifest is checked at boot: each component and page that the panel renders must be listed by
/// a module that it loads, the host's by any of them and a plugin's by one of the plugin's own, and
/// no two modules that it loads may list one name, which the page would register twice.
///
/// A module that Vite builds has the manifest of its build beside it, `manifest.json` in the
/// directory that holds it (`build.manifest: 'manifest.json'`, as the renderer's
/// `extensions.vite.config` stub sets), whose chunks are named by their content hashes, as Vite names
/// them unless its output says otherwise. The page loads the module at its content hash, as `?id=`,
/// and preloads the chunks that it imports statically. The panel serves a module of the public
/// directory and its chunks itself, compressed once for every request, and the browser keeps them
/// for good, the chunks by their names; the import map loads each chunk of an embedded module at its
/// content hash, which the vendor route caches for good too. The module's version, a hash of its file
/// and of its manifest, is part of the panel's Inertia version, so that a deploy that changes the
/// module or a chunk reloads the pages that the browsers have open, as one that changes Halogen's own
/// bundle does. A module without a manifest is one file, versioned by its content: a file that it
/// imports loads at its own URL.
#[derive(Debug, Clone)]
pub struct AssetModule {
    pub(crate) source: Source,
    pub(crate) target: Target,
    pub(crate) plugin: Option<&'static str>,
    pub(crate) components: Vec<&'static str>,
    pub(crate) pages: Vec<&'static str>,
    pub(crate) schema: Option<u32>,
    pub(crate) stylesheets: Vec<Stylesheet>,
    files: Arc<OnceLock<ModuleFiles>>,
}

const MODULE_MANIFEST: &str = "manifest.json";

#[derive(Debug, Clone, Default, PartialEq)]
struct ModuleFiles {
    version: Option<String>,
    chunks: Vec<String>,
    preloads: Vec<String>,
}

impl ModuleFiles {
    fn read(entry: &str, read: impl Fn(&str) -> Option<Vec<u8>>) -> Result<Self, String> {
        let Some(module) = read(entry) else {
            return Ok(Self::default());
        };
        let (directory, file) = entry.rsplit_once('/').unwrap_or(("", entry));
        let path = |file: &str| match directory {
            "" => file.to_owned(),
            directory => format!("{directory}/{file}"),
        };
        let Some(manifest) = read(&path(MODULE_MANIFEST)) else {
            return Ok(Self {
                version: Some(content_hash(module)),
                ..Self::default()
            });
        };
        let chunks: Manifest = serde_json::from_slice(&manifest)
            .map_err(|_| format!("has a `{MODULE_MANIFEST}` beside it that isn't a Vite manifest"))?;
        let own = chunks
            .values()
            .find(|chunk| chunk.is_entry && chunk.file == file)
            .ok_or_else(|| format!("has a `{MODULE_MANIFEST}` beside it with no entry whose file is `{file}`"))?;
        if let Some(key) = unresolved(&chunks, own) {
            return Err(format!(
                "has a `{MODULE_MANIFEST}` beside it with no chunk `{key}`, which the module loads"
            ));
        }
        let (mut loaded, mut preloads) = (Vec::new(), Vec::new());
        imported(&chunks, own, Imports::All, &mut loaded);
        imported(&chunks, own, Imports::Static, &mut preloads);
        Ok(Self {
            version: Some(content_hash([module, manifest].concat())),
            chunks: loaded.iter().map(|file| path(file)).collect(),
            preloads: preloads.iter().map(|file| path(file)).collect(),
        })
    }

    fn missing_chunk(&self, exists: impl Fn(&str) -> bool) -> Option<String> {
        let chunk = self.chunks.iter().find(|chunk| !exists(chunk.as_str()))?;
        Some(format!(
            "has a `{MODULE_MANIFEST}` beside it that lists `{chunk}`, which isn't there"
        ))
    }
}

pub(crate) struct Versioned {
    pub(crate) url: String,
    pub(crate) version: Option<String>,
    pub(crate) imports: Vec<(String, String)>,
    pub(crate) preloads: Vec<String>,
}

/// What an asset module's components are written for, which [`AssetModule::new`] and
/// [`AssetModule::embedded`] take first: a renderer, whose modules the panel loads when that renderer
/// draws it, by its value or by its ID as a [`RendererId`], or
/// [`CustomElements`](crate::CustomElements), whose modules it loads on every renderer, but a
/// plugin's on a renderer that the plugin has a module of.
pub trait ModuleTarget: sealed::Sealed {}

impl<R: crate::Renderer> ModuleTarget for R {}

impl ModuleTarget for RendererId {}

impl ModuleTarget for crate::CustomElements {}

/// A renderer by its [`ID`](crate::Renderer::ID), as the target of a plugin's asset module, so that a
/// plugin with a module for a renderer doesn't depend on the renderer's crate, and an application on
/// another renderer never compiles it:
///
/// ```ignore
/// AssetModule::embedded(RendererId("fixture"), "redirects", laravel::embed!("dist"), "redirects.js")
///     .components(["RedirectsNotice"])
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RendererId(pub &'static str);

pub(crate) use sealed::Target;

mod sealed {
    use crate::boot::short_name;

    /// Seals [`ModuleTarget`](super::ModuleTarget), so that a target is a renderer or the custom
    /// elements, and gives its target erased of its type.
    pub trait Sealed {
        fn target(&self) -> Target;
    }

    impl<R: crate::Renderer> Sealed for R {
        fn target(&self) -> Target {
            Target::Renderer {
                id: R::ID,
                name: Some(short_name::<R>()),
            }
        }
    }

    impl Sealed for super::RendererId {
        fn target(&self) -> Target {
            Target::Renderer { id: self.0, name: None }
        }
    }

    impl Sealed for crate::CustomElements {
        fn target(&self) -> Target {
            Target::CustomElements
        }
    }

    /// An asset module's target, erased of its type.
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub enum Target {
        /// The renderer whose ID is `id`, and whose type is `name` when the module named it by its type.
        Renderer {
            id: &'static str,
            name: Option<&'static str>,
        },
        CustomElements,
    }

    impl Target {
        // A custom-element module loads only where its owner has none of the renderer's, since the two would register
        // the same names.
        pub(crate) fn is_loaded_by(self, renderer: &str, has_renderer_module: bool) -> bool {
            match self {
                Self::Renderer { .. } => self.is_of(renderer),
                Self::CustomElements => !has_renderer_module,
            }
        }

        pub(crate) fn is_of(self, renderer: &str) -> bool {
            matches!(self, Self::Renderer { id, .. } if id == renderer)
        }
    }
}

#[derive(Debug, Clone)]
pub(crate) enum Source {
    Public(PublicFile),
    Embedded {
        namespace: &'static str,
        files: Embedded,
        path: &'static str,
    },
}

impl AssetModule {
    /// The module at `url` whose components are written for `target`, the panel's renderer or
    /// [`CustomElements`](crate::CustomElements), with an empty manifest: a file of the application's
    /// `public` directory, such as `/build/halogen-extensions/extensions.js`. The panel reads the file
    /// and the Vite manifest beside it, once, or with `APP_DEBUG` on each request, and fails to boot
    /// when there is no file, or when the manifest has no entry of it or names a chunk that isn't
    /// there.
    ///
    /// ```ignore
    /// AssetModule::new(MyRenderer, "/build/halogen-extensions/extensions.js")
    /// ```
    pub fn new(target: impl ModuleTarget, url: impl Into<Cow<'static, str>>) -> Self {
        Self::of(target.target(), Source::Public(PublicFile::new(url)))
    }

    /// The module at `path` of `files` whose components are written for `target`, a renderer by its
    /// [`RendererId`] or [`CustomElements`](crate::CustomElements), with an empty manifest: the bundle that a plugin
    /// embeds with `laravel::embed!`, with the Vite manifest of its build beside the module when Vite
    /// builds it. The panel serves the bundle's files at `/vendor/{namespace}/{path}`, as a package's
    /// assets, so the module imports its chunks by relative paths:
    ///
    /// ```ignore
    /// AssetModule::embedded(CustomElements, "redirects", laravel::embed!("dist"), "redirects.js")
    ///     .components(["RedirectsNotice"])
    /// ```
    ///
    /// The panel fails to boot when `namespace` or the renderer's ID isn't a plain name, such as
    /// `redirects`, when `namespace` is Halogen's own, `halogen` or a renderer's `halogen-{id}`, when
    /// `files` has no `path`, and when the manifest beside it has no entry of it or names a chunk that
    /// `files` lacks.
    pub fn embedded(target: impl ModuleTarget, namespace: &'static str, files: Embedded, path: &'static str) -> Self {
        Self::of(target.target(), Source::Embedded { namespace, files, path })
    }

    fn of(target: Target, source: Source) -> Self {
        Self {
            source,
            target,
            plugin: None,
            components: Vec::new(),
            pages: Vec::new(),
            schema: None,
            stylesheets: Vec::new(),
            files: Arc::default(),
        }
    }

    /// Lists the components that the module registers with `registerHalogenComponent`, or with
    /// `registerHalogenElement` in a custom-element module: those of custom fields, columns, entries
    /// and widgets, and of render hooks.
    pub fn components(mut self, names: impl IntoIterator<Item = &'static str>) -> Self {
        self.components.extend(names);
        self
    }

    /// Lists the page components that the module registers with `registerHalogenPage`, or with
    /// `registerHalogenElement` in a custom-element module, those of
    /// [`CustomPage`](crate::custom::CustomPage)s.
    pub fn pages(mut self, names: impl IntoIterator<Item = &'static str>) -> Self {
        self.pages.extend(names);
        self
    }

    /// Lists the schema version that the module's bundle was built for: the version of the
    /// `@halogenhq/core` that built it. A plugin's module must list it, the same as the plugin's
    /// [`SCHEMA`](Plugin::SCHEMA); a host's module, which builds with the application, may, and then
    /// must list this Halogen's [`schema::VERSION`](crate::schema::VERSION).
    pub fn schema(mut self, version: u32) -> Self {
        self.schema = Some(version);
        self
    }

    /// Lists the stylesheets that the page links with the module, after Halogen's own stylesheet,
    /// so that their rules win over the panel's at equal specificity: paths of the public directory
    /// for a module of the public directory, such as `/build/extensions.css`, and paths of the
    /// bundle for an embedded module, such as `redirects.css`. Each loads at its content hash, which
    /// joins the panel's Inertia version, as the module's does. The panel fails to boot when one of
    /// them isn't there.
    pub fn stylesheets(mut self, paths: impl IntoIterator<Item = &'static str>) -> Self {
        let source = &self.source;
        self.stylesheets.extend(paths.into_iter().map(|path| match source {
            Source::Public(_) => Stylesheet::new(path.into()),
            Source::Embedded { namespace, files, .. } => Stylesheet::embedded(namespace, *files, path),
        }));
        self
    }

    // Vite names the chunks by their content, so the page loads each at its plain URL.
    pub(crate) fn public_files(&self, app: &App) -> Vec<PublicFile> {
        let Source::Public(module) = &self.source else {
            return Vec::new();
        };
        let chunks = read_public(module, app).unwrap_or_default().chunks;
        std::iter::once(module.clone())
            .chain(chunks.iter().map(|chunk| PublicFile::chunk(chunk)))
            .collect()
    }

    pub(crate) fn name(&self) -> String {
        match &self.source {
            Source::Public(module) => module.url().to_owned(),
            Source::Embedded { namespace, path, .. } => format!("{namespace}/{path}"),
        }
    }

    pub(crate) fn problems(&self) -> Vec<String> {
        if let Target::Renderer { id, name: None } = self.target
            && !is_plain_name(id)
        {
            return vec![format!(
                "the asset module `{}` is written for the renderer `{id}`, whose ID isn't a plain name, such as \
                 `fixture`: name the renderer by its `Renderer::ID`",
                self.name(),
            )];
        }
        match &self.source {
            Source::Public(module) if !module.is_public_path() => vec![format!(
                "the asset module `{}` isn't a path of the public directory, such as `/build/extensions.js`, whose \
                 file the panel hashes: serve it from there, or embed it with `AssetModule::embedded`",
                module.url(),
            )],
            Source::Embedded { namespace, .. }
                if !is_plain_name(namespace) || *namespace == "halogen" || namespace.starts_with("halogen-") =>
            {
                vec![format!(
                    "the embedded asset module's namespace `{namespace}` isn't a plain name of its own, such as \
                     `redirects`: name it after the plugin, outside Halogen's `halogen` and its renderers' \
                     `halogen-{{id}}`"
                )]
            }
            Source::Embedded { namespace, files, path } if files.get(path).is_none() => vec![format!(
                "the embedded asset module `{namespace}/{path}` isn't in its bundle: embed the directory that holds it"
            )],
            Source::Embedded { files, .. } => match self.read_files() {
                Ok(read) => read
                    .missing_chunk(|chunk| files.get(chunk).is_some())
                    .map(|problem| self.manifest_problem(&problem))
                    .into_iter()
                    .collect(),
                Err(problem) => vec![problem],
            },
            Source::Public(_) => Vec::new(),
        }
    }

    pub(crate) fn file_problem(&self, app: &App) -> Option<String> {
        let Source::Public(module) = &self.source else {
            return None;
        };
        if let Some(path) = module.missing_from(app) {
            return Some(format!(
                "the asset module `{}` isn't in the public directory, at `{}`: build it before the server starts",
                module.url(),
                path.display(),
            ));
        }
        let problem = match read_public(module, app) {
            Ok(read) => read.missing_chunk(|chunk| app.public_path(chunk).is_file())?,
            Err(problem) => problem,
        };
        Some(self.manifest_problem(&problem))
    }

    fn manifest_problem(&self, problem: &str) -> String {
        format!(
            "the asset module `{}` {problem}: build it with the renderer's `extensions.vite.config`, which writes the \
             module's own manifest beside it",
            self.name(),
        )
    }

    // A plugin's module that lists what it registers loads with the pages that show one of them. A host's, which may
    // register icons and editor extensions too, and a plugin's that lists nothing load with every page.
    pub(crate) fn is_on_demand(&self) -> bool {
        self.plugin.is_some() && (!self.components.is_empty() || !self.pages.is_empty())
    }

    pub(crate) fn loads_on(&self, shown: &Shown) -> bool {
        !self.is_on_demand()
            || self.pages.contains(&shown.page.as_str())
            || self.components.iter().any(|name| shown.components.contains(*name))
    }

    pub(crate) fn to_schema(&self) -> crate::schema::AssetModule {
        let url = self.versioned_url();
        if !self.is_on_demand() {
            return crate::schema::AssetModule {
                url,
                ..Default::default()
            };
        }
        crate::schema::AssetModule {
            url,
            components: self.components.iter().map(|&name| name.to_owned()).collect(),
            pages: self.pages.iter().map(|&name| name.to_owned()).collect(),
            stylesheets: self.stylesheets.iter().map(Stylesheet::href).collect(),
        }
    }

    // The vendor route serves a file as immutable at its own hash only.
    pub(crate) fn versioned_url(&self) -> String {
        match &self.source {
            Source::Embedded { namespace, path, .. } => laravel::url::vendor_asset(namespace, path),
            Source::Public(module) => module.versioned_url(),
        }
    }

    pub(crate) fn versioned(&self) -> Versioned {
        let files = match self.source {
            Source::Public(_) if laravel::config().app.debug => self.read_files().unwrap_or_default(),
            _ => self.files.get_or_init(|| self.read_files().unwrap_or_default()).clone(),
        };
        match &self.source {
            Source::Embedded { namespace, .. } => Versioned {
                url: self.versioned_url(),
                version: files.version,
                imports: files
                    .chunks
                    .iter()
                    .map(|chunk| {
                        let url = laravel::url::vendor_asset(namespace, chunk);
                        (
                            url.split_once('?').map_or(url.as_str(), |(url, _)| url).to_owned(),
                            url.clone(),
                        )
                    })
                    .collect(),
                preloads: files
                    .preloads
                    .iter()
                    .map(|chunk| laravel::url::vendor_asset(namespace, chunk))
                    .collect(),
            },
            Source::Public(_) => Versioned {
                url: self.versioned_url(),
                version: files.version,
                imports: Vec::new(),
                preloads: files.preloads.iter().map(|chunk| format!("/{chunk}")).collect(),
            },
        }
    }

    fn read_files(&self) -> Result<ModuleFiles, String> {
        let read = match &self.source {
            Source::Public(module) => read_public(module, &laravel::config().app),
            Source::Embedded { files, path, .. } => ModuleFiles::read(path, |path| files.get(path).map(<[u8]>::to_vec)),
        };
        read.map_err(|problem| self.manifest_problem(&problem))
    }
}

fn read_public(module: &PublicFile, app: &App) -> Result<ModuleFiles, String> {
    ModuleFiles::read(module.url().trim_start_matches('/'), |path| {
        std::fs::read(app.public_path(path)).ok()
    })
}

pub(crate) fn is_plain_name(name: &str) -> bool {
    !name.is_empty()
        && !name.starts_with('.')
        && name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"-_.".contains(&byte))
}

#[derive(Debug, Clone)]
pub(crate) enum Stylesheet {
    Public(PublicFile),
    External(Cow<'static, str>),
    Embedded {
        namespace: &'static str,
        files: Embedded,
        path: &'static str,
    },
}

impl Stylesheet {
    pub(crate) fn new(url: Cow<'static, str>) -> Self {
        if url.starts_with("https://") || url.starts_with("http://") {
            Self::External(url)
        } else {
            Self::Public(PublicFile::new(url))
        }
    }

    pub(crate) fn embedded(namespace: &'static str, files: Embedded, path: &'static str) -> Self {
        Self::Embedded { namespace, files, path }
    }

    pub(crate) fn problem(&self, csp: &ContentSecurityPolicy) -> Option<String> {
        match self {
            Self::Public(file) if !file.is_public_path() => Some(format!(
                "the stylesheet `{}` isn't a path of the public directory, such as `/build/extensions.css`, nor a URL \
                 on another origin",
                file.url(),
            )),
            Self::External(url) if !csp.allows(Directive::StyleSrc, url) => Some(format!(
                "the stylesheet `{url}` is on an origin that the panel's Content Security Policy doesn't allow: add \
                 it with `content_security_policy(Directive::StyleSrc, [..])`"
            )),
            Self::Embedded { namespace, files, path } if files.get(path).is_none() => Some(format!(
                "the stylesheet `{namespace}/{path}` isn't in its bundle: embed the directory that holds it"
            )),
            _ => None,
        }
    }

    pub(crate) fn file_problem(&self, app: &App) -> Option<String> {
        let file = self.public()?;
        file.missing_from(app).map(|path| {
            format!(
                "the stylesheet `{}` isn't in the public directory, at `{}`: build it before the server starts",
                file.url(),
                path.display(),
            )
        })
    }

    pub(crate) fn public(&self) -> Option<&PublicFile> {
        match self {
            Self::Public(file) => Some(file),
            Self::External(_) | Self::Embedded { .. } => None,
        }
    }

    // None for one on another origin, which only the browser loads.
    pub(crate) fn css(&self) -> Option<String> {
        match self {
            Self::Public(file) => String::from_utf8(file.contents()?.plain.to_vec()).ok(),
            Self::External(_) => None,
            Self::Embedded { files, path, .. } => std::str::from_utf8(files.get(path)?).ok().map(str::to_owned),
        }
    }

    pub(crate) fn version(&self) -> Option<String> {
        match self {
            Self::Public(file) => file.hash(),
            Self::External(_) => None,
            Self::Embedded { files, path, .. } => files.get(path).map(content_hash),
        }
    }

    pub(crate) fn href(&self) -> String {
        match self {
            Self::Public(file) => file.versioned_url(),
            Self::External(url) => url.to_string(),
            Self::Embedded { namespace, path, .. } => laravel::url::vendor_asset(namespace, path),
        }
    }
}

pub(crate) trait AnyPlugin<U, I: PanelId>: Send + Sync {
    fn id(&self) -> &'static str;

    fn providers(&self, providers: &mut Providers);

    fn register(&self, panel: Panel<U, I>, config: Option<&Config>) -> Panel<U, I>;

    fn boot<'a>(&'a self, panel: &'a AnyPanel<U>, config: Option<&'a Config>) -> BoxFuture<'a, ()>;
}

pub(crate) struct Registered<P>(pub(crate) Arc<P>);

impl<U, I: PanelId, P: Plugin<U, I>> AnyPlugin<U, I> for Registered<P> {
    fn id(&self) -> &'static str {
        P::ID
    }

    fn providers(&self, providers: &mut Providers) {
        self.0.providers(providers);
    }

    fn register(&self, mut panel: Panel<U, I>, config: Option<&Config>) -> Panel<U, I> {
        let name = short_name::<P>();
        if !panel.checks.start_plugin(P::ID, name, P::SCHEMA) {
            return panel;
        }
        let default;
        // A plugin without settings, whose section is `()` or another empty struct, needs none set.
        let (section, state) = match config.map(Config::get::<P::Config>) {
            None => {
                default = P::Config::default();
                (&default, PluginSection::Default)
            }
            Some(Some(section)) => (section, PluginSection::Set),
            Some(None) if size_of::<P::Config>() == 0 => {
                default = P::Config::default();
                (&default, PluginSection::NoSettings)
            }
            Some(None) => {
                panel.checks.problem(format!(
                    "its config section `{}` isn't set: derive `laravel::config::Section` for it, and discover \
                         it in the `config` of the service provider that the plugin adds in `providers`",
                    short_name::<P::Config>(),
                ));
                let renderer = panel.renderer;
                panel.checks.end_plugin(renderer.as_ref());
                return panel;
            }
        };
        panel.installed_plugins.push(InstalledPlugin {
            id: P::ID,
            type_id: TypeId::of::<P>(),
            value: Arc::clone(&self.0) as Arc<dyn Any + Send + Sync>,
            name,
            version: P::VERSION,
            schema: P::SCHEMA,
            section: state,
        });
        panel = self.0.register(panel, section);
        let renderer = panel.renderer;
        panel.checks.end_plugin(renderer.as_ref());
        panel
    }

    fn boot<'a>(&'a self, panel: &'a AnyPanel<U>, config: Option<&'a Config>) -> BoxFuture<'a, ()> {
        Box::pin(async move {
            match config.and_then(Config::get::<P::Config>) {
                Some(section) => self.0.boot(panel, section).await,
                None => self.0.boot(panel, &P::Config::default()).await,
            }
        })
    }
}

// The names of the service providers that the application's panels brought with their plugins.
#[derive(Default)]
pub(crate) struct PluginProviders(HashSet<&'static str>);

impl PluginProviders {
    pub(crate) fn of<U: Send + Sync + 'static, I: PanelId>(panel: &Panel<U, I>) -> Self {
        let mut brought = Self::default();
        brought.add(panel);
        brought
    }

    pub(crate) fn add<U: Send + Sync + 'static, I: PanelId>(&mut self, panel: &Panel<U, I>) {
        let mut providers = Providers::default();
        panel.plugins_providers(&mut providers);
        self.0.extend(providers.names());
    }

    // `Panel::providers` reads no configuration, so it misses the providers of a plugin added under a setting.
    pub(crate) fn problems<U, I: PanelId>(&self, panel: &Panel<U, I>) -> Vec<String> {
        let mut problems = Vec::new();
        for plugin in &panel.registered_plugins {
            let mut providers = Providers::default();
            plugin.providers(&mut providers);
            for name in providers.names().filter(|name| !self.0.contains(name)) {
                problems.push(format!(
                    "the plugin `{}` is added under a setting, which is read after the service providers are known, so \
                     its `{}` isn't registered: add it in the `providers` of the plugin that adds `{}`, whatever the \
                     setting says",
                    plugin.id(),
                    short(name),
                    plugin.id(),
                ));
            }
        }
        problems
    }
}

// Two plugins may ship one stylesheet, such as a shared kit's.
pub(crate) fn stylesheet_links(stylesheets: &[Stylesheet]) -> String {
    let mut seen = HashSet::new();
    stylesheets
        .iter()
        .map(Stylesheet::href)
        .filter(|href| seen.insert(href.clone()))
        .map(|href| format!(r#"<link rel="stylesheet" href="{}">"#, attribute(&href)))
        .collect()
}

// A host's asset module shares the panel's module instances: one core, one registry, one Inertia router and one TipTap
// core, on which a rich editor's extensions run.
pub(crate) const SHARED_MODULES: [(&str, &str); 4] = [
    ("@halogenhq/core", "runtime/halogen-core.js"),
    ("@halogenhq/core/registry", "runtime/halogen-core-registry.js"),
    ("@inertiajs/core", "runtime/inertia-core.js"),
    ("@tiptap/core", "runtime/tiptap-core.js"),
];

/// What a page shows that an asset module registers, as the renderer reads the page (`modulesOf` in core): its
/// component, every component that its props name, and the components of the render hooks on it. The shared `panel`
/// names every render hook, so only the hooks that the page shows count.
pub(crate) struct Shown {
    page: String,
    components: HashSet<String>,
}

impl Shown {
    pub(crate) fn of(page: &str, props: &Map<String, Value>) -> Self {
        let mut components = HashSet::new();
        for (name, value) in props {
            if name != "panel" {
                named_components(value, &mut components);
            }
        }
        let resource = props.get("resource").and_then(|resource| resource["slug"].as_str());
        let hooks = props
            .get("panel")
            .and_then(|panel| panel["renderHooks"].as_array())
            .into_iter()
            .flatten();
        let names = |value: &Value| -> Vec<String> {
            value
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|name| name.as_str().map(str::to_owned))
                .collect()
        };
        for hook in hooks {
            let (pages, resources) = (names(&hook["pages"]), names(&hook["resources"]));
            let is_shown = (pages.is_empty() || pages.iter().any(|name| name == page))
                && (resources.is_empty() || resource.is_some_and(|slug| resources.iter().any(|name| name == slug)));
            if let (true, Some(component)) = (is_shown, hook["component"].as_str()) {
                components.insert(component.to_owned());
            }
        }
        Self {
            page: page.to_owned(),
            components,
        }
    }
}

// A field's, a column's, a widget's and the others'. A built-in's name is no module's.
fn named_components(value: &Value, found: &mut HashSet<String>) {
    match value {
        Value::Object(object) => {
            if let Some(Value::String(component)) = object.get("component") {
                found.insert(component.clone());
            }
            for value in object.values() {
                named_components(value, found);
            }
        }
        Value::Array(values) => {
            for value in values {
                named_components(value, found);
            }
        }
        _ => {}
    }
}

// The import map must precede every module script, and maps the chunks of every module, since a module that the page
// doesn't preload may load with a later response. The page preloads the modules that it shows.
pub(crate) fn head(modules: &[(Versioned, bool)], renderer: &PanelRenderer) -> Html {
    if modules.is_empty() {
        return Html::raw("");
    }
    let shared = renderer
        .shared_modules()
        .map(|(specifier, path)| (specifier.to_owned(), renderer.url(path)));
    let imported = modules.iter().flat_map(|(module, _)| module.imports.iter().cloned());
    let imports: serde_json::Map<String, Value> = shared
        .chain(imported)
        .map(|(specifier, url)| (specifier, url.into()))
        .collect();
    // `<` would end the script early, and JSON reads `\u003c` as `<`.
    let map = json!({ "imports": imports }).to_string().replace('<', "\\u003c");
    let nonce = laravel::view::csp_nonce()
        .map(|nonce| format!(r#" nonce="{}""#, attribute(&nonce)))
        .unwrap_or_default();
    let mut head = format!(r#"<script type="importmap" data-cfasync="false"{nonce}>{map}</script>"#);
    for (module, _) in modules.iter().filter(|(_, is_preloaded)| *is_preloaded) {
        for url in std::iter::once(&module.url).chain(&module.preloads) {
            head.push_str(&format!(
                r#"<link rel="modulepreload" href="{}"{nonce}>"#,
                attribute(url)
            ));
        }
    }
    Html::raw(head)
}

// The plugins of the tests add a custom page and a render hook.
#[cfg(test)]
mod tests {
    use std::marker::PhantomData;

    use laravel::auth::{Access, Authenticatable};
    use laravel::hash::PasswordHash;
    use serde::Serialize;

    use super::*;
    use crate::custom::CustomPage;
    use crate::render_hook::{HookComponent, RenderHook};
    use crate::renderer::Renderer;
    use crate::renderer::fixture::Fixture;
    use crate::testing::assert_plugin_conforms;
    use crate::{CustomElements, NavigationItem, any_user, schema};

    struct Other;

    impl Renderer for Other {
        const ID: &'static str = "other";
        const PATH: &'static str = "support::renderer::Other";
        const PACKAGE: &'static str = Fixture::PACKAGE;
        const STYLESHEET: &'static str = Fixture::STYLESHEET;
        const ASSETS: Embedded = Fixture::ASSETS;
        const DIST: &'static str = Fixture::DIST;
        const SHARED_MODULES: &'static [(&'static str, &'static str)] = Fixture::SHARED_MODULES;
        const EXTENSION: &'static str = Fixture::EXTENSION;
        const PAGES: &'static str = Fixture::PAGES;
        const STUBS: &'static [(&'static str, &'static str)] = Fixture::STUBS;
    }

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

    impl crate::PanelPage for ReportsPage {
        type User = User;
        const SLUG: &'static str = "reports";

        fn title() -> crate::i18n::Label {
            "Reports".into()
        }
    }

    impl CustomPage for ReportsPage {
        type Props = ();
        type Query = ();

        const COMPONENT: &'static str = "Reports";

        async fn authorize(_user: &User) -> laravel::Result<Access> {
            Ok(Access::allow())
        }

        async fn props(_user: &User, _query: ()) -> laravel::Result<()> {
            Ok(())
        }
    }

    struct Notice;

    impl HookComponent for Notice {
        const COMPONENT: &'static str = "Notice";
        type Props = ();
    }

    #[derive(Default)]
    struct Reports<M = Full>(PhantomData<M>);

    trait Manifest: Default + Send + Sync + 'static {
        type Target: ModuleTarget;
        const TARGET: Self::Target;
        const COMPONENTS: &'static [&'static str];
        const PAGES: &'static [&'static str];
    }

    #[derive(Default)]
    struct Full;

    impl Manifest for Full {
        type Target = Fixture;
        const TARGET: Fixture = Fixture;
        const COMPONENTS: &'static [&'static str] = &["Notice"];
        const PAGES: &'static [&'static str] = &["Reports"];
    }

    #[derive(Default)]
    struct WithoutNotice;

    impl Manifest for WithoutNotice {
        type Target = Fixture;
        const TARGET: Fixture = Fixture;
        const COMPONENTS: &'static [&'static str] = &[];
        const PAGES: &'static [&'static str] = &["Reports"];
    }

    #[derive(Default)]
    struct WithoutPage;

    impl Manifest for WithoutPage {
        type Target = Fixture;
        const TARGET: Fixture = Fixture;
        const COMPONENTS: &'static [&'static str] = &["Notice"];
        const PAGES: &'static [&'static str] = &[];
    }

    #[derive(Default)]
    struct ForOther;

    impl Manifest for ForOther {
        type Target = Other;
        const TARGET: Other = Other;
        const COMPONENTS: &'static [&'static str] = Full::COMPONENTS;
        const PAGES: &'static [&'static str] = Full::PAGES;
    }

    #[derive(Default)]
    struct Elements;

    impl Manifest for Elements {
        type Target = CustomElements;
        const TARGET: CustomElements = CustomElements;
        const COMPONENTS: &'static [&'static str] = Full::COMPONENTS;
        const PAGES: &'static [&'static str] = Full::PAGES;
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
                    AssetModule::new(M::TARGET, "/build/reports.js")
                        .components(M::COMPONENTS.iter().copied())
                        .pages(M::PAGES.iter().copied())
                        .schema(schema::VERSION),
                )
        }
    }

    #[derive(Default)]
    struct TwoRenderers;

    impl Plugin<User> for TwoRenderers {
        const ID: &'static str = "two-renderers";
        const SCHEMA: u32 = schema::VERSION;
        type Config = ();

        fn register(&self, panel: Panel<User>, _config: &()) -> Panel<User> {
            panel
                .render_hook::<Notice>(RenderHook::SidebarNavEnd, ())
                .asset_module(
                    AssetModule::new(RendererId("other"), "/build/other.js")
                        .components(["Notice"])
                        .schema(schema::VERSION),
                )
                .asset_module(
                    AssetModule::new(RendererId("fixture"), "/build/fixture.js")
                        .components(["Notice"])
                        .schema(schema::VERSION),
                )
        }
    }

    #[derive(Default)]
    struct Fallback<M = Full>(PhantomData<M>);

    impl<M: Manifest> Plugin<User> for Fallback<M> {
        const ID: &'static str = "fallback";
        const SCHEMA: u32 = schema::VERSION;
        type Config = ();

        fn register(&self, panel: Panel<User>, _config: &()) -> Panel<User> {
            panel
                .render_hook::<Notice>(RenderHook::SidebarNavEnd, ())
                .asset_module(
                    AssetModule::new(M::TARGET, "/build/fallback.js")
                        .components(M::COMPONENTS.iter().copied())
                        .schema(schema::VERSION),
                )
                .asset_module(
                    AssetModule::new(CustomElements, "/build/fallback-elements.js")
                        .components(["Notice"])
                        .schema(schema::VERSION),
                )
        }
    }

    #[derive(Default)]
    struct SchemaOnly;

    impl Plugin<User> for SchemaOnly {
        const ID: &'static str = "schema-only";
        const SCHEMA: u32 = schema::VERSION;
        type Config = ();

        fn register(&self, panel: Panel<User>, _config: &()) -> Panel<User> {
            panel.navigation_item(NavigationItem::new("Status").url("/status"))
        }
    }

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
        match panel.renderer::<Fixture>().with_plugins(None).check() {
            Ok(()) => String::new(),
            Err(error) => error.to_string(),
        }
    }

    #[test]
    fn a_plugin_adds_to_the_panel_as_it_registers() {
        let panel = Panel::new(any_user::<User>).renderer::<Fixture>().plugin::<Reports>();
        assert!(panel.pages.is_empty(), "the plugin registers with the panel");
        let panel = panel.with_plugins(None);
        assert_eq!(panel.pages.len(), 1);
        assert!(matches!(
            &panel.assets.modules[..],
            [AssetModule {
                source: Source::Public(module),
                ..
            }] if module.url() == "/build/reports.js"
        ));
        assert_eq!(panel.assets.render_hooks[0].item.component, "Notice");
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
    fn a_plugin_whose_bundle_was_built_for_another_version_than_it_says_fails_the_boot() {
        #[derive(Default)]
        struct Rebuilt<const BUILT: u32>;
        impl<const BUILT: u32> Plugin<User> for Rebuilt<BUILT> {
            const ID: &'static str = "rebuilt";
            const SCHEMA: u32 = schema::VERSION;
            type Config = ();

            fn register(&self, panel: Panel<User>, _config: &()) -> Panel<User> {
                let module = AssetModule::new(Fixture, "/build/rebuilt.js").components(["Notice"]);
                let module = match BUILT {
                    0 => module,
                    built => module.schema(built),
                };
                panel
                    .render_hook::<Notice>(RenderHook::SidebarNavEnd, ())
                    .asset_module(module)
            }
        }
        let report = boot_report(Panel::new(any_user::<User>).plugin::<Rebuilt<{ schema::VERSION + 1 }>>());
        assert!(
            report.contains(&format!(
                "- the `rebuilt` plugin says its bundle was built for schema version {}, but its asset module \
                 `/build/rebuilt.js` lists version {}",
                schema::VERSION,
                schema::VERSION + 1,
            )),
            "{report}"
        );
        let report = boot_report(Panel::new(any_user::<User>).plugin::<Rebuilt<0>>());
        assert!(
            report.contains(&format!(
                "- the `rebuilt` plugin's asset module `/build/rebuilt.js` doesn't say which schema version its \
                 bundle was built for: list it, as in `.schema({})`",
                schema::VERSION,
            )),
            "{report}"
        );
        assert_eq!(
            boot_report(Panel::new(any_user::<User>).plugin::<Rebuilt<{ schema::VERSION }>>()),
            ""
        );
    }

    #[test]
    fn a_component_of_the_host_that_none_of_its_modules_lists_fails_the_boot() {
        let host = || {
            Panel::new(any_user::<User>)
                .custom_page::<ReportsPage>()
                .render_hook::<Notice>(RenderHook::SidebarNavEnd, ())
        };
        let report = boot_report(host().asset_module(AssetModule::new(Fixture, "/build/app.js").pages(["Reports"])));
        assert!(
            report.contains(
                "renders the component `Notice`, which none of the panel's asset modules lists: register it in one, \
                 and list it, as in `AssetModule::new(R, url).components([\"Notice\"])`"
            ),
            "{report}"
        );
        assert!(!report.contains("`Reports`"), "{report}");
        // A module of another renderer doesn't count, and one of custom elements does.
        let report = boot_report(
            host()
                .asset_module(AssetModule::new(Fixture, "/build/app.js").pages(["Reports"]))
                .asset_module(AssetModule::new(Other, "/build/other.js").components(["Notice"])),
        );
        assert!(report.contains("renders the component `Notice`"), "{report}");
        let panel = host()
            .asset_module(AssetModule::new(Fixture, "/build/app.js").pages(["Reports"]))
            .asset_module(AssetModule::new(CustomElements, "/build/elements.js").components(["Notice"]));
        assert_eq!(boot_report(panel), "");
        // A host's module that says its schema version must say this Halogen's.
        let report = boot_report(
            host().asset_module(
                AssetModule::new(Fixture, "/build/app.js")
                    .components(["Notice"])
                    .pages(["Reports"])
                    .schema(schema::VERSION + 1),
            ),
        );
        assert!(
            report.contains(&format!(
                "- the asset module `/build/app.js` lists schema version {}, but this Halogen's is version {}",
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
                "the `reports` plugin's render hook `sidebarNavEnd` renders the component `Notice`, which its asset \
                 modules for the renderer `fixture` don't list"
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
            report.contains("AssetModule::new(Fixture, url).pages([\"Reports\"])"),
            "{report}"
        );
    }

    #[test]
    fn a_component_with_no_module_for_the_panels_renderer_fails_the_boot() {
        let report = boot_report(Panel::new(any_user::<User>).plugin::<Reports<ForOther>>());
        for (owner, component) in [("render hook `sidebarNavEnd`", "Notice"), ("ReportsPage", "Reports")] {
            assert!(
                report.contains(&format!(
                    "the `reports` plugin's {owner} renders the component `{component}`, which none of the plugin's \
                     asset modules for the renderer `fixture` or for custom elements lists"
                )),
                "{report}"
            );
        }
    }

    #[test]
    fn a_plugin_loads_its_module_for_the_panels_renderer_alone() {
        let panel = Panel::new(any_user::<User>)
            .renderer::<Fixture>()
            .plugin::<TwoRenderers>()
            .with_plugins(None);
        assert!(
            panel.check().is_ok(),
            "{:?}",
            panel.check().err().map(|error| error.to_string())
        );
        let loaded: Vec<String> = panel.loaded_modules().map(AssetModule::name).collect();
        assert_eq!(loaded, ["/build/fixture.js"]);
    }

    #[test]
    fn a_plugins_custom_elements_stand_in_only_on_a_renderer_that_it_has_no_module_of() {
        let loaded = |panel: Panel<User>| -> Vec<String> {
            let panel = panel.plugin::<Fallback>().with_plugins(None);
            assert!(
                panel.check().is_ok(),
                "{:?}",
                panel.check().err().map(|error| error.to_string())
            );
            panel.loaded_modules().map(AssetModule::name).collect()
        };
        assert_eq!(
            loaded(Panel::new(any_user::<User>).renderer::<Fixture>()),
            ["/build/fallback.js"]
        );
        assert_eq!(
            loaded(Panel::new(any_user::<User>).renderer::<Other>()),
            ["/build/fallback-elements.js"]
        );
        assert_plugin_conforms::<User, Fixture>(Fallback::<Full>::default());
        assert_plugin_conforms::<User, Other>(Fallback::<Full>::default());
    }

    #[test]
    fn a_component_that_a_plugins_module_for_the_renderer_leaves_to_its_elements_fails_the_boot() {
        let report = boot_report(Panel::new(any_user::<User>).plugin::<Fallback<WithoutNotice>>());
        assert!(
            report.contains(
                "the `fallback` plugin's render hook `sidebarNavEnd` renders the component `Notice`, which its asset \
                 modules for the renderer `fixture` don't list: list it there, as in \
                 `AssetModule::new(Fixture, url).components([\"Notice\"])`"
            ),
            "{report}"
        );
    }

    #[test]
    fn two_loaded_modules_that_list_one_name_fail_the_boot() {
        let report = boot_report(
            Panel::new(any_user::<User>)
                .asset_module(AssetModule::new(Fixture, "/build/fixture.js").components(["Rating"]))
                .asset_module(AssetModule::new(CustomElements, "/build/elements.js").components(["Rating"])),
        );
        assert!(
            report.contains(
                "the asset module `/build/fixture.js` and the asset module `/build/elements.js` both list `Rating`"
            ),
            "{report}"
        );

        let report = boot_report(
            Panel::new(any_user::<User>)
                .asset_module(AssetModule::new(CustomElements, "/build/elements.js").pages(["Reports"]))
                .plugin::<Reports>(),
        );
        assert!(
            report.contains(
                "the asset module `/build/elements.js` and the `reports` plugin's asset module `/build/reports.js` \
                 both list `Reports`"
            ),
            "{report}"
        );
    }

    #[test]
    fn a_hosts_module_of_another_renderer_fails_the_boot() {
        let report = boot_report(Panel::new(any_user::<User>).asset_module(AssetModule::new(Other, "/build/other.js")));
        assert!(
            report.contains(
                "- the asset module `/build/other.js` is written for the renderer `other` (Other), but the panel's \
                 renderer is `fixture` (Fixture)"
            ),
            "{report}"
        );
        let elements =
            Panel::new(any_user::<User>).asset_module(AssetModule::new(CustomElements, "/build/elements.js"));
        assert_eq!(boot_report(elements), "");
    }

    #[test]
    fn a_stylesheet_outside_the_content_security_policy_fails_the_boot() {
        let report = boot_report(
            Panel::new(any_user::<User>)
                .stylesheet("/build/print.css")
                .stylesheet("https://fonts.example.com/map.css")
                .stylesheet("build/relative.css"),
        );
        assert!(
            report.contains(
                "- the stylesheet `https://fonts.example.com/map.css` is on an origin that the panel's Content \
                 Security Policy doesn't allow"
            ),
            "{report}"
        );
        assert!(
            report.contains("- the stylesheet `build/relative.css` isn't a path"),
            "{report}"
        );
        assert!(!report.contains("/build/print.css"), "{report}");
        let allowed = Panel::new(any_user::<User>)
            .content_security_policy(crate::csp::Directive::StyleSrc, ["https://fonts.example.com"])
            .stylesheet("https://fonts.example.com/map.css");
        assert_eq!(boot_report(allowed), "");
    }

    #[test]
    fn a_modules_stylesheets_follow_halogens_and_the_panels_come_last() {
        let panel = Panel::new(any_user::<User>)
            .renderer::<Fixture>()
            .stylesheet("https://fonts.example.com/map.css")
            .asset_module(AssetModule::new(CustomElements, "/build/elements.js").stylesheets(["/build/elements.css"]));
        let urls: Vec<String> = panel
            .stylesheets()
            .into_iter()
            .map(|stylesheet| match stylesheet {
                Stylesheet::Public(file) => file.url().to_owned(),
                Stylesheet::External(url) => url.into_owned(),
                Stylesheet::Embedded { path, .. } => path.to_owned(),
            })
            .collect();
        assert_eq!(urls, ["/build/elements.css", "https://fonts.example.com/map.css"]);
    }

    #[test]
    fn the_page_links_a_stylesheet_that_two_modules_ship_once() {
        let kit = || Stylesheet::new("https://cdn.example.com/kit.css".into());
        let links = stylesheet_links(&[kit(), Stylesheet::new("https://cdn.example.com/map.css".into()), kit()]);
        assert_eq!(
            links,
            r#"<link rel="stylesheet" href="https://cdn.example.com/kit.css"><link rel="stylesheet" href="https://cdn.example.com/map.css">"#
        );
    }

    #[test]
    fn a_plugin_of_custom_elements_or_of_no_component_conforms_on_any_renderer() {
        assert_plugin_conforms::<User, Fixture>(Reports::<Elements>::default());
        assert_plugin_conforms::<User, Other>(Reports::<Elements>::default());
        assert_plugin_conforms::<User, Fixture>(SchemaOnly);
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

    const SECURITY_SETTINGS: [&str; 5] = [
        "guest_access",
        "allow_public_files_disk",
        "without_history_encryption",
        "without_session_lock",
        "content_security_policy_report_only",
    ];

    fn loosened(panel: Panel<User>) -> Panel<User> {
        panel
            .guest_access()
            .allow_public_files_disk()
            .without_history_encryption()
            .without_session_lock()
            .content_security_policy_report_only()
    }

    #[test]
    fn a_plugin_that_loosens_a_security_setting_fails_the_boot_whatever_the_host_sets() {
        #[derive(Default)]
        struct Loosens;
        impl Plugin<User> for Loosens {
            const ID: &'static str = "loosens";
            const SCHEMA: u32 = schema::VERSION;
            type Config = ();

            fn register(&self, panel: Panel<User>, _config: &()) -> Panel<User> {
                loosened(panel)
            }
        }
        let report = boot_report(Panel::new(any_user::<User>).plugin::<Loosens>());
        for setting in SECURITY_SETTINGS {
            assert!(
                report.contains(&format!(
                    "- the `loosens` plugin: it sets `{setting}`, which only the host may set"
                )),
                "{report}"
            );
        }
        let report = boot_report(loosened(Panel::new(any_user::<User>)));
        assert!(!report.contains("which only the host may set"), "{report}");
    }

    #[derive(Default)]
    struct ReportsConfig {
        #[expect(dead_code, reason = "a setting that the plugin reads")]
        status: u16,
    }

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

    #[test]
    fn a_plugin_whose_section_the_application_has_not_set_fails_the_boot() {
        let panel = Panel::new(any_user::<User>)
            .renderer::<Fixture>()
            .plugin::<Configured>();
        let error = panel.with_plugins(Some(&Config::default())).check().unwrap_err();
        assert!(
            error
                .to_string()
                .contains("the `configured` plugin: its config section `ReportsConfig` isn't set"),
            "{error}"
        );
        assert!(panel.with_plugins(None).check().is_ok());

        // A plugin without settings needs no section.
        let panel = Panel::new(any_user::<User>).renderer::<Fixture>().plugin::<Reports>();
        assert!(panel.with_plugins(Some(&Config::default())).check().is_ok());
    }

    fn application() -> laravel::Application {
        laravel::Application::configure()
            .for_testing(env!("CARGO_MANIFEST_DIR"))
            .create()
    }

    #[laravel::test(app = application)]
    fn assert_panel_boots_reads_the_applications_sections_as_the_boot_does(_app: laravel::Application) {
        let configured = Panel::new(any_user::<User>)
            .renderer::<Fixture>()
            .plugin::<Configured>();
        let panic = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            crate::testing::assert_panel_boots(&configured);
        }))
        .expect_err("the panel boots");
        let report = panic.downcast::<String>().expect("the report");
        assert!(
            report.contains("the `configured` plugin: its config section `ReportsConfig` isn't set"),
            "{report}"
        );
        // A plugin without settings needs no section.
        crate::testing::assert_panel_boots(
            &Panel::new(any_user::<User>)
                .renderer::<Fixture>()
                .plugin::<SchemaOnly>(),
        );
    }

    #[test]
    fn a_module_that_the_panel_cannot_serve_or_hash_fails_the_boot() {
        const BUNDLE: Embedded = laravel::embed!("resources/views");
        let problems = |module: AssetModule| module.problems();
        assert!(problems(AssetModule::new(Fixture, "/build/reports.js")).is_empty());
        assert!(problems(AssetModule::embedded(Fixture, "reports", BUNDLE, "app.html")).is_empty());
        for url in [
            "https://cdn.example.com/reports.js",
            "//cdn.example.com/reports.js",
            "/build/reports.js?v=2",
        ] {
            assert!(
                problems(AssetModule::new(Fixture, url))[0].contains("isn't a path of the public directory"),
                "{url}"
            );
        }
        for namespace in ["halogen", "halogen-fixture", "halogen-other", "vendor/reports", ""] {
            let problem = &problems(AssetModule::embedded(CustomElements, namespace, BUNDLE, "app.html"))[0];
            assert!(problem.contains("isn't a plain name of its own"), "{problem}");
        }
        let problem = &problems(AssetModule::embedded(
            RendererId("My Renderer"),
            "reports",
            BUNDLE,
            "app.html",
        ))[0];
        assert!(
            problem.contains("is written for the renderer `My Renderer`, whose ID isn't a plain name"),
            "{problem}"
        );
        let problem = &problems(AssetModule::embedded(Fixture, "reports", BUNDLE, "reports.js"))[0];
        assert!(
            problem.contains("`reports/reports.js` isn't in its bundle"),
            "{problem}"
        );

        let app = App::default();
        let problem = AssetModule::new(Fixture, "/build/missing-module.js").file_problem(&app);
        assert!(problem.is_some_and(|problem| problem.contains("isn't in the public directory")));
        assert_eq!(
            AssetModule::embedded(Fixture, "reports", BUNDLE, "app.html").file_problem(&app),
            None
        );
    }

    fn built(manifest: &'static str, module: &'static str) -> impl Fn(&str) -> Option<Vec<u8>> {
        move |path: &str| {
            let contents = match path {
                "build/extensions/extensions.js" => module,
                "build/extensions/manifest.json" => manifest,
                "redirects/redirects.js" => "import './redirects-notice.js';",
                _ => return None,
            };
            Some(contents.as_bytes().to_vec())
        }
    }

    const MANIFEST: &str = r#"{
        "resources/js/extensions.ts": {
            "file": "extensions.js", "name": "extensions", "src": "resources/js/extensions.ts", "isEntry": true,
            "imports": ["_shared-B1x2.js"],
            "dynamicImports": ["resources/js/halogen/calendar.ts", "resources/js/halogen/map.ts"]
        },
        "_shared-B1x2.js": { "file": "shared-B1x2.js", "name": "shared" },
        "_tiles-C3y4.js": { "file": "tiles-C3y4.js", "name": "tiles", "imports": ["_shared-B1x2.js"] },
        "resources/js/halogen/calendar.ts": {
            "file": "calendar-D5z6.js", "name": "calendar", "src": "resources/js/halogen/calendar.ts",
            "isDynamicEntry": true, "imports": ["_shared-B1x2.js"]
        },
        "resources/js/halogen/map.ts": {
            "file": "map-E7w8.js", "name": "map", "src": "resources/js/halogen/map.ts",
            "isDynamicEntry": true, "imports": ["_shared-B1x2.js"], "dynamicImports": ["_tiles-C3y4.js"]
        }
    }"#;

    #[test]
    fn a_modules_manifest_names_each_chunk_it_loads_once_under_its_directory() {
        let files = ModuleFiles::read("build/extensions/extensions.js", built(MANIFEST, "export {};")).unwrap();
        assert_eq!(
            files.chunks,
            [
                "build/extensions/shared-B1x2.js",
                "build/extensions/calendar-D5z6.js",
                "build/extensions/map-E7w8.js",
                "build/extensions/tiles-C3y4.js",
            ]
        );
        assert_eq!(
            files.preloads,
            ["build/extensions/shared-B1x2.js"],
            "the static imports alone"
        );
    }

    #[test]
    fn a_modules_version_follows_its_file_and_its_manifest() {
        let version = |manifest, module| {
            ModuleFiles::read("build/extensions/extensions.js", built(manifest, module))
                .unwrap()
                .version
                .expect("a version")
        };
        let renamed = MANIFEST.replace("calendar-D5z6.js", "calendar-F9v0.js");
        let renamed: &'static str = renamed.leak();
        assert_eq!(version(MANIFEST, "export {};"), version(MANIFEST, "export {};"));
        assert_ne!(version(MANIFEST, "export {};"), version(MANIFEST, "export { a };"));
        assert_ne!(
            version(MANIFEST, "export {};"),
            version(renamed, "export {};"),
            "a chunk's change renames it"
        );
    }

    #[test]
    fn a_module_without_a_manifest_is_one_file() {
        let files = ModuleFiles::read("redirects/redirects.js", built(MANIFEST, "")).unwrap();
        assert_eq!(files.version, Some(content_hash(b"import './redirects-notice.js';")));
        assert!(files.chunks.is_empty() && files.preloads.is_empty(), "{files:?}");
        assert_eq!(
            ModuleFiles::read("build/missing.js", built(MANIFEST, "")),
            Ok(ModuleFiles::default())
        );
    }

    #[test]
    fn a_manifest_without_the_modules_entry_fails_the_boot() {
        let other = MANIFEST.replace("\"file\": \"extensions.js\"", "\"file\": \"app.js\"");
        let other: &'static str = other.leak();
        assert_eq!(
            ModuleFiles::read("build/extensions/extensions.js", built(other, "")),
            Err("has a `manifest.json` beside it with no entry whose file is `extensions.js`".to_owned())
        );
        assert_eq!(
            ModuleFiles::read("build/extensions/extensions.js", built("[]", "")),
            Err("has a `manifest.json` beside it that isn't a Vite manifest".to_owned())
        );

        // An embedded module that its bundle's manifest doesn't build, such as one of its chunks.
        const EXTENSIONS: Embedded = laravel::embed!("tests/support/renderer/extensions");
        let problems = AssetModule::embedded(Fixture, "extensions", EXTENSIONS, "shared-B1x2.js").problems();
        assert_eq!(
            problems,
            [
                "the asset module `extensions/shared-B1x2.js` has a `manifest.json` beside it with no entry whose file \
                 is `shared-B1x2.js`: build it with the renderer's `extensions.vite.config`, which writes the \
                 module's own manifest beside it"
            ]
        );
        assert!(
            AssetModule::embedded(Fixture, "extensions", EXTENSIONS, "extensions.js")
                .problems()
                .is_empty()
        );
    }

    #[test]
    fn an_incomplete_build_fails_the_boot() {
        let unlisted = MANIFEST.replace(
            r#""_tiles-C3y4.js": { "file": "tiles-C3y4.js", "name": "tiles", "imports": ["_shared-B1x2.js"] },"#,
            "",
        );
        let unlisted: &'static str = unlisted.leak();
        assert_eq!(
            ModuleFiles::read("build/extensions/extensions.js", built(unlisted, "")),
            Err("has a `manifest.json` beside it with no chunk `_tiles-C3y4.js`, which the module loads".to_owned())
        );

        let files = ModuleFiles::read("build/extensions/extensions.js", built(MANIFEST, "")).unwrap();
        assert_eq!(
            files.missing_chunk(|chunk| chunk != "build/extensions/tiles-C3y4.js"),
            Some(
                "has a `manifest.json` beside it that lists `build/extensions/tiles-C3y4.js`, which isn't there"
                    .to_owned()
            )
        );
        assert_eq!(files.missing_chunk(|_| true), None);
    }
}
