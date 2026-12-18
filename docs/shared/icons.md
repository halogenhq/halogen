---
title: "Icon names and drawings"
description: Lucide and custom icon values, the drawings that travel with them, icon sets, icons that the browser registers and the panel's icon aliases.
type: reference
related:
  - panels/icons
  - shared/schema
  - shared/asset-module-contract
  - shared/accessibility
---

An icon is a string: a Lucide kebab-case name, or a custom name after `custom:`, which an icon set draws or a host's asset module registers. A response that names a Lucide icon or an icon set's icon carries its drawing, so the icon shows in the page's first render.

## Wire values

```json
{
  "icon": "package",
  "activeIcon": "custom:shop-icons-mark"
}
```

The contract's `LucideIcon` enumerates the names of Lucide's release `1.89.0`, a finite set rather than any SVG or component name. `LucideVersion` in `icons.schema.json` records the release, and core exports it as `LUCIDE_VERSION` for a renderer's checks.

A custom value matches `custom:[a-z0-9]+(-[a-z0-9]+)*`. An icon set's names start with its ID and a hyphen, so `custom:shop-icons-mark` is the `mark` of the set `shop-icons`. An optional icon that is absent leaves the component's usual look. `null` is valid only where the property that holds the icon allows it.

## Drawings

An `iconNodes` map holds the drawings of the icons that the values beside it name, by value: a Lucide icon's under its name, an icon set's under its `custom:` name. Each is an `IconNode`, a list of SVG elements on a grid of 24 by 24:

```json
{
  "label": "Catalog",
  "icon": "package",
  "activeIcon": "custom:shop-icons-mark",
  "iconNodes": {
    "package": [
      ["path", { "d": "M11 21.73a2 2 0 0 0 2 0l7-4A2 2 0 0 0 21 16V8a2 2 0 0 0-1-1.73l-7-4a2 2 0 0 0-2 0l-7 4A2 2 0 0 0 3 8v8a2 2 0 0 0 1 1.73z" }],
      ["path", { "d": "M12 22V12" }],
      ["polyline", { "points": "3.29 7 12 12 20.71 7" }],
      ["path", { "d": "m7.5 4.27 9 5.15" }]
    ],
    "custom:shop-icons-mark": [
      ["path", { "d": "M5 8h14l-1 13H6z", "fill": "currentColor", "stroke": "none" }],
      ["path", { "d": "M9 8V6a3 3 0 0 1 6 0v2" }]
    ]
  }
}
```

A map holds each drawing once, however many values name it. It sits in the prop that names the icons, since the browser keeps some props across visits and loads others after the page.

| Drawings | Icons |
|---|---|
| The page's `iconNodes` | Those of the page's own props, such as its header actions and sub-navigation |
| `panel.iconNodes` | Those of `panel.icons`, the panel's aliases |
| `iconNodes` in a navigation group, the user menu and the tenant menu | Those of the group or the menu and its items |
| `iconNodes` in `resource` | Those that the resource's schema names |
| `recordIconNodes` beside `records`, in a list, a relation manager, a table widget or a select's table | Those that a column or a record action picks for each record |
| `iconNodes` in a widget's data, a page of notifications, a broadcast notification and a JSON answer, such as an action's modal or a form's state | Those of the object that holds it |
| `iconNodes` beside the flashed `toasts` | Those of the toasts |

A map is absent when nothing beside it names an icon that has a drawing. A custom icon that no icon set draws has none, since the host's asset module draws it in the browser.

Core keeps the drawings that a response brought for the rest of the session, by the icon's value. `iconNode(name)` returns one, `custom:` names included. [`keepPageIconNodes` and `keepIconNodes`](write-a-renderer.md#draw-the-icons) read them from a response, and `requestJson` reads an answer's.

### What a drawing holds

An element of a drawing is an `IconElement`: a tag and an object of its attributes, each attribute's value a string. The tag is one of SVG's basic shapes:

| Tags | Attributes |
|---|---|
| `circle`, `ellipse`, `line`, `path`, `polygon`, `polyline`, `rect` | Geometry: `cx`, `cy`, `d`, `height`, `pathLength`, `points`, `r`, `rx`, `ry`, `transform`, `width`, `x`, `x1`, `x2`, `y`, `y1`, `y2` |
| | Paint: `clip-rule`, `fill`, `fill-opacity`, `fill-rule`, `opacity`, `stroke`, `stroke-dasharray`, `stroke-dashoffset`, `stroke-linecap`, `stroke-linejoin`, `stroke-miterlimit`, `stroke-opacity`, `stroke-width` |

An element draws over Lucide's defaults: no fill, and a stroke of the text's color 2 wide with round caps and joins. Its own attributes override them, so a filled shape sets `"fill": "currentColor", "stroke": "none"`, and a thinner line sets `"stroke-width": "1.5"`. Attributes keep their SVG names on the wire, such as `fill-rule`.

