---
title: "Icons"
description: Choose Lucide and custom icons, draw your own from an icon set, and replace the panel’s interface icons by alias.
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

`schema.Icon` names a shape: a Lucide icon, through a constant such as `schema.IconStore`, or a custom one that an icon set draws or your asset module registers. `schema.IconAlias` names a place in the panel's interface whose own icon you replace, and a `halogen.IconSet` brings drawings of its own with an icon for those places.

## Usage

Pass icons to navigation groups and items, actions, columns and entries, and replace the panel's own with `Panel.Icons`:

::include[../../../go/examples/shop/docs/panels/icons/admin/panel.go#panels/icons/1]{meta='title="admin/panel.go"'}

Icons inherit their control's size and text color. Give a control whose icon replaces visible text an accessible label.

## Built-in names

Package `schema` has a constant for each icon of Lucide's catalog, named `Icon` and the icon's words: `shopping-cart` is `schema.IconShoppingCart`, so a misspelt icon fails to compile. `schema.LucideVersion` is the catalog's release, `1.89.0`, and the renderer draws that same release. Each response carries the shapes of the icons that it names, the ones that your functions pick for a record included, so they show with the page. A name that only your browser component knows [loads its shape](../../shared/icons.md#icons-in-your-components) on first use.

An `Icon` is a string, the icon's name in the schema, so a name that your application stores converts with `schema.Icon(name)`.

**Checked at boot:** a name that isn't in the catalog fails the panel's boot check, for each icon that the panel, its icon sets, navigation groups, resources, relation managers, pages and dashboards declare, and the application doesn't start:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel names the icon "dashboard", which isn't one of Lucide 1.89.0's: use a name that lucide.dev lists, or register a custom icon and name it with schema.CustomIcon
```

The boot check reads what the builders declare. An icon that a function returns for each record, such as a column's `IconFunc`, and one that a notification or a widget's `Content` picks as a request runs, isn't known until that request, so the boot check doesn't see it. [Icon API](https://pkg.go.dev/halogenhq.dev/halogen/schema#Icon).

## Custom shapes

Draw your own shapes on the server with an icon set of your application's. Shop's set, `shopIcons`, draws the shop's mark and gives it to the dashboard's item in the sidebar:

::include[../../../go/examples/shop/docs/panels/icons/mark/panel.go#panels/icons/2]{meta='title="admin/panel.go"'}

The set embeds `icons.json` beside the package, an object from each icon's name to its SVG elements on a 24-by-24 grid:

```json {title="admin/icons.json"}
{
    "shop-icons-mark": [
        ["path", { "d": "M5 8h14l-1 13H6z", "fill": "currentColor", "stroke": "none" }],
        ["path", { "d": "M9 8V6a3 3 0 0 1 6 0v2" }]
    ]
}
```

Each name starts with the set's ID, `shop-icons`, and `schema.CustomIcon("shop-icons-mark")` names the mark wherever an icon goes. The panel's responses carry its drawing beside the values that name it, so the mark shows in the first paint and in a [server-rendered](../deployment/server-rendering.md) page, with no Node. [What a drawing holds](../../shared/icons.md#what-a-drawing-holds) lists the shapes and attributes that an element may use.

A name that only your browser component gives has no drawing in a response. Register it in a loaded [asset module](../extending/asset-modules.md), with its SVG nodes on the same grid:

```ts {title="resources/js/halogen-extensions.ts"}
import { registerHalogenIcon } from '@halogenhq/core/registry';

registerHalogenIcon('shop-badge', [
    ['rect', { x: 4, y: 4, width: 16, height: 16, rx: 2 }],
    ['path', { d: 'M4 10h16M12 4v6' }],
]);
```

A registered icon draws once the page hydrates, and its space stays empty before that. Registering the same name twice in the browser throws an error. Use kebab case for every custom name, since the boot check refuses one that isn't:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel names the custom icon "Shop Badge", whose name isn't in kebab case: name it with schema.CustomIcon, such as schema.CustomIcon("shop-mark")
```

## Icon sets

An icon set is a module's, or your application's, `*halogen.IconSet`: an ID, the drawings that `halogen.NewIconSet` takes, and the icon that its `Icons` give each place where the panel shows an icon of its own. Filament's sets come from Blade Icons packages. A Halogen set travels with the panel's responses instead, since the browser runs none of the server's code.

### Add a set

Add a published set to the panel with `Panel.IconSet`, as `.IconSet(phosphoricons.New())`, after `go get` of its module. Its icons go wherever an icon goes, by their custom names, such as `schema.CustomIcon("phosphor-icons-house")`, and a set's module may export them as variables.

The drawings are the application's, as Lucide's are: once a panel adds a set, every panel's response that names one of its icons carries its drawing. The set's ID keeps its names apart from another set's.

### How sets layer

Each alias takes the icon of the last set that gives it one, in the order that the panel adds them, and the panel's own [`Icons`](#interface-aliases) win over every set's, whichever call comes first. A set added twice, the same value or one with the same ID and drawings, layers once. An alias that neither gives an icon keeps the renderer's own.

### The rules of a set

The panel's `Register` checks each set, and joins every problem that it finds:

- Its ID is kebab-case, such as `phosphor-icons`, and isn't `halogen` or under `halogen-`.
- Its drawings are a JSON object, and each name in it is kebab-case and starts with the ID and a hyphen.
- Each drawing is a list of one or more elements, each one of SVG's basic shapes with its geometry and paint attributes as text, as [What a drawing holds](../../shared/icons.md#what-a-drawing-holds) lists them.
- Each custom icon that its `Icons` give is one that the set draws. A Lucide icon there is allowed, and must be in the catalog.
- No other set has its ID with other drawings, or draws one of its names. Two sets whose IDs start alike, as `phosphor` and `phosphor-icons`, can both draw `phosphor-icons-house`, so give each an ID that no other's starts with.

A set whose name lacks its ID fails the boot, and the application doesn't start:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's icon set shop-icons: it draws "shop-mark", a name that isn't kebab-case under its ID: name it shop-icons-<name>, such as shop-icons-house
```

### Publish a set

`make:halogen-icon-set` writes the [repository](../reference/commands.md#makehalogen-icon-set) of a set under `packages/`: its module with `icons.json`, a square for each alias until you draw it, the set's `New`, a test, and the CI, release and compatibility workflows. Publish it as you publish a [plugin module](../plugins/publish.md).

A published set gives every alias an icon of its own. Its test checks it with [`halogentest.AssertIconSetConforms(t, set)`](../testing/extensions.md#check-a-renderer), which runs the boot's rules and names each `IconAlias` that the set leaves to the renderer. The [plugin directory](../plugins/publish.md#list-it-in-the-plugin-directory) lists icon sets, and its `icon-set` check runs the same assertion and asks the first page for every alias of each Halogen release that the set allows.

## Interface aliases

`Panel.Icons` takes a `map[schema.IconAlias]schema.Icon` and adds its replacements to those of earlier calls. A later value for the same alias takes precedence, and the panel's own replacements win over its icon sets'. The aliases are constants of package `schema`:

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

An action alias applies to each placement of that built-in action. [`schema.IconAlias`](https://pkg.go.dev/halogenhq.dev/halogen/schema#IconAlias) lists the aliases, [Icons API](https://pkg.go.dev/halogenhq.dev/halogen#Panel.Icons) the method that takes them, [`IconSet`](https://pkg.go.dev/halogenhq.dev/halogen#IconSet) a set's builder, and [the icon contract](../../shared/icons.md) describes their wire representation.

## See also

- **Reference** [Icon names and drawings](../../shared/icons.md)
- **How-to** [Load asset modules](../extending/asset-modules.md)
- **How-to** [Package and publish a plugin](../plugins/publish.md)
- **Explanation** [Accessibility responsibilities](../../shared/accessibility.md)
- **Testing** [Test server extensions and stores](../testing/extensions.md)
