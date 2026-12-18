---
title: "Icons"
description: Name Lucide and custom icons, draw your own in an icon set, publish a set as a module, and replace the panel’s own icons.
type: reference
related:
  - shared/icons
  - panels/branding
  - extending/asset-modules
  - plugins/publish
  - panels/navigation
prerequisites:
  - panels
filament: Icons
---

`schema.Icon` names a shape: one of Lucide's, such as `schema.IconShoppingCart`, or a custom one that an icon set draws or your asset module registers. `schema.IconAlias` names a place where the panel shows an icon of its own, and a `*halogen.IconSet` is a package of drawings that gives those places icons.

## Usage

Shop gives its Sales group a cart and its Catalog group a store, and replaces the dashboard's and the table search's own icons with `Panel.Icons`:

::include[../../../go/examples/shop/docs/panels/icons/admin/panel.go#panels/icons/1]{meta='title="admin/panel.go"'}

An icon goes wherever a builder takes one: a navigation group or item, a resource's `NavigationIcon`, an action, a column and an entry. It takes its control's size and text color. Give a control that shows an icon in place of its text an accessible label.

## Built-in names

Package `schema` has a constant for each Lucide icon, `Icon` followed by the icon's words. Find its kebab-case name in the [icon catalog](../../shared/icons.md): `shopping-cart` is `schema.IconShoppingCart`, so a misspelt constant fails to compile. An `Icon` is a string, the icon's name on the wire, so a name that your application stores converts with `schema.Icon(name)`.

`schema.LucideVersion` is the catalog's release, `1.89.0`, which the renderer draws too. Each response carries the drawings of the icons that it names, the ones that your functions pick for a record included, so they show in the first paint. A Lucide name that only your browser component knows [loads its drawing](../../shared/icons.md#icons-in-your-components) on first use.

**Checked at boot:** a name that isn't in the catalog fails the panel's `Register`, and the application doesn't start. The check covers each icon that the panel, its icon sets, navigation groups, clusters, resources, lenses, relation managers, pages and dashboards declare:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel names the icon "dashboard", which isn't one of Lucide 1.89.0's: use a name that lucide.dev lists, or register a custom icon and name it with schema.CustomIcon
```

An icon that a function picks as a request runs isn't known at boot, so the check doesn't see it. That holds for a column's `IconFunc` and for an icon that a notification or a widget's `Content` picks. [Icon API](https://pkg.go.dev/halogenhq.dev/halogen/schema#Icon).

## Custom shapes

An icon set of your application's own draws shapes on the server. Shop's `shopIcons` draws the shop's mark and gives it to the dashboard's item in the sidebar:

::include[../../../go/examples/shop/docs/panels/icons/mark/panel.go#panels/icons/2]{meta='title="admin/panel.go"'}

`halogen.NewIconSet` takes the set's ID and the `icons.json` that the package embeds: an object from each icon's name to its SVG elements, on a 24-by-24 grid.

```json {title="admin/icons.json"}
{
    "shop-icons-mark": [
        ["path", { "d": "M5 8h14l-1 13H6z", "fill": "currentColor", "stroke": "none" }],
        ["path", { "d": "M9 8V6a3 3 0 0 1 6 0v2" }]
    ]
}
```

Each name starts with the set's ID, `shop-icons`, and `schema.CustomIcon("shop-icons-mark")` names the mark wherever an icon goes. A response that names the mark carries its drawing, so it shows in the first paint and in a [server-rendered](../deployment/server-rendering.md) page, with no Node. [What a drawing holds](../../shared/icons.md#what-a-drawing-holds) lists the shapes and attributes that an element may use.

A custom name that only your browser component gives has no drawing in a response. Register its drawing in a loaded [asset module](../extending/asset-modules.md), on the same grid:

```ts {title="resources/js/halogen-extensions.ts"}
import { registerHalogenIcon } from '@halogenhq/core/registry';

registerHalogenIcon('shop-badge', [
    ['rect', { x: 4, y: 4, width: 16, height: 16, rx: 2 }],
    ['path', { d: 'M4 10h16M12 4v6' }],
]);
```

A registered icon draws once the page hydrates, and its place stays empty before that. Registering a name twice throws. An icon that neither a set nor the browser draws leaves an empty space of an icon's size.

A custom name is kebab-case: lowercase letters and digits, in words joined by single hyphens. The boot check refuses any other:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel names the custom icon "Shop Badge", whose name isn't in kebab case: name it with schema.CustomIcon, such as schema.CustomIcon("shop-mark")
```

## Icon sets

An icon set is a `*halogen.IconSet`: its ID, the drawings that `halogen.NewIconSet` takes, and the icons that its `Icons` give each `schema.IconAlias`. A module publishes one, as a package of its own, or your application keeps one. Filament's sets are Blade Icons packages, which render on the server. A Halogen set's drawings travel in the panel's responses instead, since the browser runs none of the server's code.

### Add a set

Add a published set's module with `go get`, then pass its value to `Panel.IconSet`, as `.IconSet(phosphoricons.New())`. Its icons go wherever an icon goes, as `schema.CustomIcon("phosphor-icons-house")` or the constants that its package exports.

A set's drawings belong to the application, as Lucide's do: once one panel adds the set, any panel's response that names one of its icons carries the drawing. [`halogen:doctor`](../reference/commands.md#halogendoctor) lists each panel's sets in the order that it layers them.

### How sets layer

Each alias takes the icon of the last set that gives it one, in the order that the panel adds them. The panel's own [`Icons`](#interface-aliases) win over every set's, whichever call comes first. A set added twice, as the same value or as one with the same ID and drawings, layers once. An alias that no set and no `Icons` call fills keeps the renderer's own icon.

### The rules of a set

The panel's `Register` checks each set and joins every problem that it finds:

- The ID is kebab-case, such as `phosphor-icons`, and isn't `halogen` or under `halogen-`.
- The drawings are a JSON object, and each name in it is kebab-case and starts with the ID and a hyphen.
- Each drawing is a list of one or more elements. Each element is one of SVG's basic shapes, with its geometry and paint attributes as text, as [What a drawing holds](../../shared/icons.md#what-a-drawing-holds) lists them.
- Each custom icon that its `Icons` give is one that the set draws. A Lucide icon there is allowed, and must be in the catalog.
- No other set has the same ID with other drawings, or draws one of its names. A set whose ID starts another's, as `phosphor` does `phosphor-icons`, could draw `phosphor-icons-house` too, so give each set an ID that no other's starts with.

A name without the set's ID fails the boot, and the application doesn't start:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's icon set shop-icons: it draws "shop-mark", a name that isn't kebab-case under its ID: name it shop-icons-<name>, such as shop-icons-house
```

### Publish a set

An icon set is one of the package types that the plugin directory lists, beside plugins, themes and kits. `make:halogen-icon-set Phosphor --repository https://github.com/acme/halogen-phosphor-icons` writes its [repository](../reference/commands.md#makehalogen-icon-set) at `packages/halogen-phosphor-icons/`, with the set's ID `phosphor-icons`:

- `go/`, the module, whose path is the repository's `go/` directory: package `phosphoricons` with `New`, a constant for each icon, `icons.json` with a square for each alias until you draw it, a test and a README.
- The CI, release and compatibility workflows, a changelog and a license.

`--repository` is required, since it names the module. `--vendor` names a community set `<vendor>-halogen-<name>-icons`, and `--dir` names the panel whose renderer the set's tests draw with. Publish the module as you publish a [plugin module](../plugins/publish.md).

A published set gives every alias an icon of its own. Its test calls [`halogentest.AssertIconSetConforms(t, set)`](../testing/extensions.md#check-a-renderer), which runs the boot's rules and names each `IconAlias` that the set leaves to the renderer. The [plugin directory](../plugins/publish.md#list-it-in-the-plugin-directory) lists a set as an `icon-set`. Its check runs the same assertion, then boots a panel with the set and asks the login page for the drawing of every alias's icon, on each Halogen release that the set's latest release allows.

## Interface aliases

`Panel.Icons` takes a `map[schema.IconAlias]schema.Icon` and adds it to the earlier calls'. The last icon given to an alias wins, and the panel's own win over its sets'. An action's alias replaces the icon of every placement of that built-in action. The aliases are constants of package `schema`:

| Place | `schema.IconAlias` |
|---|---|
| The dashboard's item in the sidebar | `IconAliasDashboardNavigationItem` |
| A collapsible sidebar group's chevron | `IconAliasSidebarGroupCollapseButton` |
| The header's notification bell | `IconAliasTopbarOpenDatabaseNotificationsButton` |
| The user menu's themes | `IconAliasThemeSwitcherLightButton`, `IconAliasThemeSwitcherDarkButton`, `IconAliasThemeSwitcherSystemButton` |
| The user menu's logout | `IconAliasUserMenuLogoutButton` |
| A table's search field and filters button | `IconAliasTablesSearchField`, `IconAliasTablesFiltersTriggerButton` |
| The record actions | `IconAliasCreateAction`, `IconAliasViewAction`, `IconAliasEditAction`, `IconAliasDeleteAction` |
| A relation manager's actions | `IconAliasAttachAction`, `IconAliasDetachAction`, `IconAliasAssociateAction`, `IconAliasDissociateAction` |
| A resource's exports and imports | `IconAliasExportAction`, `IconAliasImportAction` |
| The trash's actions | `IconAliasRestoreAction`, `IconAliasForceDeleteAction` |

[`schema.IconAlias`](https://pkg.go.dev/halogenhq.dev/halogen/schema#IconAlias) lists the aliases, [`Panel.Icons`](https://pkg.go.dev/halogenhq.dev/halogen#Panel.Icons) the method that takes them, and [`IconSet`](https://pkg.go.dev/halogenhq.dev/halogen#IconSet) a set's builder.

## See also

- **Reference** [Icon names and drawings](../../shared/icons.md)
- **How-to** [Load asset modules](../extending/asset-modules.md)
- **How-to** [Package and publish a plugin](../plugins/publish.md)
- **Explanation** [Accessibility responsibilities](../../shared/accessibility.md)
- **Testing** [Test server extensions and stores](../testing/extensions.md)
