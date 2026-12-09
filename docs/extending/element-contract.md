---
title: The custom element contract
description: The properties, events, lifecycle and styling rules by which every renderer hosts a component written as a custom element.
type: reference
related:
  - extending/custom-elements
  - extending/asset-modules
  - extending/renderer-contract
  - reference/javascript
prerequisites:
  - extending/renderers
---

Every renderer hosts a component written as a custom element by the same contract, so an element written once runs on all of them.

The contract covers six kinds of component, one for each Rust trait that names a component of an [asset module](asset-modules.md). `@halogenhq/core` types each kind's element, generic over the props struct that ts-rs exports:

| Kind | Rust type implements | Element type |
|---|---|---|
| Field | `halogen::custom::CustomField` | `HalogenFieldElement<P>` |
| Column | `halogen::custom::CustomColumn` | `HalogenColumnElement<P>` |
| Entry | `halogen::custom::CustomEntry` | `HalogenEntryElement<P>` |
| Widget | `halogen::widgets::CustomWidget` | `HalogenWidgetElement<P>` |
| Render hook | `halogen::HookComponent` | `HalogenHookElement<P>` |
| Page | `halogen::custom::CustomPage` | `HalogenPageElement<P>` |

## Registration

An asset module whose target is `halogen::CustomElements` registers each element with `registerHalogenElement` from `@halogenhq/core/registry`:

```js {title="public/halogen/elements.js"}
import { registerHalogenElement } from '@halogenhq/core/registry';

registerHalogenElement('StockStepper', 'app-stock-stepper', () => import('./components/stock-stepper.js'));
```

| Argument | What it is |
|---|---|
| `name` | The Rust type's `COMPONENT` |
| `tag` | The element's tag, which the loaded file passes `customElements.define` |
| `load` | A function that imports the file that defines the element |

`registerHalogenElement` throws when:

- the tag doesn't match `^[a-z][a-z0-9._]*-[a-z0-9._-]*$`;
- the tag starts with `halogen-`, Halogen's own prefix;
- the name is a built-in component's, is in Halogen's `Halogen/` namespace, or is registered already.

Names are case-sensitive. Tags must be lowercase; `halogen-` is reserved. The check validates the tag's shape, but the browser also enforces its own custom-element name rules when `customElements.define` runs.

The renderer calls `load` the first time a page shows the component, once per page load, and renders the tag once the platform defines it. The generators tag an application's own elements with the `app-` prefix; a plugin uses its ID, as in `stock-alerts-notice`.

## Properties

The renderer sets each prop as a property of the same name on the element, before the element connects, and again in place on every render. The element defines a property for each prop it reads, such as a setter that renders again.

| Kind | Properties |
|---|---|
| Field | `component` (the field's schema, with your props as `component.props`), `value`, `controlId`, `describedBy`, `error`, `disabled` |
| Column | `column` (the column's schema, with your props as `column.props`), `value`, `record` |
| Entry | `component` (the entry's schema, with your props as `component.props`), `value` |
| Widget | `widget` (the widget's schema), `data` (your `CustomWidget` struct) |
| Render hook | `props` (your `HookComponent`'s props) |
| Page | `pageTitle`, `maxContentWidth`, `props` (your `CustomPage`'s props) |

Three props take other names than a renderer's own component gets them under:

| A renderer's component receives | The element receives | Because |
|---|---|---|
| `id` | `controlId` | Every element has an `id` property already |
| `ariaDescribedBy` | `describedBy` | A renderer may reject a camelCase `aria` prop as a misspelt ARIA attribute |
| `title` | `pageTitle` | Every element has a `title` property already |

A page element doesn't receive the header actions: the panel's layout draws them, from the server, above the element.

## Events

| Event | Dispatched by | Detail | What the panel does |
|---|---|---|---|
| `halogen-change` | A field | The field's value | Writes the value into the form, as it writes a built-in field's |
| `focusout` (native) | A field's control | | Marks the field touched, which a [live field](../forms/live-fields.md) sends to the server |
| `halogen-layout` | A page | `{ title?, breadcrumbs? }` | Shows the title and the breadcrumbs in the panel's layout |

`halogen-change` is a `CustomEvent` that bubbles, so an element may dispatch it from its control or from itself. `@halogenhq/core` exports the names as `HALOGEN_CHANGE` and `HALOGEN_LAYOUT`, and the detail of `halogen-layout` as `HalogenLayoutDetail`, whose breadcrumbs are `{ title, href? }` items.

## Lifecycle

The lifecycle is the platform's:

- `connectedCallback` mounts the element: it renders its content into itself.
- `disconnectedCallback` unmounts it: it removes listeners it added outside itself and stops what it started.
- A property setter runs on every render, before and after the element connects, so it renders again only while `this.isConnected`.

The renderer keeps the element mounted while the component stays on the page. It updates properties on that element in place.

## Light DOM

The element renders into its own children, never into a shadow root:

- The panel's label points to a field's control by the `controlId` that the element gives it, and to its helper text and error through `aria-describedby`. Neither reaches into a shadow root.
- The theme's utilities style only content outside a shadow root.

Around a field element, the panel draws the label, the helper text and the error, as around a renderer's own component. The element renders only its control.

## Styling

An element styles itself with the panel's [design tokens](themes.md#override-the-tokens), as CSS variables such as `var(--border)` and `var(--muted-foreground)`, or as the Tailwind utilities that read them, such as `border-input`. Both follow light and dark mode, the panel's colors and its density.

- An application's elements get their utilities from its [custom theme](themes.md), which names `public/halogen` as a source.
- A plugin's elements bring their stylesheet with the plugin's module, through [`AssetModule::stylesheets`](asset-modules.md#stylesheets), linked after the panel's own.
- The panel's [CSS hooks](css-hooks.md) mark the layout's parts with attributes that hold from one release to the next, which an element's stylesheet may target.

## When an element can't render

A module that fails to load, or that loads and never defines the registered tag, renders as a notice that names the component, and the rest of the page keeps working. The browser's console reports which:

```text
halogen: the module of the custom element app-stock-stepper failed to load: …
halogen: the module of StockStepper defines no custom element app-stock-stepper
```

A custom page in that state shows the panel's error page inside the layout, with the sidebar in place.

## Types

```js
/** @typedef {import('@halogenhq/core').HalogenFieldElement<import('./stock-stepper.gen').StockStepperProps>} Field */
```

The element types are `HTMLElement` with the kind's properties, so an editor that reads JSDoc or TypeScript checks each setter against the props struct of the Rust side. [`@halogenhq/core` and `@halogenhq/react`](../reference/javascript.md) lists every exported type.

## Conformance

`@halogenhq/conformance`'s `runElements` registers a fixture element of each kind and checks that a renderer hosts it by this contract: a field's label names the element's control, its value arrives as a property, `halogen-change` writes the form's value and `focusout` marks it touched; a column's and an entry's value show; a widget's and a render hook's props arrive; a page's `halogen-layout` sets its title. [The renderer contract](renderer-contract.md#the-package-suites) describes the suite.

## See also

- How-to: [Write a component for every renderer](custom-elements.md)
- Reference: [Asset modules](asset-modules.md)
- Reference: [The renderer contract](renderer-contract.md)
