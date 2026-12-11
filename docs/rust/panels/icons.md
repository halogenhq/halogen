---
title: Icons
description: The lucide icons that Icon names, custom icons from an asset module, and the places where the panel draws icons of its own.
type: reference
related:
  - panels/branding
  - extending/asset-modules
  - panels/navigation
  - panels/colors
prerequisites:
  - panels
filament: Icons
---

`Icon` names a built-in lucide icon or an icon registered by your asset module; `IconAlias` identifies interface icons you can replace.

## Usage

Pass `Icon` to navigation groups, resource or page declarations, actions, columns, entries, stats and enum `HasIcon` derives:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use halogen::{Icon, IconAlias, NavigationGroup, Panel};

use crate::admin::Department;
use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .navigation_groups([
            NavigationGroup::new(Department::Sales).icon(Icon::ShoppingCart),
            NavigationGroup::new(Department::Catalog).icon(Icon::Store),
        ])
        .icons([
            (IconAlias::DashboardNavigationItem, Icon::ChartNoAxesColumn),
            (IconAlias::TablesSearchField, Icon::TextSearch),
        ])
}
# fn main() {}
```

Icons inherit their surrounding text color and the size of their control. They follow theme mode and [semantic colors](colors.md).

## The icon set

Halogen's generated constants follow the `lucide-static` icon names recorded by `halogen::schema::LUCIDE_VERSION`. The renderer pins its lucide package to that release. The generated set uses version 1.85.0.

Browse [lucide icons](https://lucide.dev/icons) to find shapes. A kebab-case name becomes a PascalCase constant, such as `shopping-cart` becoming `Icon::ShoppingCart`. Missing constants fail compilation. Associated constants keep names such as `Icon::Box` and `Icon::User` qualified without introducing enum variants into other namespaces.

Built-in icons load individually when first displayed, in chunks the browser can cache across deployments.

## Custom icons

Name a custom icon with `Icon::custom` and use it in the same places:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use halogen::{Icon, IconAlias, Panel};

use crate::models::User;
use crate::policies::AdminPolicy;

const SHOP_MARK: Icon = Icon::custom("shop-mark");

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .icons([(IconAlias::DashboardNavigationItem, SHOP_MARK)])
}
# fn main() {}
```

Register its SVG node data in your asset module:

```ts {title="resources/js/halogen-extensions.ts"}
import { registerHalogenIcon } from '@halogenhq/core/registry';

registerHalogenIcon('shop-mark', [
    ['path', { d: 'M5 8h14l-1 13H6z', fill: 'currentColor', stroke: 'none' }],
    ['path', { d: 'M9 8V6a3 3 0 0 1 6 0v2', fill: 'none' }],
]);
```

`registerHalogenIcon` takes lucide-format node data: SVG tags and attributes on a 24 by 24 grid. It supplies data rather than a framework component, so each renderer can draw the same icon.

Names must be kebab case. Invalid names fail constant evaluation when declared in a `const`; other uses panic during construction with "a custom icon's name is kebab-case, such as `forge-anvil`". Duplicate registration throws "The Halogen icon shop-mark is registered already". An unregistered name leaves an empty icon-sized space.

[Asset modules](../extending/asset-modules.md) explains how to load the registration code.

## The panel's own icons

Use `Panel::icons([(alias, icon)])` to replace interface defaults. Calls accumulate, and replacements may name built-in or custom icons.

| `IconAlias` | Interface location |
|---|---|
| `DashboardNavigationItem` | Home dashboard navigation |
| `SidebarGroupCollapseButton` | Group collapse chevron |
| `TopbarOpenDatabaseNotificationsButton` | [Database notification](../notifications/database.md) bell |
| `ThemeSwitcherLightButton`, `ThemeSwitcherDarkButton`, `ThemeSwitcherSystemButton` | Theme choices in the [user menu](user-menu.md) |
| `UserMenuLogoutButton` | **Log out** |
| `TablesSearchField` | Table search input |
| `TablesFiltersTriggerButton` | Filter trigger |
| `CreateAction`, `ViewAction`, `EditAction`, `DeleteAction` | [Built-in actions](../actions/built-in-actions.md) |
| `AttachAction`, `DetachAction`, `AssociateAction`, `DissociateAction` | [Relation manager](../resources/relation-managers.md) actions |
| `ExportAction`, `ImportAction` | [Export](../resources/exports.md) and [import](../resources/imports.md) |
| `RestoreAction`, `ForceDeleteAction` | [Trash](../resources/soft-deletes.md) actions |

An action alias applies wherever that built-in action appears, including forms, rows and bulk selections.

## See also

- How-to: [Brand a panel](branding.md)
- How-to: [Organize the navigation](navigation.md)
- Reference: [`Icon` on docs.rs](https://docs.rs/halogen/latest/halogen/struct.Icon.html)
