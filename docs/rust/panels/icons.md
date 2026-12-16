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

Use `Icon` to choose a shape and `IconAlias` to change the shape at a particular location in the [panel](index.md).

## Usage

Shop imports `Department` from `crate::admin` and assigns a cart to Sales and a store to Catalog. The same `panel()` replaces the dashboard and table search icons. Keep your renderer registration when applying these calls.

::include[../../../rust/examples/shop/docs/panels/src/icons.rs#panels/icons/1]{meta='title="src/admin/mod.rs"'}

You can also give icons to actions, columns, entries and enum variants. The control supplies the size and text color. Give an icon-only control an accessible label.

## Built-in names

Look up the kebab-case name in the [icon catalog](../../shared/icons.md) and use the corresponding constant. For example, `shopping-cart` maps to `Icon::ShoppingCart`. Qualify names such as `Icon::Box` and `Icon::User`. Rust rejects an unknown constant.

`halogen::schema::LUCIDE_VERSION` identifies the catalog release shared with the renderer. Each response carries the shapes of the icons that it names, the ones that your closures pick for a record included, so they show with the page. A name that only your browser component knows [loads its shape](../../shared/icons.md#icons-in-your-components) on first use.

## Custom shapes

Declare `SHOP_MARK` with `Icon::custom`. This version of `panel()` assigns the mark to the dashboard navigation item.

::include[../../../rust/examples/shop/docs/panels/src/icons.rs#panels/icons/2]{meta='title="src/admin/mod.rs"'}

Use the same name in a loaded [asset module](../extending/asset-modules.md). Pass the SVG nodes to `registerHalogenIcon` on a 24-by-24 grid.

```ts {title="resources/js/halogen-extensions.ts"}
import { registerHalogenIcon } from '@halogenhq/core/registry';

registerHalogenIcon('shop-mark', [
    ['path', { d: 'M5 8h14l-1 13H6z', fill: 'currentColor', stroke: 'none' }],
    ['path', { d: 'M9 8V6a3 3 0 0 1 6 0v2', fill: 'none' }],
]);
```

Use kebab case for the name. Invalid names fail constant evaluation or panic when constructed at runtime. Registering the same name twice in the browser throws an error. If the module never registers the mark, its space stays empty.

## Interface aliases

Each call to `Panel::icons` adds replacements. The last assignment to an alias wins. An action alias changes every placement of that built-in action.

| Location | `IconAlias` variants |
|---|---|
| Dashboard link | `DashboardNavigationItem` |
| Sidebar group toggle | `SidebarGroupCollapseButton` |
| Notification bell | `TopbarOpenDatabaseNotificationsButton` |
| Theme choices | `ThemeSwitcherLightButton`, `ThemeSwitcherDarkButton`, `ThemeSwitcherSystemButton` |
| Sign out | `UserMenuLogoutButton` |
| Search and filters | `TablesSearchField`, `TablesFiltersTriggerButton` |
| Record actions | `CreateAction`, `ViewAction`, `EditAction`, `DeleteAction` |
| Related records | `AttachAction`, `DetachAction`, `AssociateAction`, `DissociateAction` |
| Files | `ExportAction`, `ImportAction` |
| Deleted records | `RestoreAction`, `ForceDeleteAction` |

The [`Icon` reference](https://docs.rs/halogen/latest/halogen/struct.Icon.html) lists the built-in constants.

## See also

- **How-to** [Load asset modules](../extending/asset-modules.md)
- **Explanation** [Accessibility responsibilities](../../shared/accessibility.md)
- **Testing** [Browser tests](../testing/browser-tests.md)
