---
title: Publish a plugin
description: Package a plugin for other applications, embed its assets, discover its settings and check its schema contract before publishing.
type: how-to
related:
  - extending/build-a-plugin
  - extending/plugin-reference
  - extending/custom-elements
  - project/versions
  - testing/extensions
prerequisites:
  - extending/build-a-plugin
---

Package a plugin as a crate that other applications can install, with embedded assets and support for their user and panel types.

Before you start: [Build a plugin](build-a-plugin.md) covers an application-local plugin. This guide packages a maintenance banner whose message comes from the deployment environment.

## Generate the crate

```shell
laravel make:halogen-plugin MaintenanceBanner --crate --element
```

| File | What it is |
|---|---|
| `packages/maintenance-banner/Cargo.toml` | The crate, depending on `halogen`, `laravel-rust` and `serde` at the versions the application uses |
| `packages/maintenance-banner/src/lib.rs` | The plugin of any panel, its config section and the service provider that discovers it |
| `packages/maintenance-banner/dist/maintenance-banner.js` | The asset module, which registers the plugin's custom elements |
| `packages/maintenance-banner/dist/maintenance-banner-notice.js` | A first custom element |
| `tests/maintenance_banner_plugin.rs` | The application's test that the plugin conforms |

The command prints the remaining integration steps: add the path dependency, register the service provider in `src/app.rs`, and add `.plugin::<maintenance_banner::MaintenanceBanner>()` to the panel. Develop against an application before moving the package to its own repository.

Custom elements let the plugin run across renderers. A plugin using framework components instead needs a module for every renderer it supports.

## Make it a plugin of any panel

Keep the generated `use laravel::embed::Embedded;` and `const BUNDLE: Embedded = laravel::embed!("dist");` before the following declaration in `src/lib.rs`:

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

/// The banner's settings, which each deploy sets.
#[derive(Clone, Section)]
pub struct MaintenanceBannerConfig {
    /// What the banner says, such as "Checkout pauses at 22:00 UTC." No banner when
    /// unset.
    #[env("MAINTENANCE_BANNER")]
    pub message: Option<String>,
}

#[derive(Serialize, halogen::TS)]
#[ts(
    crate = "halogen::ts_rs",
    export,
    export_to = "../resources/js/halogen/maintenance-banner-notice.gen.ts"
)]
#[serde(rename_all = "camelCase")]
pub struct MaintenanceBannerProps {
    pub message: String,
}

pub struct Banner;

impl HookComponent for Banner {
    const COMPONENT: &'static str = "MaintenanceBannerNotice";
    type Props = MaintenanceBannerProps;
}

/// A banner above every page's heading, for every user of the panel.
#[derive(Default)]
pub struct MaintenanceBanner;

