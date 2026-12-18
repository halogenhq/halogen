---
title: "Icons"
description: Name Lucide and custom icons, draw your own in an icon set, publish a set as a crate, and replace the panel’s own icons.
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

`Icon` names a shape: one of Lucide's, such as `Icon::ShoppingCart`, or a custom one that an icon set draws or your asset module registers. `IconAlias` names a place where the [panel](index.md) shows an icon of its own, and `IconSet` is a package of drawings that gives those places icons.

## Usage

Shop gives its Sales group a cart and its Catalog group a store, and replaces the dashboard's and the table search's own icons. `Department` is Shop's navigation enum, in `crate::admin`.

::include[../../../rust/examples/shop/docs/panels/src/icons.rs#panels/icons/1]{meta='title="src/admin/mod.rs"'}

An icon goes wherever a builder takes one: a navigation group or item, a resource's `navigation_icon`, an action, a column, an entry, and an enum's variant through `#[derive(HasIcon)]` and its `#[icon(..)]`. It takes its control's size and text color. Give a control that shows an icon in place of its text an accessible label.

## Built-in names

Each Lucide icon is an associated constant of `Icon`. Find its kebab-case name in the [icon catalog](../../shared/icons.md) and write it in PascalCase: `shopping-cart` is `Icon::ShoppingCart`. Since the icons are constants rather than enum variants, `Icon::Box` and `Icon::User` never shadow Rust's `Box` or your `User`. A misspelt constant fails to compile.

`halogen::schema::LUCIDE_VERSION` is the catalog's release, `1.89.0`, which the renderer draws too. Each response carries the drawings of the icons that it names, the ones that your closures pick for a record included, so they show in the first paint. A Lucide name that only your browser component knows [loads its drawing](../../shared/icons.md#icons-in-your-components) on first use.

## Custom shapes

An icon set of your application's own draws shapes on the server. Shop's `ShopIcons` draws the shop's mark and gives it to the dashboard's item in the sidebar:

::include[../../../rust/examples/shop/docs/panels/src/icons.rs#panels/icons/2]{meta='title="src/admin/mod.rs"'}

`DRAWINGS` embeds `icons.json` from beside the module: an object from each icon's name to its SVG elements, on a 24-by-24 grid.

```json {title="src/admin/icons.json"}
{
    "shop-icons-mark": [
        ["path", { "d": "M5 8h14l-1 13H6z", "fill": "currentColor", "stroke": "none" }],
        ["path", { "d": "M9 8V6a3 3 0 0 1 6 0v2" }]
    ]
}
```

Each name starts with the set's ID, `shop-icons`, and `Icon::custom("shop-icons-mark")` names the mark wherever an icon goes, in a `const` too. A response that names the mark carries its drawing, so it shows in the first paint and in a [server-rendered](../deployment/server-rendering.md) page, with no Node. [What a drawing holds](../../shared/icons.md#what-a-drawing-holds) lists the shapes and attributes that an element may use.

A custom name that only your browser component gives has no drawing in a response. Register its drawing in a loaded [asset module](../extending/asset-modules.md), on the same grid:

```ts {title="resources/js/halogen-extensions.ts"}
import { registerHalogenIcon } from '@halogenhq/core/registry';

registerHalogenIcon('shop-badge', [
    ['rect', { x: 4, y: 4, width: 16, height: 16, rx: 2 }],
    ['path', { d: 'M4 10h16M12 4v6' }],
]);
```

A registered icon draws once the page hydrates, and its place stays empty before that. Registering a name twice throws. An icon that neither a set nor the browser draws leaves an empty space of an icon's size.

A custom name is kebab-case: lowercase letters and digits, in words joined by single hyphens. `Icon::custom` panics on any other name, and in a `const` the build fails.

## Icon sets

An icon set is a type that implements `IconSet`: its `ID`, the `DRAWINGS` that it embeds, and the `ICONS` that it gives each `IconAlias`. A crate publishes one, as a package of its own, or your application keeps one. Filament's sets are Blade Icons packages, which render on the server. A Halogen set's drawings travel in the panel's responses instead, since the browser runs none of the server's code.

### Add a set

Add a published set's crate with `cargo add`, then pass its type to `Panel::icon_set`, as `.icon_set::<halogen_phosphor_icons::Phosphor>()`. Its icons go wherever an icon goes, as `Icon::custom("phosphor-icons-house")` or the constants that its crate exports.

A set's drawings belong to the application, as Lucide's do: once one panel adds the set, any panel's response that names one of its icons carries the drawing. [`halogen:doctor`](../reference/commands.md#halogendoctor) lists each panel's sets in the order that it layers them.

### How sets layer

Each place takes the icon of the last set that gives it one, in the order that the panel adds them. The panel's own [`icons`](#interface-aliases) win over every set's, whichever call comes first. Adding the same set type twice layers it once. A place that no set and no `icons` call fills keeps the renderer's own icon.

### The rules of a set

The panel checks each set at boot and refuses to start with every problem that it finds:

- The ID is kebab-case, such as `phosphor-icons`, and isn't `halogen` or under `halogen-`.
- `DRAWINGS` is a JSON object, and each name in it is kebab-case and starts with the ID and a hyphen.
- Each drawing is a list of one or more elements. Each element is one of SVG's basic shapes, with its geometry and paint attributes as text, as [What a drawing holds](../../shared/icons.md#what-a-drawing-holds) lists them.
- Each custom icon in `ICONS` is one that the set draws. A Lucide icon there is allowed.
- No other set has the same ID with other drawings, or draws one of its names. A set whose ID starts another's, as `phosphor` does `phosphor-icons`, could draw `phosphor-icons-house` too, so give each set an ID that no other's starts with.

A name without the set's ID fails the boot:

```text
the panel at `/admin` can't boot:
- the icon set `ShopIcons`: it draws `shop-mark`, a name that isn't kebab-case or doesn't start with its ID and a hyphen
```

### Publish a set

An icon set is one of the package types that the plugin directory lists, beside plugins, themes and kits. `make:halogen-icon-set Phosphor` writes its [repository](../reference/commands.md#makehalogen-icon-set) at `packages/halogen-phosphor-icons/`, with the set's ID `phosphor-icons`:

- `rust/`, the crate: the set's type, a constant for each icon, `icons.json` with a square for each place until you draw it, a test and a README.
- The CI, release and compatibility workflows, a changelog and a license.

`--vendor` names a community set `<vendor>-halogen-<name>-icons`, and `--repository` writes the manifest's repository URL. Publish the crate as you publish a [plugin crate](../plugins/publish.md).

A published set gives every place an icon of its own. Its test calls [`assert_icon_set_conforms::<S>()`](../testing/extensions.md#check-a-renderer), which runs the boot's rules and names each `IconAlias` that the set leaves to the renderer. The [plugin directory](../plugins/publish.md#list-it-in-the-plugin-directory) lists a set as an `icon-set`. Its check runs the same assertion, then boots a panel with the set and asks the login page for the drawing of every alias's icon, on each Halogen release that the set's latest release allows.

## Interface aliases

`Panel::icons` takes pairs of an `IconAlias` and an `Icon`, and adds them to the earlier calls'. The last icon given to an alias wins, and the panel's own win over its sets'. An action's alias replaces the icon of every placement of that built-in action.

| Place | `IconAlias` |
|---|---|
| The dashboard's item in the sidebar | `DashboardNavigationItem` |
| A collapsible sidebar group's chevron | `SidebarGroupCollapseButton` |
| The header's notification bell | `TopbarOpenDatabaseNotificationsButton` |
| The user menu's themes | `ThemeSwitcherLightButton`, `ThemeSwitcherDarkButton`, `ThemeSwitcherSystemButton` |
| The user menu's logout | `UserMenuLogoutButton` |
| A table's search field and filters button | `TablesSearchField`, `TablesFiltersTriggerButton` |
| The record actions | `CreateAction`, `ViewAction`, `EditAction`, `DeleteAction` |
| A relation manager's actions | `AttachAction`, `DetachAction`, `AssociateAction`, `DissociateAction` |
| A resource's exports and imports | `ExportAction`, `ImportAction` |
| The trash's actions | `RestoreAction`, `ForceDeleteAction` |

The [`Icon` reference](https://docs.rs/halogen/latest/halogen/struct.Icon.html) lists the constants, and the [`IconSet` reference](https://docs.rs/halogen/latest/halogen/trait.IconSet.html) a set's items.

## See also

- **Reference** [Icon names and drawings](../../shared/icons.md)
- **How-to** [Load asset modules](../extending/asset-modules.md)
- **How-to** [Package and publish a plugin](../plugins/publish.md)
- **Explanation** [Accessibility responsibilities](../../shared/accessibility.md)
- **Testing** [Test server extensions and stores](../testing/extensions.md)
