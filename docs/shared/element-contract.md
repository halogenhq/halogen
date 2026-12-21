---
title: "Custom element properties, events and lifecycle"
description: The properties, events, connection order, slots and styling that every renderer gives a custom element of each kind.
type: reference
related:
  - extending/custom-elements
  - shared/renderer-contract
  - shared/frontend-conformance
---

A custom element receives JavaScript properties and dispatches DOM events. Every renderer hosts it by the same contract, so one element serves the panel whatever draws it.

## Registration

`registerHalogenElement(name, tag, load)` binds a component's name in the schema to a custom element. `load` imports the module that calls `customElements.define` for `tag`.

```ts {title="resources/js/halogen-extensions.ts"}
import { registerHalogenElement } from '@halogenhq/core/registry';

registerHalogenElement('StockNotice', 'shop-stock-notice',
    () => import('./halogen/elements/stock-notice'));
```

The call throws when the tag isn't lowercase, starting with a letter and holding a hyphen, or starts with `halogen-`. It throws when the name is a built-in component's or filter's, starts with `Halogen/`, or is already registered: components, pages and elements share one set of names.

## A plugin's custom elements

An application's custom-element modules load on every panel that lists them. A plugin's are its fallback: the panel loads them only when the plugin has no module for the panel's renderer.

| The plugin has modules for | A React panel loads | A panel of another renderer loads |
|---|---|---|
| Custom elements | The custom elements | The custom elements |
| React and custom elements | The React module | The custom elements |
| React | The React module | Nothing, and the panel refuses to boot where the plugin renders a component |

The choice covers the plugin as a whole. Once it has a module for the panel's renderer, a component that only its custom elements register fails the boot, so give both targets the same names. The panel reads no other plugin's modules, nor the application's, to fill a gap.

## Properties

| Kind | Core type | Properties |
|---|---|---|
| Field | `HalogenFieldElement<P, V>` | `component`, `value`, `options`, `upload`, `controlId`, `describedBy`, `error`, `disabled` |
| Column | `HalogenColumnElement<P, V>` | `column`, `value`, `record` |
| Entry | `HalogenEntryElement<P, V>` | `component`, `value` |
| Filter | `HalogenFilterElement<P>` | `filter`, `value`, `labelId` |
| Layout | `HalogenLayoutElement<P>` | `component`, `slotNames` |
| Widget | `HalogenWidgetElement<P>` | `widget`, `data` |
| Hook | `HalogenHookElement<P>` | `props`, and `recordKey` in a hook of each row of a table |
| Page | `HalogenPageElement<P>` | `pageTitle`, `maxContentWidth`, `props` |

`P` is the type of the element's own props, and `V` the type of the value that a field writes and a column or an entry shows. Both come from the component's `.schema.json`, the value from its `$defs`. A field's, an entry's and a layout's own props are in `component.props`, a column's in `column.props` and a filter's in `filter.props`. A widget receives its data as `data`. Each property is a JavaScript value, never JSON in an HTML attribute, so the element defines a property, such as a setter, for each one it reads.

A field's, a column's and an entry's `value` is `null` for a record that holds none. A field's control takes `controlId` rather than the component's `id`, `describedBy` rather than `ariaDescribedBy`, and a page takes `pageTitle` rather than `title`, since `id` and `title` are the element's own platform properties.

