---
title: Register and serve asset modules
description: Register components with ES modules, with targets, manifests, content versions, stylesheets compiled on Halogen's utilities, and boot checks.
type: reference
related:
  - extending/custom-components
  - extending/custom-elements
  - plugins/build
  - extending/renderer-integration
prerequisites:
  - concepts/schema-and-renderers
---

An `AssetModule` binds a browser entry and the components it registers to the panel that serves it. The shared [asset-module contract](../../shared/asset-module-contract.md) defines the registry's loaders and what the browser runs.

## Constructors and options

| Method | Takes | Does |
|---|---|---|
| `new::<T>` | A path of the public directory | An application's module for the target `T` |
| `embedded::<T>` | A namespace, the embedded files and the entry's path | A module that a crate carries |
| `components` | Component names | Lists the fields, columns, entries, widgets and hooks it registers |
| `pages` | Page names | Lists the custom pages it registers |
| `schema` | `u32` | States the schema version that its files were built for |
| `stylesheets` | Paths | Links its CSS after the panel's stylesheet |

## Public files [#new]

Register an application's entries on the panel:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use halogen::{AssetModule, CustomElements, Panel};
use halogen_react::React;

use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .asset_module(
            AssetModule::new::<React>("/build/halogen-extensions.js")
                .components(["StockStepper", "StockLevel", "StockLevelEntry"])
                .pages(["Restock"]),
        )
        .asset_module(
            AssetModule::new::<CustomElements>("/halogen/elements.js")
                .components(["LoginHelp"]),
        )
}
# fn main() {}
```

A public entry's path starts with `/` and has no query or fragment, and the boot checks that the file exists. Deploy the chunks it imports with it: a missing import leaves the module's version unchanged, but the browser fails when it requests the file.

## Embedded files [#embedded]

A crate embeds its module's files:

```rust,standalone_crate {title="src/admin/plugins/stock_alerts.rs"}
use halogen::{AssetModule, CustomElements};
use laravel::embed::Embedded;

const BUNDLE: Embedded = laravel::embed!("src/admin/plugins/stock_alerts/dist");

pub fn module() -> AssetModule {
    AssetModule::embedded::<CustomElements>("stock-alerts", BUNDLE, "stock-alerts.js")
        .components(["StockAlertsNotice"])
        .stylesheets(["stock-alerts.css"])
        .schema(1)
}
# fn main() {}
```

The panel serves the entry under `/vendor/stock-alerts/`, and relative imports resolve beside it. The namespace is a plain name, which neither is `halogen` nor starts with `halogen-`. The entry and each listed stylesheet must be in the embedded files.

## Component manifest [#components]

`components` names every component but a page that the module registers, and `pages` names its custom pages. The names match the server's declarations and the browser's registrations. The boot compares the manifests with the names that the panel renders; it runs no JavaScript.

## Page manifest [#pages]

List each `CustomPage::COMPONENT` under `pages`. A module keeps its component and page manifests apart, even when one entry holds both loaders. A plugin's components come from that plugin's modules.

## Schema version [#schema]

An application's module may omit `schema`; when it states one, it equals `halogen::schema::VERSION`. A plugin's module states it, equal to the plugin's `SCHEMA` and to this Halogen's. The version is apart from any release number.

## Stylesheets

An embedded module's stylesheets are paths in its files; a public module's are paths of the public directory or URLs on another origin. A local stylesheet is checked and versioned by its content; one on another origin keeps its URL, and the policy's `style-src` must allow its origin.

The page links the modules' stylesheets after the panel's stylesheet, then the panel's own `Panel::stylesheet`s, each URL once, however many modules list it. Cascade layers and specificity decide between their rules.

## Styling a plugin

A plugin styles its elements with the panel's utilities, compiled into a stylesheet of its own. `@halogenhq/core/plugin.css` is the entry: it gives the plugin's markup Halogen's utilities, such as `bg-inset`, `text-muted-foreground`, `p-section` and `rounded-lg`, its variants and its patterns, such as `section-card`. It adds no preflight, no token values and no theme variables, which the panel's stylesheet and your theme set, so each utility reads the page's variable and follows the panel's light and dark modes, density, colors and theme.

Write the plugin's stylesheet beside its elements, with the files whose classes it compiles:

```css {title="src/admin/plugins/stock_alerts/css/stock-alerts.css"}
@import '@halogenhq/core/plugin.css';
@source '../dist/*.js';
```

Compile it with the Tailwind CLI into the embedded directory, and list it in the module's `stylesheets`:

```shell
npx @tailwindcss/cli -i src/admin/plugins/stock_alerts/css/stock-alerts.css -o src/admin/plugins/stock_alerts/dist/stock-alerts.css --minify
```

The output holds only the utilities that the plugin's files name. They sit in the `components` cascade layer, which the panel's stylesheet declares below `utilities`, so a utility of the panel or of your theme wins over a plugin's, whatever order the page links them in. The plugin's package lists `tailwindcss`, `@tailwindcss/cli` and `@halogenhq/core` among its development dependencies; the crate ships the compiled file, so the application builds nothing.

## Targets

A renderer's type targets its framework's components, and `CustomElements` works on any renderer. An application's module for another renderer fails the boot; a plugin carries modules for several renderers, and the panel loads the one for its renderer and the custom elements.

## Manifests

A component that no module lists fails the boot, naming its owner:

```text
the panel at `/admin` can't boot:
- ProductResource renders the component `StockStepper`, which none of the panel's asset modules lists: register it in one, and list it, as in `AssetModule::new::<R>(url).components(["StockStepper"])`
```

Keep the names in step when you rename a declaration or a loader. An application's module never stands in for a component that a plugin's modules miss.

## Loading and versions

A public entry's version hashes the graph of its relative imports that the server reads. An embedded entry's version is its own hash, and its graph also joins Inertia's asset version. The import map versions each shared file on its own.

Production reads each file once; debug mode reads the public development output again on each request. A changed asset version makes Inertia reload the page on the next visit. The renderer loads the modules' registrations before it resolves the page.

## Building a module

Build a renderer's components with the generated library build:

```shell
npm run build:halogen
```

Plain JavaScript custom elements are served as they are. Keep the import map's shared specifiers external and deploy the whole output. Shared's contract owns the registry's functions, loading errors and runtime dependencies.

## Testing

Boot the configured panel to check targets, manifests, schema versions and local files. Validate a component's props against its JSON Schema, and run the browser's loaders through the frontend's conformance suite. A manifest alone doesn't prove what the component does.

## See also

- How-to: [Integrate custom components](custom-components.md)
- How-to: [Integrate custom elements](custom-elements.md)
- How-to: [Build a plugin](../plugins/build.md)
- Explanation: [Declarations and the renderer](../concepts/schema-and-renderers.md)
