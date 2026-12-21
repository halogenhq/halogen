---
title: Element and asset module contract
description: Register custom elements, pass typed properties and events, and load asset modules and styles for each page.
type: reference
related:
  - shared/renderer-contract
  - shared/javascript-core
  - shared/write-a-renderer
---

A custom element lets every renderer use the same control. Register its server name, browser tag and lazy loader in an asset module.

```ts {title="resources/js/halogen-extensions.ts"}
import { registerHalogenElement } from '@halogenhq/core/registry'

registerHalogenElement('StockLevel', 'shop-stock', () => import('./shop-stock'))
```

The imported module calls `customElements.define` for that tag. Use a lowercase name with a hyphen. The registry reserves `halogen-` tags, built-in names and the `Halogen/` prefix. Components, elements and pages share a namespace. Register each name once.

## Properties

Assign [properties](https://github.com/halogenhq/halogen/blob/main/packages/core/src/elements.ts) before connecting the element and update them in place. Keep objects and callbacks intact. Read application props from the declared component, column or filter, using the types generated from its schema.

| Kind | Properties and responsibilities |
|---|---|
| Field | `component`, nullable `value`, `options`, `upload`, `controlId`, `describedBy`, `error`, `disabled`. Apply the ID, description, invalid state and disabled state to the input. |
| Column | `column`, nullable `value` and projected `record` |
| Entry | `component` and nullable `value`. The panel draws the label. |
| Filter | `filter`, `value` and `labelId` for `aria-labelledby` |
| Layout | `component` and ordered `slotNames` |
| Widget | `widget` and `data` |
| Render hook | `props` and optional `recordKey` for a row |
| Page | `pageTitle`, `maxContentWidth` and `props`. The shell owns the header actions. |

A field can call `options.search(text)` and `options.labels(values)` when the server supplies choices. For files, await `upload(file, { signal, onProgress })` and submit the [token](routes.md#uploads). These calls reject when the field lacks the corresponding capability.

## Events

Dispatch bubbling custom events with the payload in `detail`. For example, forward edits from a text control.

```ts
function sendValue(control: HTMLInputElement) {
    control.dispatchEvent(new CustomEvent('halogen-change', {
        bubbles: true,
        detail: control.value,
    }))
}
```

| Event | Payload and effect |
|---|---|
| `halogen-change` on a field | Send the typed value or `null` to clear. |
| `halogen-change` on a filter | Send its fields or `undefined` to clear and revisit the list. |
| Native `focusout` | The renderer marks the field touched and can run a blur update. |
| `halogen-layout` on a page | Set optional `title` and `breadcrumbs`. Each breadcrumb has `title` and optional `href`. |

## Lifecycle and slots

Render controls into light DOM so external labels, descriptions and theme rules reach them. Preserve focus and selection across property changes. Attach listeners in `connectedCallback` and release them in `disconnectedCallback`.

For a layout, expose a named slot in its open shadow root for each `slotNames` entry. The renderer owns the light DOM children and assigns `child-0`, `child-1` and subsequent names with `layoutSlot`.

## Asset modules [#asset-module-contract]

An ES module registers elements or lazy default exports for components and pages.

```ts {title="resources/js/reports.ts"}
import { registerHalogenPage } from '@halogenhq/core/registry'

registerHalogenPage('StockReport', () => import('./stock-report'))
```

The server declaration lists target, components, pages, stylesheets and schema version. A plugin must declare the version. An application can omit it. A declared version must match the panel.

An application can target the chosen renderer or custom elements. For each plugin select its matching renderer modules first. Use that plugin's element modules only if it has no matching renderer module. Check that its own modules cover the names it uses.

Use absolute public paths without queries or fragments, or embedded files under `/vendor/{namespace}/`. Namespaces take ASCII letters, digits, dots, underscores and hyphens. Avoid an initial dot, `halogen` and the `halogen-` prefix.

### Vite builds

Build in ES library mode in a dedicated directory. Leave the [shared imports](renderer-contract.md#the-import-map) external. Keep the entry filename stable. Write `manifest.json` beside it and hash chunk filenames. Boot checks the entry and follows static and dynamic imports from its matching manifest item. A standalone module needs no manifest.

`panel.assetModules` gives each entry a hashed `url`. Embedded chunks resolve through the import map. Public builds use their hashed filenames. A stale entry hash gets `no-cache`.

Load modules without component or page lists across the panel. A plugin listing `pages` or `components` loads with matching page names, component props and scoped hooks. Put global icons and editor extensions in a module without either list. Wait for `stylesheets` and imports together. For deferred props, check `moduleLoading` before reporting a missing registration.

### Failure behavior

A missing entry, invalid manifest, missing imported chunk or mismatched entry filename fails boot. Rebuild into a separate directory. At runtime, use `describeMissing` to distinguish a failed module, an unregistered name and a missing declaration. Check exact spelling and deployed paths. Keep a failed component's notice in place and a failed page inside the layout. A failed stylesheet leaves the page usable without its styles.
