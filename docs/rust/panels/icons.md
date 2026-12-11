---
title: "Icons"
description: Select built-in and custom icons and replace the panel’s interface icons by alias.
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

`Icon` identifies a built-in shape or registered custom icon; `IconAlias` identifies an interface location whose shape you can replace.

## Usage

Pass icons to navigation, actions, columns, entries and enum derives:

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

Icons inherit control size and text color. Use an accessible label for a control whose icon replaces visible text.

## Built-in names

The constants correspond to the icon names in the contract's icon catalog. `shopping-cart` is `Icon::ShoppingCart`; a missing constant fails compilation. `halogen::schema::LUCIDE_VERSION` identifies the catalog release. The renderer draws that same release.

Keep names qualified, including `Icon::Box` and `Icon::User`. Built-in shapes load as needed and the browser caches their chunks.

## Custom shapes

Declare a custom name on the server:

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

Register the matching SVG node data in an asset module:

```ts {title="resources/js/halogen-extensions.ts"}
import { registerHalogenIcon } from '@halogenhq/core/registry';

registerHalogenIcon('shop-mark', [
    ['path', { d: 'M5 8h14l-1 13H6z', fill: 'currentColor', stroke: 'none' }],
    ['path', { d: 'M9 8V6a3 3 0 0 1 6 0v2', fill: 'none' }],
]);
```

Names use kebab case. Invalid constant names fail evaluation; other invalid uses panic during construction. Duplicate frontend registration throws an error. An unregistered shape leaves an empty icon-sized space, so include the registration in a loaded asset module.

The node data uses a 24-by-24 coordinate grid. Its data representation lets renderers draw the same shape without importing a framework component.

## Interface aliases

`Panel::icons` accumulates replacements. A later value for the same alias takes precedence.

| Alias | Location |
|---|---|
| `DashboardNavigationItem` | Home navigation |
| `SidebarGroupCollapseButton` | Navigation-group toggle |
| `TopbarOpenDatabaseNotificationsButton` | Notification bell |
| `ThemeSwitcherLightButton`, `ThemeSwitcherDarkButton`, `ThemeSwitcherSystemButton` | Theme menu |
| `UserMenuLogoutButton` | Logout |
| `TablesSearchField`, `TablesFiltersTriggerButton` | Table controls |
| `CreateAction`, `ViewAction`, `EditAction`, `DeleteAction` | Record workflow |
| `AttachAction`, `DetachAction`, `AssociateAction`, `DissociateAction` | Relationship mutations |
| `ExportAction`, `ImportAction` | File workflows |
| `RestoreAction`, `ForceDeleteAction` | Trash controls |

An action alias applies to each placement of that built-in action. [Icon API](https://docs.rs/halogen/latest/halogen/struct.Icon.html) lists server names and [the icon contract](../../shared/icons.md) describes their wire representation.


## See also

- How-to: [Load asset modules](../extending/asset-modules.md)
- Explanation: [Accessibility responsibilities](../../shared/accessibility.md)
- Testing: [Browser tests](../testing/browser-tests.md)