impl<U: Authenticatable + Serialize, P: PanelId> Plugin<U, P> for MaintenanceBanner {
    const ID: &'static str = "maintenance-banner";
    // The schema version that the bundle in `dist` was built for, which its module lists.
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

`Plugin<U, P>` supports any compatible user type and panel ID. It doesn't depend on Shop's models or resources. When `MAINTENANCE_BANNER` is set, the plugin adds the hook and module; otherwise it adds neither.

`embed!` resolves its path from the crate root. The application binary carries the assets, served under `/vendor/maintenance-banner/`.

## Write the banner's assets

Read the message from the hook's `props` property and render it in light DOM:

```js {title="packages/maintenance-banner/dist/maintenance-banner-notice.js"}
/** @typedef {import('@halogenhq/core').HalogenHookElement<import('../resources/js/halogen/maintenance-banner-notice.gen').MaintenanceBannerProps>} Hook */
class MaintenanceBannerNotice extends HTMLElement {
    /** @type {Hook['props'] | undefined} */
    #props;

    /** @param {Hook['props']} props */
    set props(props) {
        this.#props = props;
        this.#render();
    }

    connectedCallback() {
        this.#render();
    }

    #render() {
        if (!this.isConnected || !this.#props) return;
        const banner = document.createElement('p');
        banner.className = 'maintenance-banner';
        banner.textContent = this.#props.message;
        this.replaceChildren(banner);
    }
}

customElements.define('maintenance-banner-notice', MaintenanceBannerNotice);
```

Register the name declared by `Banner::COMPONENT`:

```js {title="packages/maintenance-banner/dist/maintenance-banner.js"}
import { registerHalogenElement } from '@halogenhq/core/registry';

registerHalogenElement(
    'MaintenanceBannerNotice',
    'maintenance-banner-notice',
    () => import('./maintenance-banner-notice.js'),
);
```

Include the stylesheet listed in the Rust module:

```css {title="packages/maintenance-banner/dist/maintenance-banner.css"}
.maintenance-banner {
    padding: 0.75rem 1rem;
    color: var(--warning-text);
    background: var(--warning-subtle);
    border: 1px solid var(--warning);
    border-radius: var(--radius);
}
```

Set `MAINTENANCE_BANNER="Checkout pauses at 22:00 UTC."` in the application's environment to show the message above signed-in pages. Export the Rust props before checking the element's JSDoc types.

## Discover the plugin's settings

A library crate's sections require discovery through its service provider:

```rust,standalone_crate {title="packages/maintenance-banner/src/lib.rs"}
use laravel::config::{Config, Env};
use laravel::foundation::ServiceProvider;

/// Discovers the plugin's config section. The application adds it with
/// `providers.add(maintenance_banner::MaintenanceBannerServiceProvider)`.
pub struct MaintenanceBannerServiceProvider;

impl ServiceProvider for MaintenanceBannerServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);
    }
}
# fn main() {}
```

The application adds `MaintenanceBannerServiceProvider` in `with_providers`. If the config section is absent, plugin registration reports its name and refuses startup. [Laravel for Rust's packages guide](https://laravel.com/rust/docs/0.x/packages.md) describes provider registration.

## Ship the bundle in the crate

Commit every embedded file in `dist`. Keep the directory out of `.gitignore`, and include it in any explicit Cargo package file list, for example `include = ["/src", "/dist", "/README.md", "/LICENSE.md"]`.

Run `cargo package --list` from the plugin crate to inspect the archive contents. The [Cargo Book](https://doc.rust-lang.org/cargo/reference/publishing.html) describes packaging and publication limits.

Plain JavaScript elements can ship directly. Framework components need a build into `dist`; [Build React components into the plugin](build-a-plugin.md#build-react-components-into-the-plugin) shows the shared externals.

An npm package is needed only when applications compose the plugin's components in their own frontend code. Declare core and the relevant renderer package as peer dependencies compatible with the crate, so application builds share those packages.

## Pin the schema version

Use literal schema numbers for `SCHEMA` and every module's `schema(n)`. They describe the schema implemented by the prebuilt assets. A mismatch stops startup:

```text
the `maintenance-banner` plugin (MaintenanceBanner) was built for schema version 1, but this Halogen's is version 2: update it to a release built for version 2
```

Use a caret dependency such as `halogen = "0.1"`, following [Version support](../project/versions.md). For each supported schema, build assets against matching core types and declare that schema in Rust. Document the supported Halogen releases in the plugin's README.

## Check conformance in CI

Test the default configuration and a configuration that enables the banner:

```rust,no_run,test_harness {title="packages/maintenance-banner/tests/conformance.rs"}
# mod maintenance_banner {
#     #[derive(Clone, laravel::config::Section)]
#     pub struct MaintenanceBannerConfig { pub message: Option<String> }
#     #[derive(Default)]
#     pub struct MaintenanceBanner;
#     impl<U: laravel::auth::Authenticatable + serde::Serialize, P: halogen::PanelId>
#         halogen::Plugin<U, P> for MaintenanceBanner
#     {
#         const ID: &'static str = "maintenance-banner";
#         const SCHEMA: u32 = 1;
#         type Config = MaintenanceBannerConfig;
#         fn register(&self, panel: halogen::Panel<U, P>, _: &MaintenanceBannerConfig) -> halogen::Panel<U, P> {
#             panel
#         }
#     }
# }
use halogen::testing::{assert_panel_boots, assert_plugin_conforms};
use halogen::{Panel, Plugin};
use halogen_react::React;
use laravel::auth::Authenticatable;
use laravel::hash::PasswordHash;
use maintenance_banner::{MaintenanceBanner, MaintenanceBannerConfig};
use serde::Serialize;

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

#[test]
fn the_maintenance_banner_conforms() {
    assert_plugin_conforms::<User, MaintenanceBanner, React>();
}

#[test]
fn the_configured_banner_passes_the_panel_checks() {
    let panel = MaintenanceBanner.register(
        Panel::<User>::new(halogen::any_user).renderer::<React>(),
        &MaintenanceBannerConfig {
            message: Some("Checkout pauses at 22:00 UTC.".into()),
        },
    );
    assert_panel_boots(&panel);
}
```

`assert_plugin_conforms` checks a standalone admin panel with default configuration, including schema round trips for resources and hooks. With `message: None`, it doesn't exercise the banner module. The second test supplies a message and checks the resulting panel.

These helpers check structure; they don't run async plugin boot hooks or inspect public files. Keep an application startup test for those checks. Run CI against the minimum permitted Halogen version and the latest compatible release, with `halogen-react` as a dev-dependency for these tests.

A plugin adding resources must declare their [tenant ownership or sharing rules](../panels/tenancy.md). A generic plugin can use `without_tenant_scope` for shared records, or a [record store](../resources/record-stores.md) handling the request's tenant. Check tenant-owned resources in an example application whose panel configures that tenant.

## Publish

From the plugin crate's root, validate the package before uploading:

```shell
cargo publish --dry-run
cargo publish
```

Choose a descriptive crate name and a stable plugin ID. The README should give installation steps, provider and panel registrations, environment variables and compatible Halogen releases.

## See also

- Reference: [`Plugin`](plugin-reference.md)
- How-to: [Build a plugin](build-a-plugin.md)
- Reference: [Version support](../project/versions.md)
- Testing: [Test plugins, stores and renderers](../testing/extensions.md)
