---
title: Package and publish a plugin
description: Package a plugin for other applications, embed its assets, discover its settings and check its schema contract before publishing.
type: how-to
related:
  - plugins/build
  - plugins/reference
  - extending/custom-elements
  - getting-started/compatibility
  - testing/extensions
prerequisites:
  - plugins/build
---

Distribute a plugin as a crate carrying its declarations, configuration discovery and built assets. Build and test the feature in an application using [Build a plugin](build.md) before packaging it.

## Generate the crate

```shell
laravel make:halogen-plugin MaintenanceBanner --crate --element
```

The command creates `packages/maintenance-banner` with a Cargo manifest, library declaration and embedded custom-element assets. It prints the path dependency, provider and panel registrations to add. Develop against a consuming application so configuration and deployed files are exercised together.

## Make it a plugin of any panel

A maintenance banner can depend on the panel interfaces rather than Shop's models:

```rust,standalone_crate {title="packages/maintenance-banner/src/lib.rs"}
# const BUNDLE: laravel::embed::Embedded =
#     laravel::embed!("src/admin/plugins/stock_alerts/dist");
use halogen::{
    AssetModule, CustomElements, HookComponent, Panel, PanelId, Plugin, RenderHook,
};
use laravel::auth::Authenticatable;
use laravel::config::Section;
use serde::Serialize;

const MODULE: &str = "maintenance-banner.js";

/// Settings supplied by each deployment.
#[derive(Clone, Section)]
pub struct MaintenanceBannerConfig {
    /// An absent message hides the banner.
    #[env("MAINTENANCE_BANNER")]
    pub message: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MaintenanceBannerProps {
    pub message: String,
}

pub struct Banner;

impl HookComponent for Banner {
    const COMPONENT: &'static str = "MaintenanceBannerNotice";
    type Props = MaintenanceBannerProps;
}

/// A banner above each signed-in page's heading.
#[derive(Default)]
pub struct MaintenanceBanner;

impl<U: Authenticatable + Serialize, P: PanelId> Plugin<U, P> for MaintenanceBanner {
    const ID: &'static str = "maintenance-banner";
    // This version describes the prebuilt assets embedded in the crate.
    const SCHEMA: u32 = 1;
    type Config = MaintenanceBannerConfig;

    fn register(
        &self,
        panel: Panel<U, P>,
        config: &MaintenanceBannerConfig,
    ) -> Panel<U, P> {
        let module =
            AssetModule::embedded::<CustomElements>("maintenance-banner", BUNDLE, MODULE)
                .components([Banner::COMPONENT])
                .stylesheets(["maintenance-banner.css"])
                .schema(1);
        match &config.message {
            Some(message) => panel
                .render_hook::<Banner>(
                    RenderHook::ContentBefore,
                    MaintenanceBannerProps { message: message.clone() },
                )
                .asset_module(module),
            None => panel,
        }
    }
}
# fn main() {}
```

Keep the real `BUNDLE` as `laravel::embed!("dist")` in the package. The standalone example's hidden setup supplies files only for compilation. `Plugin<U, P>` accepts compatible users and panel identities. An absent message registers neither hook nor module.

## Package the browser assets

Implement the banner using Shared's [custom-element guide](../../shared/custom-elements.md). Register `MaintenanceBannerNotice`, matching the typed hook declaration and module manifest. Include the declared CSS file and all relative imports in `dist`.

One browser contract can serve several backend packages. Keep their plugin ID, configuration names, component names and schema version aligned when publishing another edition's package.

## Discover the plugin's settings

A library supplies a provider for configuration discovery:

```rust,standalone_crate {title="packages/maintenance-banner/src/lib.rs"}
use laravel::config::{Config, Env};
use laravel::foundation::ServiceProvider;

/// The application registers this provider in `with_providers`.
pub struct MaintenanceBannerServiceProvider;

impl ServiceProvider for MaintenanceBannerServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);
    }
}
# fn main() {}
```

The consumer registers it in application providers, then registers the plugin on each panel. Missing required config fails startup with the section's name. Configuration discovery belongs to the provider; `Plugin::register` receives the resolved values.

## Ship the bundle in the crate

Commit embedded output and include it in the Cargo archive. An explicit package include list must cover source, `dist`, README and license. Inspect the archive with `cargo package --list` before publishing.

Plain JavaScript elements can ship directly. Built renderer components must include every emitted chunk and preserve shared import-map externals. Publish an npm package when consumers need its frontend exports, with compatible core and renderer peer dependencies.

## Pin the schema version

Declare literal bundle schema numbers in `SCHEMA` and every module. A mismatch stops boot:

```text
the `maintenance-banner` plugin (MaintenanceBanner) was built for schema version 1, but this Halogen's is version 2: update it to a release built for version 2
```

A dependency declaration selects compatible Halogen releases:

```toml {title="packages/maintenance-banner/Cargo.toml"}
[dependencies]
halogen = "0.2"
```

The schema version is a separate integer from the crate version. Recompiling a crate against another contract doesn't rewrite its prebuilt browser assets. Rebuild and verify those assets before declaring another schema.

## Check conformance in CI

Check default registration and configurations that activate conditional features. Use `assert_plugin_conforms::<User, Plugin, Renderer>()` for structural conformance and `assert_panel_boots` for the application's configured panel. Async boot and public-file checks need real application startup.

Validate serialized props against their `.schema.json`; browser behavior uses [frontend conformance](../../shared/frontend-conformance.md). Test compatible dependency versions and every claimed renderer. Tenant resources need an example application with the relevant ownership configuration.

## Publish

Validate the package before uploading it:

```shell
cargo publish --dry-run
cargo publish
```

The README needs installation, provider and panel registration, settings, schema compatibility and supported renderers. Use a stable plugin ID and describe which backend editions have packages. Consumer installation is covered in [Install and configure a plugin](install.md).

## See also

- Reference: [Plugin registration and lifecycle](reference.md)
- Reference: [Asset modules](../extending/asset-modules.md)
- Explanation: [Plugins](index.md)
- Testing: [Test server extensions](../testing/extensions.md)
