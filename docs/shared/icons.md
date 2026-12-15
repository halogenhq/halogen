---
title: "Icon names and drawings"
description: Lucide icon identifiers, the drawings that travel with them, custom icon registration and panel icon aliases.
type: reference
related:
  - shared/schema
  - shared/asset-module-contract
  - shared/accessibility
---

An icon is a string: a Lucide kebab-case name or a registered custom name prefixed with `custom:`. The response that names a Lucide icon carries its drawing, so the icon shows with the page's first render.

## Wire values

```json
{
  "icon": "package",
  "activeIcon": "custom:stock-box"
}
```

The contract enumerates Lucide names from release `1.85.0`. `LucideIcon` is that finite set, not arbitrary SVG or a component name. The release is recorded as `LucideVersion` in `icons.schema.json`; core exposes `LUCIDE_VERSION` for renderer checks.

A custom value matches `custom:[a-z0-9]+(-[a-z0-9]+)*`. An absent optional icon leaves the component's normal presentation. `null` is valid only where the containing property explicitly allows it.

## Drawings

An `iconNodes` map holds the drawings of the Lucide icons that the values beside it name. Each is an `IconNode`, an array of SVG tag-and-attribute pairs on a 24-by-24 grid:

```json
{
  "label": "Catalog",
  "icon": "package",
  "iconNodes": {
    "package": [
      ["path", { "d": "M11 21.73a2 2 0 0 0 2 0l7-4A2 2 0 0 0 21 16V8a2 2 0 0 0-1-1.73l-7-4a2 2 0 0 0-2 0l-7 4A2 2 0 0 0 3 8v8a2 2 0 0 0 1 1.73z" }],
      ["path", { "d": "M12 22V12" }],
      ["polyline", { "points": "3.29 7 12 12 20.71 7" }],
      ["path", { "d": "m7.5 4.27 9 5.15" }]
    ]
  }
}
```

A map holds each drawing once, however many values name it. It sits in the prop that names the icons, because the browser keeps some props across visits and loads others after the page.

| Drawings | Icons |
|---|---|
| The page's `iconNodes` | Those of the page's own props, such as its header actions and sub-navigation |
| `iconNodes` in `panel`, a navigation group, the user menu, the tenant menu, `resource`, a widget's data, a page of notifications, a broadcast notification or a JSON answer | Those of the object that holds it |
| `recordIconNodes` beside `records` | Those that a column or a record action picks for each record |
| `iconNodes` beside the flashed `toasts` | Those of the toasts |

A map is absent when nothing beside it names a Lucide icon, and it never holds a custom one.

Core keeps the drawings that a response brought for the rest of the session. `iconNode(name)` returns one, and [`keepPageIconNodes` and `keepIconNodes`](write-a-renderer.md#draw-the-icons) read them from a response. `requestJson` reads an answer's.

## Custom nodes

Register the suffix, without `custom:`, in an asset module. The node has the same shape as a Lucide drawing.

```ts {title="resources/js/halogen-extensions.ts"}
import { registerHalogenIcon } from '@halogenhq/core/registry';

registerHalogenIcon('stock-box', [
    ['rect', { x: 4, y: 4, width: 16, height: 16, rx: 2 }],
    ['path', { d: 'M4 10h16M12 4v6' }],
]);
```

The renderer draws the node with the surrounding text color. Register a name once; duplicate icon names throw. A custom icon registration doesn't register a field or a page, and icons have their own registry namespace.

## Panel aliases

`IconAlias` names the places where a panel supplies its own icons. `panel.icons` maps these aliases to valid `Icon` values. Aliases select a place, whereas values select a drawing. The complete alias set is:

| Alias | Place |
|---|---|
| `dashboardNavigationItem` | Dashboard navigation |
| `sidebarGroupCollapseButton` | Collapsible sidebar group |
| `topbarOpenDatabaseNotificationsButton` | Notification bell |
| `themeSwitcherLightButton`, `themeSwitcherDarkButton`, `themeSwitcherSystemButton` | Theme choices |
| `userMenuLogoutButton` | Logout |
| `tablesSearchField`, `tablesFiltersTriggerButton` | Table search and filters |
| `createAction`, `viewAction`, `editAction`, `deleteAction` | Record operations |
| `attachAction`, `detachAction`, `associateAction`, `dissociateAction` | Relation operations |
| `exportAction`, `importAction` | Data transfer |
| `restoreAction`, `forceDeleteAction` | Trash operations |

[Panel icons](../rust/panels/icons.md) covers alias declarations.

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

A name that only your component knows, as here, has no drawing in the response. The renderer loads it on first use through Lucide's own module, whose map of every icon is about 31 kB. To avoid that request, import the icon from your framework's Lucide package into your asset module.

## Renderer checks

A renderer pins its icon package to the contract's release. Pass that exact dependency value to `runCorpus`; an incompatible release fails conformance. Keep the full supported icon set available even when the application's first page uses only a few icons.

## Accessible meaning

An icon beside a visible label is decoration. An icon-only action needs an accessible name identifying the operation. A status icon must have text or another non-color cue. Replacing an alias must preserve that meaning and the surrounding control's focus behavior.

## See also

- Explanation: [Declarations and renderers](../rust/concepts/schema-and-renderers.md)
- How-to: [Implement a renderer](write-a-renderer.md)
- Testing: [Frontend conformance](frontend-conformance.md)
