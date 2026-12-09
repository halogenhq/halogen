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

`halogen::Icon` names an icon from the lucide set, such as `Icon::Package`, or one that your asset module registers, and `Panel::icons` replaces the icons the panel picks itself.

## Usage

Icons go wherever a builder takes an `Icon`: a resource's or a page's navigation item, a navigation group, a cluster, an action, a column, an entry, a stat, an enum variant through `#[derive(halogen::HasIcon)]`. Shop's resources each name one:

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

An icon draws at the size of its place and in the color of the text around it, so it follows the mode, the [colors](colors.md) and a badge's or a button's color.

## The icon set

`Icon` lists every icon of lucide's 1.85.0 release, as `lucide-static` names them in its `icon-nodes.json`, so `Icon::ShoppingCart` is lucide's `shopping-cart`. `halogen::schema::LUCIDE_VERSION` holds that release, and the renderer draws the icons with its framework's lucide package pinned at the same one. Browse them at [lucide.dev/icons](https://lucide.dev/icons): an icon's name in kebab case there is its constant in camel case here.

The icons are associated constants rather than enum variants, so `Icon::Box` or `Icon::User` never clashes with Rust's `Box` or your `User` in an import or a compiler error. A name lucide doesn't have fails to compile.

Each icon downloads once, the first time a page shows it, as a chunk that the browser keeps across deploys.

## Custom icons

`Icon::custom("shop-mark")` names an icon that an asset module registers, such as a mark from your logo that lucide lacks. It goes wherever a lucide icon goes:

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

The asset module registers the icon with `registerHalogenIcon` from `@halogenhq/core/registry`, as an icon node in the format of lucide's `icon-nodes.json`: the elements of its SVG, each a tag and its attributes, on lucide's 24 by 24 grid. This one is filled rather than stroked:

```ts {title="resources/js/halogen-extensions.ts"}
import { registerHalogenIcon } from '@halogenhq/core/registry';

registerHalogenIcon('shop-mark', [
    ['path', { d: 'M5 8h14l-1 13H6z', fill: 'currentColor', stroke: 'none' }],
    ['path', { d: 'M9 8V6a3 3 0 0 1 6 0v2', fill: 'none' }],
]);
```

An icon node is data rather than a component, so every renderer draws it as it draws lucide's icons, at their size and in the color of the text around it. The name is kebab case:

- in a `const`, a name that isn't fails to compile;
- elsewhere, it panics as the panel is built, with "a custom icon's name is kebab-case, such as `forge-anvil`".

Registering one name twice throws "The Halogen icon shop-mark is registered already". An icon that no module registers leaves an empty space of an icon's size, and the rest of the page works. [Asset modules](../extending/asset-modules.md) covers loading the module.

## The panel's own icons

In a few places the panel picks an icon itself. `icons([(alias, icon)])` replaces each, by the place's `IconAlias`, with a lucide icon or a custom one. Each call adds to the previous ones.

| `IconAlias` | Place |
|---|---|
| `DashboardNavigationItem` | The home dashboard's item in the sidebar |
| `SidebarGroupCollapseButton` | The chevron of a collapsible group of the sidebar |
| `TopbarOpenDatabaseNotificationsButton` | The bell that opens the [database notifications](../notifications/database.md) |
| `ThemeSwitcherLightButton`, `ThemeSwitcherDarkButton`, `ThemeSwitcherSystemButton` | The theme choices in the [user menu](user-menu.md) |
| `UserMenuLogoutButton` | The user menu's **Log out** |
| `TablesSearchField` | A table's search field |
| `TablesFiltersTriggerButton` | The button that opens a table's filters |
| `CreateAction`, `ViewAction`, `EditAction`, `DeleteAction` | The [built-in actions](../actions/built-in-actions.md), on a record and on the selected records |
| `AttachAction`, `DetachAction`, `AssociateAction`, `DissociateAction` | The actions of a [relation manager](../resources/relation-managers.md) |
| `ExportAction`, `ImportAction` | A resource's [export](../resources/exports.md) and [import](../resources/imports.md) actions |
| `RestoreAction`, `ForceDeleteAction` | Restoring a [trashed record](../resources/soft-deletes.md), and deleting it for good |

A built-in action draws the icon of its alias on every page, so one `icons` entry changes the Delete button of every list, form and bulk bar.

## See also

- How-to: [Brand a panel](branding.md)
- Reference: [Asset modules](../extending/asset-modules.md)
- How-to: [Organize the navigation](navigation.md)
- [`Icon` on docs.rs](https://docs.rs/halogen/latest/halogen/struct.Icon.html)