A field's `options` is a `FieldOptions`, which asks the field's options route as a select does. `options.search(text)` resolves to a page of the options whose labels match `text`. `options.labels(values)` resolves to the options of the values that the field holds outside that page, and to `[]` for no values, without a request. Each option is a `SelectOption` with its `value` and `label`. Both answer for a field that [offers options](../extending/custom-components.md#offer-options-to-search), such as a plugin's tags, and reject for one that doesn't. The object stays the same while the field's route and its path in the form do.

A field's `upload` is a `FieldUpload`, which sends a file to the panel's upload route for the field. `upload(file, { signal, onProgress })` resolves to the token that the field's value holds in the file's place, once the route has checked the file against the field's rules, which `component.upload` gives the picker too. It answers for a field that [takes files](../extending/custom-components.md#take-files), such as a plugin's media. It rejects for one that doesn't, and for a file that breaks a rule, whose message `uploadError` from `@halogenhq/core/upload` reads. The form's save waits for the uploads that are on their way.

A filter's `value` is the filter's in the list's query string: a string, a list of strings, or an object of its fields, and `undefined` while the filter is off. Its control takes its name from the label whose id is `labelId`, through `aria-labelledby`.

The panel draws what surrounds the element from the schema: a column's tooltip and description, a filter's chips, a layout's place in its parent's grid and its visibility, and a page's header with its actions, which the element doesn't receive. A lazy column's cell holds the panel's placeholder, and no element, until the page's `lazyStates` holds the row's value.

## Events

| Event | Source | Detail | Result |
|---|---|---|---|
| `halogen-change` | Field | The value to submit, a `V` or `null` | Updates the form's state |
| `halogen-change` | Filter | The filter's value, or `undefined` to turn it off | Visits the list with the filter's value |
| Native `focusout` | A field's control | The native event | Marks the field touched, and runs its live update on blur |
| `halogen-layout` | Page | `{ title?, breadcrumbs? }` | Sets the layout's title and breadcrumbs |

Core exports the event names as `HALOGEN_CHANGE` and `HALOGEN_LAYOUT`, and the detail of `halogen-layout` as `HalogenLayoutDetail`. A change event bubbles. A breadcrumb has a `title` and an optional `href`.

```ts {title="resources/js/halogen/elements/change.ts"}
import { HALOGEN_CHANGE } from '@halogenhq/core';

export function changeValue(element: HTMLElement, value: unknown): void {
    element.dispatchEvent(new CustomEvent(HALOGEN_CHANGE, {
        detail: value,
        bubbles: true,
    }));
}
```

## Slots

A layout element holds the components of its `children`, which the panel renders, each in a `<div>` of the element's light DOM. Each `<div>`'s `slot` attribute is the matching name of `slotNames`: `child-0`, `child-1` and on, in their order, as core's `layoutSlot(index)` gives them.

The element attaches an open shadow root, `this.attachShadow({ mode: 'open' })`, with its own markup, and places each child with a `<slot>` of its name. A child without a slot in the shadow root doesn't show. The root is open because a closed one hides its slots from the children's `assignedSlot` and its markup from accessibility checks, so neither the conformance suites nor axe could check the layout.

The children stay in the light DOM, so a field keeps its label, its errors and the theme's utilities, and the form's state reaches them as it reaches any field. `slotNames` changes when the layout's children do, and the element updates its slots in place.

## Lifecycle

The renderer loads the definition, creates the element, sets its properties before it connects, and sets them again in place on each later render. The constructor reads no property: `connectedCallback` draws the first content, and the setters draw later values.

Connection repeats, and connecting twice duplicates no control or listener. `disconnectedCallback` removes the listeners, subscriptions and observers that reach outside the element. An update keeps a focused control in place rather than rebuilding it.

## Light DOM and styling

Every kind but a layout draws into its light DOM and attaches no shadow root. The panel renders a field's label, helper text and errors outside the element, and a filter's label above it. A light-DOM control whose `id` is `controlId`, or whose `aria-labelledby` is `labelId`, takes that label. A field's control sets `aria-describedby` from `describedBy`, says when it's invalid, and honors `disabled`.

Style with the panel's tokens and the utilities that the theme compiles. A shadow root would cut a control off from its label and from those utilities. A layout's shadow root therefore holds only its own markup, which takes the panel's tokens, the CSS custom properties that inherit into it, and its own styles, while its children stay in the light DOM.

## Loading failures

`defineHalogenElement(name)` loads the definition once and keeps its promise, which resolves to the tag. A loader that rejects, or a module that doesn't define the registered tag, resolves to `undefined` and logs its cause. The renderer shows a notice in the element's place, which names the component and the asset modules that the panel loads, and the rest of the page stays usable.

## Testing

`runElements` checks each kind as a renderer hosts it, and fails a case on a console error or an axe violation:

- A field: its label and control, its value and change, its blur, and the requests of its options and its upload
- A column's cell, given the record's value, and a lazy column's cell once the page's lazy states hold it
- A filter: its label, value and change, which filters the list
- A layout's fields in its slots, each labelled and given its value
- An entry's value under its label, a widget's data under its heading, and a hook's props in each place, a row's with its key
- A page's `halogen-layout` and its header's actions

`runPluginElements` checks a plugin's own elements by the same contract. It gives a field `options` that find none and an `upload` that refuses every file, unless the case gives its own. It fails an element other than a layout that attaches a shadow root, and a layout that attaches no open one. Add your own checks for disconnection, repeated updates and keyboard use.

## See also

- How-to: [Build a custom element](../extending/custom-elements.md#build)
- Reference: [Asset module contract](asset-module-contract.md)
- Reference: [Renderer contract](renderer-contract.md)
- Testing: [Frontend conformance](frontend-conformance.md)