Every drawing of Lucide's release keeps to these rules. An icon set's drawings reach every user's browser from a package, so the panel refuses at boot a set with any other tag or attribute, such as a `script`, an `image`, an `on*` handler, an `href` or a `style`. [The rules of a set](../rust/panels/icons.md#the-rules-of-a-set) lists the rest of what the boot checks.

## Icon sets

An icon set is a package of drawings, with the icon that it gives each [panel alias](#panel-aliases). A panel adds it on the server, and nothing of it reaches the browser but values and drawings:

- Its icons are `custom:` values whose names start with the set's ID, and any value that a response sends may name one.
- A response that names one of its icons carries the icon's drawing in the `iconNodes` beside it.
- `panel.icons` holds the icon of each alias that the panel's sets and its own icons give, the panel's own over its sets'.

[Icon sets](../rust/panels/icons.md#icon-sets) covers adding, writing and publishing one.

## Custom nodes

A custom name that only the browser gives, such as one that a host's component picks, has no drawing in a response. Register its name without `custom:` in an asset module, as a node of the same shape as a drawing:

```ts {title="resources/js/halogen-extensions.ts"}
import { registerHalogenIcon } from '@halogenhq/core/registry';

registerHalogenIcon('shop-badge', [
    ['rect', { x: 4, y: 4, width: 16, height: 16, rx: 2 }],
    ['path', { d: 'M4 10h16M12 4v6' }],
]);
```

The renderer draws a registered node in the surrounding text's color once the page has hydrated: the server-rendered page and the first-paint shell run no asset module, and keep the icon's place empty until then. A drawing that a response brought wins over a registered node of the same name, so an icon set's icon draws in the first paint. Register a name once, since a second registration of it throws. Icons have a registry of their own, apart from the fields and the pages.

## Panel aliases

`IconAlias` names the places where a panel shows an icon of its own. `panel.icons` maps these aliases to `Icon` values, and `panel.iconNodes` draws each that has a drawing. An alias selects a place, and a value selects a drawing. These are every alias:

| Alias | Place |
|---|---|
| `dashboardNavigationItem` | The dashboard's item in the sidebar |
| `sidebarGroupCollapseButton` | The chevron of a collapsible sidebar group |
| `topbarOpenDatabaseNotificationsButton` | The bell that opens the database notifications |
| `themeSwitcherLightButton`, `themeSwitcherDarkButton`, `themeSwitcherSystemButton` | The user menu's theme choices |
| `userMenuLogoutButton` | The user menu's logout |
| `tablesSearchField`, `tablesFiltersTriggerButton` | A table's search and filters |
| `createAction`, `viewAction`, `editAction`, `deleteAction` | Record operations |
| `attachAction`, `detachAction`, `associateAction`, `dissociateAction` | Relation operations |
| `exportAction`, `importAction` | Exports and imports |
| `restoreAction`, `forceDeleteAction` | Trash operations |

An alias that `panel.icons` leaves out shows the renderer's own icon for that place. [Panel icons](../rust/panels/icons.md#interface-aliases) covers the declarations.

## Icons in your components

The React renderer's `Icon` export draws an icon value that your component receives or names:

```tsx {title="resources/js/halogen/components/shelf-label.tsx"}
import { Icon } from '@halogenhq/react';

export default function ShelfLabel({ value }: { value: string }) {
    return (
        <span>
            <Icon name="map-pin" className="size-4" /> {value}
        </span>
    );
}
```

A Lucide name that only your component knows, as here, has no drawing in the response. The renderer loads it on first use through Lucide's own dynamic module, whose map of every icon is a chunk of about 44 kB with Brotli. To avoid that request, import the icon's component from your framework's Lucide package in your asset module. A custom name that only your component knows draws from the registry, as [Custom nodes](#custom-nodes) describes.

## Renderer checks

A renderer pins its framework's Lucide package to the contract's release. Pass that exact dependency value to `runCorpus`, which fails on another release. Keep every icon of the release available, even when the application's first page uses a few.

A renderer draws a name in this order: the drawing that a response brought, for a Lucide name or a `custom:` one; then, for a `custom:` name, the registered node; then, for a Lucide name, its own dynamic icon. It draws a drawing over Lucide's defaults on the grid of 24 by 24, and passes each attribute under the name that its framework gives that SVG attribute, such as `fillRule` for `fill-rule` in React.

## Accessible meaning

An icon beside a visible label is decoration. An action shown by its icon alone needs an accessible name for the operation. A status icon needs text or another cue besides color. An alias that a panel's icons or an icon set replace keeps that meaning and the control's focus behavior.

## See also

- **Reference** [Panel icons](../rust/panels/icons.md)
- **Explanation** [Declarations and renderers](../rust/concepts/schema-and-renderers.md)
- **How-to** [Implement a renderer](write-a-renderer.md)
- **Testing** [Frontend conformance](frontend-conformance.md)
