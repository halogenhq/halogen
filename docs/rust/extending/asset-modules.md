---
title: Register and serve asset modules
description: Register components with ES modules, with targets, manifests, registry functions, content versions, stylesheets and boot checks.
type: reference
related:
  - extending/custom-components
  - extending/custom-elements
  - plugins/build
  - extending/renderer-integration
prerequisites:
  - concepts/schema-and-renderers
---

An `AssetModule` binds a browser entry and component manifest to the panel that serves it. The shared [asset-module contract](../../shared/asset-module-contract.md) defines registry loaders and browser execution.

## Constructors and options

| Method | Takes | Effect |
|---|---|---|
| `new::<T>` | Public URL path | Application module for target `T` |
| `embedded::<T>` | Namespace, embedded files, entry path | Module carried by a crate |
| `components` | Component names | Fields, columns, entries, widgets and hooks |
| `pages` | Page names | Custom page manifest |
| `schema` | `u32` | Contract version implemented by assets |
| `stylesheets` | Paths | Additional CSS |

## Public files [#new]

Register application entries on the panel:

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

The public entry path must start with `/`, with no query or fragment. Startup checks that the entry exists. Deploy imported chunks with it: hash traversal skips missing imports, but a browser still fails when it requests them.

## Embedded files [#embedded]

Embed a reusable module's files in its crate:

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

The panel serves this entry under `/vendor/stock-alerts/`. Relative imports resolve beside it. The namespace must be a plain name and cannot use reserved `halogen` or `halogen-` prefixes. The entry and listed stylesheets must exist in the embedded bundle.

## Component manifest [#components]

`components` names every non-page component the module registers. `pages` names custom pages. Names must match server declarations and actual browser registration. Boot compares manifests with rendered names; it doesn't execute JavaScript.

## Page manifest [#pages]

List each `CustomPage::COMPONENT` under `pages`. Component and page manifests are separate even when their loaders share one entry. Plugin components must be supplied by modules belonging to that plugin.

## Schema version [#schema]

Application modules may omit `schema`. When supplied it must equal `halogen::schema::VERSION`. Plugin modules must supply it and match both the plugin's declared schema and the server contract. The schema integer is independent of product release numbers.

## Stylesheets

Embedded modules use bundle-relative CSS paths. Public modules use local public paths or external URLs. Local CSS is hashed and checked for existence; external styles retain their URLs and require a permitted `style-src` origin.

CSS follows the main panel stylesheet, subject to layers and specificity. Use `Panel::stylesheet` for CSS independent of a module.

## Targets

A renderer type targets its framework components. `CustomElements` works with any renderer. Application modules for another renderer fail boot; a plugin can carry modules for several renderers and load only the matching target plus custom elements.

## Manifests

A missing component produces an owner-specific report:

```text
the panel at `/admin` can't boot:
- ProductResource renders the component `StockStepper`, which none of the panel's asset modules lists: register it in one, and list it, as in `AssetModule::new::<R>(url).components(["StockStepper"])`
```

Keep names aligned after renaming a Rust declaration or loader. An unrelated application module cannot satisfy a plugin's missing component manifest.

## Loading and versions

Public entry versions hash the readable relative-import graph. Embedded entries carry their own hash; their readable graph also contributes to Inertia's asset version. Import-map entries version shared files individually.

Production caches reads; debug mode reads public development output again. A changed Inertia asset version triggers a full reload on a later visit. The renderer loads module registrations before resolving the page.

## Building a module

Use the generated library build for renderer components:

```shell
npm run build:halogen
```

Plain JavaScript custom elements can be served directly. Keep shared import-map specifiers external and deploy the whole output. Shared's contract owns the registry functions, loading errors and runtime dependencies.

## Testing

Boot the configured panel to check targets, manifests, schema and local files. Validate custom props against their JSON Schema and exercise browser loaders through frontend conformance. A manifest alone doesn't verify the implementation's behavior.

## See also

- How-to: [Integrate custom components](custom-components.md)
- How-to: [Integrate custom elements](custom-elements.md)
- How-to: [Package a plugin](../plugins/publish.md)
- Explanation: [Declarations and the renderer](../concepts/schema-and-renderers.md)
