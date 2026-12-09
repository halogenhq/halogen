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

Ship a plugin that other applications install with `cargo add`. Its crate carries the assets and supports each application's user and panel types. The panel checks its schema and registrations at boot.

Before you start: [Build a plugin](build-a-plugin.md) builds one inside an application. This guide makes one for others: a banner across the top of every page that announces maintenance, set per deploy.

## Generate the crate

```shell
laravel make:halogen-plugin MaintenanceBanner --crate --element
```

The command writes a library crate in `packages/maintenance-banner`:

| File | What it is |
|---|---|
| `packages/maintenance-banner/Cargo.toml` | The crate, depending on `halogen`, `laravel-rust` and `serde` at the versions the application uses |
| `packages/maintenance-banner/src/lib.rs` | The plugin of any panel, its config section and the service provider that discovers it |
| `packages/maintenance-banner/dist/maintenance-banner.js` | The asset module, which registers the plugin's custom elements |
| `packages/maintenance-banner/dist/maintenance-banner-notice.js` | A first custom element |
| `tests/maintenance_banner_plugin.rs` | The application's test that the plugin conforms |

It then prints what it leaves to you, since the application's files are yours: `cargo add --path packages/maintenance-banner`, the provider in `src/app.rs`, and `.plugin::<maintenance_banner::MaintenanceBanner>()` on the panel. Develop the plugin there, in an application that uses it, then move `packages/maintenance-banner` to a repository of its own when you publish it.

Write the components as custom elements, as `--element` sets up. A crate can't know which renderer draws the panels it lands in, and custom elements run on every renderer, so the plugin works wherever it is installed.

## Make it a plugin of any panel

A plugin crate implements `Plugin<U, P>` for every user type and panel. Keep the generated `use laravel::embed::Embedded;` and `const BUNDLE: Embedded = laravel::embed!("dist");` above this code in `src/lib.rs`:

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

The path passed to `embed!` is relative to the crate's root. Every application's binary carries these files, which the panel serves at `/vendor/maintenance-banner/`.
A plugin of any panel reads only what every panel has. It names none of the application's resources or models, and a resource of its own declares `without_tenant_scope`, or keeps its records in a [record store](../resources/record-stores.md) that reads the request's tenant itself, since a panel with [tenants](../panels/tenancy.md) refuses a resource that says nothing of whose its records are.

## Write the banner's assets

Replace the generated notice with a light DOM element that reads `message` from its hook props:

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

The module registers the same name as `Banner::COMPONENT`:

```js {title="packages/maintenance-banner/dist/maintenance-banner.js"}
import { registerHalogenElement } from '@halogenhq/core/registry';

registerHalogenElement(
    'MaintenanceBannerNotice',
    'maintenance-banner-notice',
    () => import('./maintenance-banner-notice.js'),
);
```

Create the stylesheet named by `stylesheets`:

```css {title="packages/maintenance-banner/dist/maintenance-banner.css"}
.maintenance-banner {
    padding: 0.75rem 1rem;
    color: var(--warning-text);
    background: var(--warning-subtle);
    border: 1px solid var(--warning);
    border-radius: var(--radius);
}
```

Set `MAINTENANCE_BANNER="Checkout pauses at 22:00 UTC."` in the application's `.env`. The message appears above each page's heading for signed-in users. With the variable unset, the plugin adds neither the hook nor the module.

## Discover the plugin's settings

An application discovers the config sections of its own crate. A plugin crate's section lives in another crate, so its service provider discovers it:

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

The application adds the provider in `with_providers`, beside its panel. Without it, the section isn't set, and the panel refuses to boot, naming the plugin and its section. [Laravel for Rust's packages guide](https://laravel.com/rust/docs/0.x/packages.md) covers service providers.

## Ship the bundle in the crate

The crate embeds `dist` at compile time, so the published crate has to contain it:

- Commit `dist`, and keep it out of `.gitignore`: `cargo package` leaves out what Git ignores.
- List it when the crate restricts its files: `include = ["/src", "/dist", "/README.md", "/LICENSE.md"]` in `Cargo.toml`.
- Check with `cargo package --list` that every file of `dist` is in the package. [The Cargo Book](https://doc.rust-lang.org/cargo/reference/publishing.html) lists crates.io's 10 MB limit for the compressed `.crate` file.

Custom elements need no build: `dist` holds the files as you write them. A plugin that also brings React components builds them into `dist` with Vite's library mode, leaving external every specifier of the panel's import map, as [Build a plugin](build-a-plugin.md#build-react-components-into-the-plugin) shows. The crate then lists one module per renderer, and the panel loads the one of its renderer.

The crate needs no npm package: what a panel loads travels in the binary. Publish one beside the crate only when applications build on your components in their own code, such as a React component they compose into their pages. That package depends on `@halogenhq/core`, and on the renderer's package for its components, as peer dependencies at the Halogen version that the crate requires, so it shares the application's copies.

## Pin the schema version

`SCHEMA` and each module's `schema(n)` say which schema version the bundle was built for: the version of the `@halogenhq/core` that built it. An application whose Halogen has another schema version refuses to boot with the plugin, naming it, rather than drawing a page from a bundle built for another schema:

```text
the `maintenance-banner` plugin (MaintenanceBanner) was built for schema version 1, but this Halogen's is version 2: update it to a release built for version 2
```

Depend on `halogen` with a caret requirement, `halogen = "0.1"`, which [Version support](../project/versions.md) explains, and release a version of the plugin for each schema version: rebuild the bundle with the matching `@halogenhq/core`, set `SCHEMA` and `schema(n)` to it, and say in the plugin's README which Halogen versions each release supports.

## Check conformance in CI

The crate's tests run the panel's structural checks with a user type of their own. Check both the default configuration and a configuration that enables the banner:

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

`assert_plugin_conforms` registers the plugin in a panel of its own, drawn by the renderer that it names, with its default config section, then runs `Panel::check`: the schema version of the plugin and of each module, the ID, the slugs, and a module behind every component it renders. It also checks that each of its resources and render hooks reads back as the schema types that the renderer is generated from. `halogen-react` is a dev-dependency for it. The helper doesn't run async `boot` or check public files on disk. With `message: None` by default, the helper alone doesn't exercise the banner or its assets. The second test registers the plugin with a message and checks that panel.

Run these tests in CI against the lowest Halogen version your dependency allows and the latest release. This catches schema changes before an application installs an incompatible plugin.

For tenant-owned resources, check the application's panel in the plugin's example app. Its `panel_boots` test supplies the tenant configuration that the standalone conformance helper lacks.

## Publish

Run from the plugin crate's root. Check the packaged crate before uploading it:

```shell
cargo publish --dry-run
cargo publish
```

Name the crate after what it does, such as `maintenance-banner`, and keep the plugin's `ID` the same, since the ID names its bundle's URL and its elements' tags. In the README, list the environment variables of the config section, the provider and `.plugin::<..>()` lines that an application adds, and the Halogen versions that each release supports.

## See also

- Reference: [`Plugin`](plugin-reference.md)
- How-to: [Build a plugin](build-a-plugin.md)
- Reference: [Version support](../project/versions.md)
- Testing: [Test plugins, stores and renderers](../testing/extensions.md)
