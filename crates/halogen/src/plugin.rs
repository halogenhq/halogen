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
//! pub struct Redirects;
//!
//! impl Plugin<User> for Redirects {
//!     const ID: &'static str = "redirects";
//!     const SCHEMA: u32 = halogen::schema::VERSION;
//!     type Config = RedirectsConfig;
//!
//!     fn register(&self, panel: Panel<User>, config: &RedirectsConfig) -> Panel<User> {
//!         panel
//!             .resource(RedirectResource::new())
//!             .render_hook::<RedirectsNotice>(RenderHook::SidebarNavEnd, RedirectsNoticeProps { status: config.status })
//!             .asset_module(AssetModule::embedded("redirects", laravel::embed!("dist"), "redirects.js").components(["RedirectsNotice"]))
//!     }
//! }
//!
//! Panel::new(AdminPolicy::view_panel).plugin(Redirects)
//! ```
//!
//! The panel registers its plugins as it registers itself, once the application's configuration is
//! final, so that each one receives its section. Its boot then fails, naming the plugin, when the
//! plugin was built for another schema version, when two plugins share an ID, when one of its slugs
//! is another resource's or page's, and when it renders a component that none of its asset modules
//! lists. [`assert_plugin_conforms`](crate::testing::assert_plugin_conforms) runs the same checks in
//! a test.

use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::{Arc, OnceLock};

use laravel::config::Config;
use laravel::config::app::App;
use laravel::embed::Embedded;

use crate::Panel;
use crate::boot::short_name;

/// A plugin of panels whose users are `U`: what it adds to a panel, under its own ID.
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
/// The page loads the module at a URL that carries its content hash as `?id=`, and the hash is part of
/// the panel's Inertia version, so that a deploy that changes the module reloads the pages that the
/// browsers have open, as one that changes Halogen's own bundle does.
#[derive(Debug, Clone)]
pub struct AssetModule {
    pub(crate) source: Source,
    pub(crate) components: Vec<&'static str>,
    pub(crate) pages: Vec<&'static str>,
}

/// Where an asset module's file is.
#[derive(Debug, Clone)]
pub(crate) enum Source {
    /// A file of the application's `public` directory, at its URL path, with its content hash once
    /// read.
    Public {
        url: &'static str,
        hash: Arc<OnceLock<Option<String>>>,
    },
    /// A file of a plugin's bundle, which the panel serves at `/vendor/{namespace}/{path}`.
    Embedded {
        namespace: &'static str,
        files: Embedded,
        path: &'static str,
    },
}

impl AssetModule {
    /// The module at `url`, a file of the application's `public` directory such as
    /// `/build/halogen-extensions.js`, with an empty manifest. The panel reads the file for its
    /// content hash, once, or with `APP_DEBUG` on each request, and fails to boot when there is none.
    pub fn new(url: &'static str) -> Self {
        Self::of(Source::Public {
            url,
            hash: Arc::default(),
        })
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

    /// The module's URL, with its content hash as `?id=`, and the hash: the embedded file's, or the
    /// public file's, which is read once unless the application runs in debug mode. A public file
    /// that can't be read has neither.
    pub(crate) fn versioned(&self) -> (String, Option<String>) {
        match &self.source {
            Source::Embedded { namespace, path, .. } => {
                let url = laravel::url::vendor_asset(namespace, path);
                let hash = url.split_once("?id=").map(|(_, hash)| hash.to_owned());
                (url, hash)
            }
            Source::Public { url, hash } => {
                let config = laravel::config();
                let read = || {
                    std::fs::read(config.app.public_path(url.trim_start_matches('/')))
                        .ok()
                        .map(|bytes| content_hash(&bytes))
                };
                let hash = match config.app.debug {
                    true => read(),
                    false => hash.get_or_init(read).clone(),
                };
                match hash {
                    Some(hash) => (format!("{url}?id={hash}"), Some(hash)),
                    None => ((*url).to_owned(), None),
                }
            }
        }
    }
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
fn content_hash(contents: &[u8]) -> String {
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

#[cfg(test)]
mod tests {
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
    /// module that lists `components` and `pages`.
    struct Reports {
        components: &'static [&'static str],
        pages: &'static [&'static str],
    }

    impl Plugin<User> for Reports {
        const ID: &'static str = "reports";
        const SCHEMA: u32 = schema::VERSION;
        type Config = ();

        fn register(&self, panel: Panel<User>, _config: &()) -> Panel<User> {
            panel
                .custom_page::<ReportsPage>()
                .render_hook::<Notice>(RenderHook::SidebarNavEnd, ())
                .asset_module(
                    AssetModule::new("/build/reports.js")
                        .components(self.components.iter().copied())
                        .pages(self.pages.iter().copied()),
                )
        }
    }

    const REPORTS: Reports = Reports {
        components: &["Notice"],
        pages: &["Reports"],
    };

    /// A plugin of the same ID as [`Reports`].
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
        let panel = Panel::new(any_user::<User>).plugin(REPORTS);
        assert!(panel.pages.is_empty(), "the plugin registers with the panel");
        let panel = panel.with_plugins(None);
        assert_eq!(panel.pages.len(), 1);
        assert!(matches!(
            panel.asset_modules[..],
            [AssetModule {
                source: Source::Public {
                    url: "/build/reports.js",
                    ..
                },
                ..
            }]
        ));
        assert_eq!(panel.render_hooks[0].component, "Notice");
        assert!(panel.check().is_ok());
    }

