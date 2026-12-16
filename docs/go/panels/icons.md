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

`schema.Icon` names a built-in shape, through a constant such as `schema.IconStore`, or a custom icon that your asset module registers; `schema.IconAlias` names a place in the panel's interface whose shape you can replace.

## Usage

Pass icons to navigation groups and items, actions, columns and entries, and replace the panel's own with `Panel.Icons`:

::include[../../../go/examples/shop/docs/panels/icons/admin/panel.go#panels/icons/1]{meta='title="admin/panel.go"'}

Icons inherit their control's size and text color. Give a control whose icon replaces visible text an accessible label.

## Built-in names

Package `schema` has a constant for each icon of Lucide's catalog, named `Icon` and the icon's words: `shopping-cart` is `schema.IconShoppingCart`, so a misspelt icon fails to compile. `schema.LucideVersion` is the catalog's release, `1.89.0`, and the renderer draws that same release. Each response carries the shapes of the icons that it names, the ones that your functions pick for a record included, so they show with the page. A name that only your browser component knows [loads its shape](../../shared/icons.md#icons-in-your-components) on first use.

An `Icon` is a string, the icon's name in the schema, so a name that your application stores converts with `schema.Icon(name)`.

**Checked at boot:** a name that isn't in the catalog fails the panel's boot check, for each icon that the panel, its navigation groups, resources, relation managers, pages and dashboards declare, and the application doesn't start:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel names the icon "dashboard", which isn't one of Lucide 1.89.0's: use a name that lucide.dev lists, or register a custom icon and name it with schema.CustomIcon
```

The boot check reads what the builders declare. An icon that a function returns for each record, such as a column's `IconFunc`, and one that a notification or a widget's `Content` picks as a request runs, isn't known until that request, so the boot check doesn't see it. [Icon API](https://pkg.go.dev/halogenhq.dev/halogen/schema#Icon).

## Custom shapes

Name a custom icon on the server with `schema.CustomIcon`:

::include[../../../go/examples/shop/docs/panels/icons/mark/panel.go#panels/icons/2]{meta='title="admin/panel.go"'}

Register the matching SVG node data in an asset module:

```ts {title="resources/js/halogen-extensions.ts"}
import { registerHalogenIcon } from '@halogenhq/core/registry';

registerHalogenIcon('shop-mark', [
    ['path', { d: 'M5 8h14l-1 13H6z', fill: 'currentColor', stroke: 'none' }],
    ['path', { d: 'M9 8V6a3 3 0 0 1 6 0v2', fill: 'none' }],
]);
```

The schema carries the icon as `custom:shop-mark`. Its name is in kebab case, and a name that isn't fails the boot check:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel names the custom icon "Shop Mark", whose name isn't in kebab case: name it with schema.CustomIcon, such as schema.CustomIcon("shop-mark")
```

Registering the same name twice in the browser throws an error. An unregistered shape leaves an empty icon-sized space, so include the registration in an asset module that the panel loads.

The node data uses a 24-by-24 coordinate grid. Its data representation lets renderers draw the same shape without importing a framework component.

## Interface aliases

`Panel.Icons` takes a `map[schema.IconAlias]schema.Icon` and adds its replacements to those of earlier calls. A later value for the same alias takes precedence. The aliases are constants of package `schema`:

| Alias | Location |
|---|---|
| `IconAliasDashboardNavigationItem` | Home navigation |
| `IconAliasSidebarGroupCollapseButton` | Navigation-group toggle |
| `IconAliasTopbarOpenDatabaseNotificationsButton` | Notification bell |
| `IconAliasThemeSwitcherLightButton`, `IconAliasThemeSwitcherDarkButton`, `IconAliasThemeSwitcherSystemButton` | Theme menu |
| `IconAliasUserMenuLogoutButton` | Logout |
| `IconAliasTablesSearchField`, `IconAliasTablesFiltersTriggerButton` | Table controls |
| `IconAliasCreateAction`, `IconAliasViewAction`, `IconAliasEditAction`, `IconAliasDeleteAction` | Record workflow |
| `IconAliasAttachAction`, `IconAliasDetachAction`, `IconAliasAssociateAction`, `IconAliasDissociateAction` | Relationship mutations |
| `IconAliasExportAction`, `IconAliasImportAction` | File workflows |
| `IconAliasRestoreAction`, `IconAliasForceDeleteAction` | Trash controls |

An action alias applies to each placement of that built-in action. [`schema.IconAlias`](https://pkg.go.dev/halogenhq.dev/halogen/schema#IconAlias) lists the aliases, [Icons API](https://pkg.go.dev/halogenhq.dev/halogen#Panel.Icons) the method that takes them, and [the icon contract](../../shared/icons.md) describes their wire representation.

## See also

- How-to: [Brand a panel](branding.md)
- Reference: [Colors](colors.md)
- Reference: [Asset module contract](../../shared/asset-module-contract.md)
- Explanation: [Accessibility responsibilities](../../shared/accessibility.md)
