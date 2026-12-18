//! The Media library plugin of Halogen panels.

use halogen::{AssetModule, CustomElements, HookComponent, Panel, PanelId, PanelUser, Plugin, RenderHook};
use laravel::config::{Config, Env, Section};
use laravel::container::Registrar;
use laravel::embed::Embedded;
use laravel::foundation::{Providers, ServiceProvider};
use serde::Serialize;

/// The settings of the Media library plugin: each field reads the environment variable that its
/// `#[env(..)]` names, such as `#[env("MEDIA_LIBRARY_ENABLED", default = true)]`.
#[derive(Clone, Section)]
pub struct MediaLibraryConfig {}

/// The plugin's asset module and the files it imports, which the crate embeds, so that an
/// application needs no copy of them in `public`. The panel serves them at `/vendor/example/`.
const BUNDLE: Embedded = laravel::embed!("dist");

// The plugin's tables, whose migrations `migrate` runs with the application's, in the order of their names.
laravel::db::migrations!(fn migrations = "database/migrations");

/// What the Media library plugin registers in the application beyond its panels, as any package's
/// service provider does. The panel that adds the plugin brings it.
pub struct MediaLibraryServiceProvider;

impl ServiceProvider for MediaLibraryServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);
    }

    fn register(&self, app: &mut Registrar) {
        app.migrations().add(migrations());
    }
}

/// What the Media library plugin adds to any panel `P` whose users are `U`: resources, pages, navigation
/// items, render hooks and asset modules, with the panel's own builder methods. Its fields hold what
/// the application sets in code for each panel, through setters of the plugin's own.
#[derive(Default)]
pub struct MediaLibrary;

impl<U: PanelUser, P: PanelId> Plugin<U, P> for MediaLibrary {
    const ID: &'static str = "example";
    // The schema version that the bundle in `dist` was built for, which its asset module lists too.
    const SCHEMA: u32 = 1;
    const VERSION: Option<&'static str> = Some(env!("CARGO_PKG_VERSION"));
    // Where `assert_plugin_conforms` reads the components' props schemas, in an application's tests as in the crate's.
    const MANIFEST_DIR: Option<&'static str> = Some(env!("CARGO_MANIFEST_DIR"));
    type Config = MediaLibraryConfig;

    fn providers(&self, providers: &mut Providers) {
        providers.add(MediaLibraryServiceProvider);
    }

    fn register(&self, panel: Panel<U, P>, _config: &MediaLibraryConfig) -> Panel<U, P> {
        panel
            .render_hook::<MediaLibraryNotice>(RenderHook::SidebarNavEnd, MediaLibraryNoticeProps {})
            .asset_module(
                AssetModule::embedded(CustomElements, "example", BUNDLE, "example.js")
                    .components([MediaLibraryNotice::COMPONENT])
                    .schema(1),
            )
    }
}

/// What `MediaLibraryNotice` receives as `props`, which
/// `resources/js/halogen/media-library-notice.schema.json` describes.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MediaLibraryNoticeProps {}

/// The Media library plugin's notice at the end of the sidebar's navigation, a custom element of the plugin's
/// module, which every renderer hosts.
pub struct MediaLibraryNotice;

impl HookComponent for MediaLibraryNotice {
    const COMPONENT: &'static str = "MediaLibraryNotice";
    type Props = MediaLibraryNoticeProps;
}
