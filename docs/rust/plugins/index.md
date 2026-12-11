---
title: Plugins
description: Install reusable panel features, configure their registrations, and build packages with typed server declarations and embedded assets.
type: explanation
related:
  - plugins/install
  - plugins/build
  - plugins/publish
  - plugins/reference
prerequisites:
  - extending
---

A plugin packages related panel registrations under one identity and schema version. It can add resources, pages, navigation, render hooks, routes and assets with configuration supplied by each application.

Choose whether you're consuming a plugin or building one. Consumers register its provider when required, then its plugin on each panel. Authors choose application-local declarations or a separate package that embeds its frontend assets.

## Registration and scope

Shop's Stock alerts plugin counts active products below a configured stock threshold and offers admins a reorder CSV. It registers through the same panel builder as application features:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use halogen::Panel;
use halogen_react::React;

use crate::admin::plugins::StockAlerts;
use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .plugin::<StockAlerts>()
}
# fn main() {}
```

A plugin targets a user type and panel identity. Each consuming panel constructs its own instance. Application configuration supplies its settings; boot checks include everything it adds.

## Assets and compatibility

A crate can embed its asset module so deployment needs no separate public copy. A renderer-specific module supports that renderer; custom elements can support every renderer. The plugin declares the schema version implemented by those assets, independently of its package release number.

A plugin available for multiple backend editions uses the same ID, configuration names and wire contract. Its frontend assets can be built once and embedded in each package.

## Why it works this way

Like Filament, Halogen uses a plugin as a set of panel additions. Typed registration also checks which user and panel it supports. Manifest and schema checks expose missing components and incompatible assets before serving requests. Plugin code still has the application's authority, so review its queries, routes and dependencies before installing it.

Read [extension boundaries](../extending/index.md) for the underlying component and asset choices.

## Guides

- [Install and configure a plugin](install.md)
- [Build a plugin](build.md)
- [Package and publish a plugin](publish.md)

## Reference

- [Plugin registration and lifecycle](reference.md)

## See also

- How-to: [Register render hooks](../extending/render-hooks.md)
- Reference: [Asset modules](../extending/asset-modules.md)
- Testing: [Test server extensions](../testing/extensions.md)