    #[test]
    fn a_plugin_for_another_schema_version_fails_the_boot() {
        let report = boot_report(Panel::new(any_user::<User>).plugin(Stale));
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
        let report = boot_report(Panel::new(any_user::<User>).plugin(REPORTS).plugin(OtherReports));
        assert!(
            report.contains("the plugins Reports and OtherReports share the ID `reports`: give each its own"),
            "{report}"
        );
        let report = boot_report(Panel::new(any_user::<User>).plugin(REPORTS).plugin(REPORTS));
        assert!(
            report.contains("the `reports` plugin (Reports) is added twice"),
            "{report}"
        );
    }

    #[test]
    fn a_plugins_slug_that_the_panel_has_fails_the_boot() {
        let panel = Panel::new(any_user::<User>)
            .custom_page::<ReportsPage>()
            .plugin(REPORTS);
        let report = boot_report(panel);
        assert!(
            report.contains("ReportsPage and ReportsPage of the `reports` plugin share the slug `reports`"),
            "{report}"
        );
    }

    #[test]
    fn a_component_that_no_module_of_the_plugin_lists_fails_the_boot() {
        let report = boot_report(Panel::new(any_user::<User>).plugin(Reports {
            components: &[],
            pages: &["Reports"],
        }));
        assert!(
            report.contains(
                "the `reports` plugin's render hook `sidebarNavEnd` renders the component `Notice`, which none \
                 of the plugin's asset modules lists"
            ),
            "{report}"
        );
        assert!(!report.contains("`Reports`"), "{report}");

        let report = boot_report(Panel::new(any_user::<User>).plugin(Reports {
            components: &["Notice"],
            pages: &[],
        }));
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
        struct Unlinked;
        impl Plugin<User> for Unlinked {
            const ID: &'static str = "unlinked";
            const SCHEMA: u32 = schema::VERSION;
            type Config = ();

            fn register(&self, panel: Panel<User>, _config: &()) -> Panel<User> {
                panel.navigation_item(NavigationItem::new("Nowhere"))
            }
        }
        let report = boot_report(Panel::new(any_user::<User>).plugin(Unlinked));
        assert!(
            report.contains("- the `unlinked` plugin: a navigation item has no URL"),
            "{report}"
        );
    }

    #[test]
    fn a_plugin_whose_section_the_application_has_not_set_fails_the_boot() {
        #[derive(Default)]
        struct ReportsConfig;
        struct Configured;
        impl Plugin<User> for Configured {
            const ID: &'static str = "configured";
            const SCHEMA: u32 = schema::VERSION;
            type Config = ReportsConfig;

            fn register(&self, panel: Panel<User>, _config: &ReportsConfig) -> Panel<User> {
                panel
            }
        }
        let panel = Panel::new(any_user::<User>).plugin(Configured);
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
}
