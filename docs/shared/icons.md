---
title: "Icon names and wire values"
description: Lucide icon identifiers, custom icon registration and panel icon aliases on the wire.
type: reference
related:
  - shared/schema
  - shared/asset-module-contract
  - shared/accessibility
---

An icon is a string: a Lucide kebab-case name or a registered custom name prefixed with `custom:`.

## Wire values

```json
{
  "icon": "package",
  "activeIcon": "custom:stock-box"
}
```

The contract enumerates Lucide names from release `1.85.0`. `LucideIcon` is that finite set, not arbitrary SVG or a component name. The release is recorded as `LucideVersion` in `icons.schema.json`; core exposes `LUCIDE_VERSION` for renderer checks.

A custom value matches `custom:[a-z0-9]+(-[a-z0-9]+)*`. An absent optional icon leaves the component's normal presentation. `null` is valid only where the containing property explicitly allows it.

## Custom nodes

Register the suffix, without `custom:`, in an asset module. An `IconNode` is an array of SVG tag-and-attribute pairs.

```ts {title="resources/js/halogen-extensions.ts"}
import { registerHalogenIcon } from '@halogenhq/core/registry';

registerHalogenIcon('stock-box', [
    ['rect', { x: 4, y: 4, width: 16, height: 16, rx: 2 }],
    ['path', { d: 'M4 10h16M12 4v6' }],
]);
```

The renderer draws the node with surrounding text color. Register a name once; duplicate icon names throw. A custom icon registration doesn't register a field or a page, and icons have their own registry namespace.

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

[Panel icons](../rust/panels/icons.md) covers alias declarations. Application components can draw an icon through the React renderer's `Icon` export, using a schema icon value.

## Renderer checks

A renderer pins its icon package to the contract's release. Pass that exact dependency value to `runCorpus`; an incompatible release fails conformance. Keep the full supported icon set available even when the application's first page uses only a few icons.

## Accessible meaning

An icon beside a visible label is decoration. An icon-only action needs an accessible name identifying the operation. A status icon must have text or another non-color cue. Replacing an alias must preserve that meaning and the surrounding control's focus behavior.

## See also

- Explanation: [Declarations and renderers](../rust/concepts/schema-and-renderers.md)
- How-to: [Implement a renderer](write-a-renderer.md)
- Testing: [Frontend conformance](frontend-conformance.md)
