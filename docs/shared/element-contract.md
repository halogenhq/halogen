---
title: The custom element contract
description: The properties, events, lifecycle and styling rules by which every renderer hosts a component written as a custom element.
type: reference
related:
  - extending/custom-elements
  - extending/asset-modules
  - extending/renderer-integration
  - shared/javascript-core
prerequisites:
  - concepts/schema-and-renderers
---

A custom element receives the same properties and events under every renderer.

| Kind | Rust type implements | Element type |
|---|---|---|
| Field | `halogen::custom::CustomField` | `HalogenFieldElement<P>` |
| Column | `halogen::custom::CustomColumn` | `HalogenColumnElement<P>` |
| Entry | `halogen::custom::CustomEntry` | `HalogenEntryElement<P>` |
| Widget | `halogen::widgets::CustomWidget` | `HalogenWidgetElement<P>` |
| Render hook | `halogen::HookComponent` | `HalogenHookElement<P>` |
| Page | `halogen::custom::CustomPage` | `HalogenPageElement<P>` |

The generic `P` is the Rust props struct exported to TypeScript. These types come from `@halogenhq/core`.

## Registration

Use an asset module targeting `halogen::CustomElements`:

```js {title="public/halogen/elements.js"}
import { registerHalogenElement } from '@halogenhq/core/registry';

registerHalogenElement('StockStepper', 'app-stock-stepper', () => import('./components/stock-stepper.js'));
```

| Argument | What it is |
|---|---|
| `name` | The Rust type's `COMPONENT` |
| `tag` | The element's tag, which the loaded file passes `customElements.define` |
| `load` | A function that imports the file that defines the element |

The registry rejects a tag that fails `^[a-z][a-z0-9._]*-[a-z0-9._-]*$` or starts with `halogen-`. It also rejects built-in component names, names under `Halogen/`, and names already registered as a component, page or element. The browser applies its custom-element naming rules when the definition runs.

Names are case-sensitive. Application generators use the `app-` tag prefix; plugin elements use their plugin's ID. `defineHalogenElement` caches the loader's promise for the page load and checks that the imported file defines the registered tag.

## Properties

The renderer assigns JavaScript properties before the element connects, then updates those properties on the mounted element. Define a setter for each property the element reads.

| Kind | Properties |
|---|---|
| Field | `component` (the field's schema, with your props as `component.props`), `value`, `controlId`, `describedBy`, `error`, `disabled` |
| Column | `column` (the column's schema, with your props as `column.props`), `value`, `record` |
| Entry | `component` (the entry's schema, with your props as `component.props`), `value` |
| Widget | `widget` (the widget's schema), `data` (your `CustomWidget` struct) |
| Render hook | `props` (your `HookComponent`'s props) |
| Page | `pageTitle`, `maxContentWidth`, `props` (your `CustomPage`'s props) |

Some property names differ from those of a renderer component:

| A renderer's component receives | The element receives | Because |
|---|---|---|
| `id` | `controlId` | Every element has an `id` property already |
| `ariaDescribedBy` | `describedBy` | A renderer may reject a camelCase `aria` prop as a misspelt ARIA attribute |
| `title` | `pageTitle` | Every element has a `title` property already |

The layout draws a custom page's server-provided header actions. The page element doesn't receive them.

## Events

| Event | Dispatched by | Detail | What the panel does |
|---|---|---|---|
| `halogen-change` | A field | The field's value | Writes the value into the form, as it writes a built-in field's |
| `focusout` (native) | A field's control | | Marks the field touched, which a [live field](../rust/forms/live-fields.md) sends to the server |
| `halogen-layout` | A page | `{ title?, breadcrumbs? }` | Shows the title and the breadcrumbs in the panel's layout |

Dispatch `halogen-change` as a bubbling `CustomEvent`, from the element or a child control. Its `detail` is the form value.

`@halogenhq/core` exports `HALOGEN_CHANGE`, `HALOGEN_LAYOUT` and `HalogenLayoutDetail`. The layout detail contains optional `title` and `breadcrumbs`; each breadcrumb has `title` and optional `href`.

## Lifecycle

Use `connectedCallback` to render the element's content. In `disconnectedCallback`, remove listeners attached outside the element and stop timers or subscriptions.

Setters can run before connection. Store their values, and guard DOM rendering with `this.isConnected` when it requires a connected element. Subsequent renderer updates keep the element mounted and assign its properties again.

## Light DOM

Render into the element's children. A field's external label must reach the input identified by `controlId`, and the input's descriptions must reach the helper text and error. Shadow DOM breaks those connections and prevents the panel's theme utilities from styling the content.

The element supplies only the field control.

## Styling

Read the panel's [design tokens](../rust/extending/themes.md#override-the-tokens), such as `--border` and `--muted-foreground`, directly or through Tailwind utilities. The tokens inherit the panel's colors, mode and density.

Application elements get additional utilities from a [custom theme](../rust/extending/themes.md) scanning `public/halogen`. Plugin elements can carry CSS in their [asset module](../rust/extending/asset-modules.md#stylesheets). Use [CSS hooks](css-hooks.md) to target parts of the surrounding panel.

## When an element can't render

A failed loader or missing definition produces a notice in the component's place. A custom page uses the error page inside the layout. The browser console distinguishes the loading and definition failures:

```text
halogen: the module of the custom element app-stock-stepper failed to load: …
halogen: the module of StockStepper defines no custom element app-stock-stepper
```

Other parts of the page remain usable.

## Types

[JavaScript packages](javascript-core.md) lists the exported types. Use the element types in TypeScript or JSDoc:

```js
/** @typedef {import('@halogenhq/core').HalogenFieldElement<import('./stock-stepper.schema').StockStepperProps>} Field */
```

The props generic checks your data alongside the properties required by the component kind.

## Testing

`runElements` in `@halogenhq/conformance` checks each kind: property assignment, field label and value handling, blur, widget and hook props, and custom-page layout events and header actions. See [The package suites](../rust/extending/renderer-integration.md) for the renderer test adapter.

## See also

- How-to: [Write a component for every renderer](../rust/extending/custom-elements.md)
- Reference: [Asset modules](../rust/extending/asset-modules.md)
- Reference: [The renderer contract](../rust/extending/renderer-integration.md)
