---
title: Install and configure a plugin
description: Add a plugin package, register it on each panel, supply its configuration and verify startup and access.
type: how-to
related:
  - plugins
  - plugins/reference
  - plugins/publish
  - testing/extensions
prerequisites:
  - panels
  - extending
---

Register a plugin on the panels that need it and supply its deployment configuration. Start with an [installed panel](../getting-started/installation.md) and check the plugin's supported Halogen schema and renderer.

## Add the package

Follow the plugin's package instructions. A local crate, such as the maintenance-banner package from [Package and publish a plugin](publish.md), can be added by path:

```shell
cargo add --path packages/maintenance-banner
```

A registry release uses its published crate name and compatible version. A plugin with embedded assets needs no public-directory copy. Install an npm package only when its instructions require a frontend build or you compose its components yourself.

Check which backend editions and renderers the plugin supports. A custom-element module works across renderers; a framework component requires the matching renderer target.

## Register it on the panel

Application-local plugins use the same registration. For Shop's Stock alerts:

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

For a packaged plugin, import its type from that crate. Register it separately on each consuming panel. Choose a custom panel ID immediately after `Panel::new`, before plugin registration, so its implementation binds to that identity.

## Supply configuration

Stock alerts reads its threshold through `StockAlertsConfig`:

```ini {title=".env"}
STOCK_ALERTS_THRESHOLD=10
```

The application discovers local `Section` declarations. A library plugin can require a service provider to discover its sections; register the provider according to its instructions before application startup. The maintenance-banner example supplies `MaintenanceBannerServiceProvider` for this purpose.

Configuration isn't a second call to `plugin`: `register` and `boot` receive the resolved section. A required section absent from application configuration fails boot with the plugin and section names.

## Check startup and access

Run the application's startup check and `laravel halogen:doctor` against its configured database. Resolve duplicate IDs or slugs, schema mismatches and missing asset manifests before deployment. Runtime plugin boot hooks can also refuse invalid settings; Stock alerts rejects a threshold below one unit.

Test as the roles that use the feature. Shop staff must not gain the admin reorder download because a plugin's navigation is hidden. Its download handler checks the product policy again.

Tenant panels require every added resource to declare ownership or explicit sharing. A plugin route outside the tenant group doesn't identify a tenant by itself.

## See also

- Explanation: [Plugins](index.md)
- Reference: [Plugin registration and lifecycle](reference.md)
- How-to: [Check a release](../deployment/doctor.md)
- Testing: [Test server extensions](../testing/extensions.md)
