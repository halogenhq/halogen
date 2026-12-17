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

`Icon` names a shape: a Lucide icon, or a custom one that an icon set draws or your asset module registers. `IconAlias` names a place in the [panel](index.md) whose own icon you replace, and an `IconSet` brings drawings of its own with an icon for those places.

## Usage

Shop imports `Department` from `crate::admin` and assigns a cart to Sales and a store to Catalog. The same `panel()` replaces the dashboard and table search icons. Keep your renderer registration when applying these calls.

::include[../../../rust/examples/shop/docs/panels/src/icons.rs#panels/icons/1]{meta='title="src/admin/mod.rs"'}

You can also give icons to actions, columns, entries and enum variants. The control supplies the size and text color. Give an icon-only control an accessible label.

## Built-in names

Look up the kebab-case name in the [icon catalog](../../shared/icons.md) and use the corresponding constant. For example, `shopping-cart` maps to `Icon::ShoppingCart`. Qualify names such as `Icon::Box` and `Icon::User`. Rust rejects an unknown constant.

`halogen::schema::LUCIDE_VERSION` identifies the catalog release shared with the renderer. Each response carries the shapes of the icons that it names, the ones that your closures pick for a record included, so they show with the page. A name that only your browser component knows [loads its shape](../../shared/icons.md#icons-in-your-components) on first use.

## Custom shapes

Draw your own shapes on the server with an icon set of your application's. Shop's set, `ShopIcons`, draws the shop's mark and gives it to the dashboard's item in the sidebar:

::include[../../../rust/examples/shop/docs/panels/src/icons.rs#panels/icons/2]{meta='title="src/admin/mod.rs"'}

The set's `DRAWINGS` embed `icons.json` beside the module, an object from each icon's name to its SVG elements on a 24-by-24 grid:

```json {title="src/admin/icons.json"}
{
    "shop-icons-mark": [
        ["path", { "d": "M5 8h14l-1 13H6z", "fill": "currentColor", "stroke": "none" }],
        ["path", { "d": "M9 8V6a3 3 0 0 1 6 0v2" }]
    ]
}
```

Each name starts with the set's ID, `shop-icons`, and `Icon::custom("shop-icons-mark")` names the mark wherever an icon goes. The panel's responses carry its drawing beside the values that name it, so the mark shows in the first paint and in a [server-rendered](../deployment/server-rendering.md) page, with no Node. [What a drawing holds](../../shared/icons.md#what-a-drawing-holds) lists the shapes and attributes that an element may use.

A name that only your browser component gives has no drawing in a response. Register it in a loaded [asset module](../extending/asset-modules.md), with its SVG nodes on the same grid:

```ts {title="resources/js/halogen-extensions.ts"}
import { registerHalogenIcon } from '@halogenhq/core/registry';

registerHalogenIcon('shop-badge', [
    ['rect', { x: 4, y: 4, width: 16, height: 16, rx: 2 }],
    ['path', { d: 'M4 10h16M12 4v6' }],
]);
```

A registered icon draws once the page hydrates, and its space stays empty before that. Registering the same name twice in the browser throws an error. Use kebab case for every custom name: an invalid one fails constant evaluation or panics when `Icon::custom` runs.

## Icon sets

An icon set is a crate's, or your application's, `IconSet`: an ID, the drawings that its `DRAWINGS` embed, and the icon that its `ICONS` give each place where the panel shows an icon of its own. Filament's sets come from Blade Icons packages. A Halogen set travels with the panel's responses instead, since the browser runs none of the server's code.

### Add a set

Add a published set to the panel with `Panel::icon_set::<S>()`, as `.icon_set::<halogen_phosphor_icons::Phosphor>()`, after `cargo add` of its crate. Its icons go wherever an icon goes, by their `Icon::custom` names, such as `Icon::custom("phosphor-icons-house")`, and a set's crate may export them as constants.

The drawings are the application's, as Lucide's are: once a panel adds a set, every panel's response that names one of its icons carries its drawing. The set's ID keeps its names apart from another set's.

### How sets layer

Each place takes the icon of the last set that gives it one, in the order that the panel adds them, and the panel's own [`icons`](#interface-aliases) win over every set's, whichever call comes first. A set added twice layers once. A place that neither gives an icon keeps the renderer's own.

### The rules of a set

The panel checks each set when it boots, and fails with every problem at once when a set breaks a rule:

- Its ID is kebab-case, such as `phosphor-icons`, and isn't `halogen` or under `halogen-`.
- `DRAWINGS` is a JSON object, and each name in it is kebab-case and starts with the ID and a hyphen.
- Each drawing is a list of one or more elements, each one of SVG's basic shapes with its geometry and paint attributes as text, as [What a drawing holds](../../shared/icons.md#what-a-drawing-holds) lists them.
- Each custom icon in `ICONS` is one that the set draws. A Lucide icon there is allowed.
- No other set has its ID with other drawings, or draws one of its names. Two sets whose IDs start alike, as `phosphor` and `phosphor-icons`, can both draw `phosphor-icons-house`, so give each an ID that no other's starts with.

A set whose name lacks its ID fails the boot:

```text
the panel at `/admin` can't boot:
- the icon set `ShopIcons`: it draws `shop-mark`, a name that isn't kebab-case or doesn't start with its ID and a hyphen
```

### Publish a set

`make:halogen-icon-set` writes the [repository](../reference/commands.md#makehalogen-icon-set) of a set under `packages/`: its crate with `icons.json`, a square for each place until you draw it, the set's type, a test, and the CI, release and compatibility workflows. Publish it as you publish a [plugin crate](../plugins/publish.md).

A published set gives every place an icon of its own. Its test checks it with [`assert_icon_set_conforms::<S>()`](../testing/extensions.md#check-a-renderer), which runs the boot's rules and names each `IconAlias` that the set leaves to the renderer. The [plugin directory](../plugins/publish.md#list-it-in-the-plugin-directory) lists icon sets, and its `icon-set` check runs the same assertion and asks the first page for every alias of each Halogen release that the set allows.

## Interface aliases

Each call to `Panel::icons` adds replacements, and the last assignment to an alias wins. The panel's own replacements win over its icon sets'. An action alias changes every placement of that built-in action.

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

The [`Icon` reference](https://docs.rs/halogen/latest/halogen/struct.Icon.html) lists the built-in constants, and the [`IconSet` reference](https://docs.rs/halogen/latest/halogen/trait.IconSet.html) a set's items.

## See also

- **Reference** [Icon names and drawings](../../shared/icons.md)
- **How-to** [Load asset modules](../extending/asset-modules.md)
- **How-to** [Package and publish a plugin](../plugins/publish.md)
- **Explanation** [Accessibility responsibilities](../../shared/accessibility.md)
- **Testing** [Test server extensions and stores](../testing/extensions.md)
