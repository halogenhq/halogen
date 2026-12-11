---
title: "Custom element properties, events and lifecycle"
description: Properties, events, connection order and styling shared by every custom-element host.
type: reference
related:
  - shared/custom-elements
  - shared/renderer-contract
  - shared/frontend-conformance
---

A custom element receives JavaScript properties and emits DOM events. Every renderer hosts it with the same contract.

## Registration

`registerHalogenElement(name, tag, load)` connects a schema component name to a custom-element definition. The loader imports the file that calls `customElements.define` for that tag.

```ts {title="resources/js/halogen-extensions.ts"}
import { registerHalogenElement } from '@halogenhq/core/registry';

registerHalogenElement('StockNotice', 'shop-stock-notice',
    () => import('./halogen/elements/stock-notice'));
```

A tag is lowercase and contains a hyphen. `halogen-` is reserved. Component names can't be built-in names or start with `Halogen/`; components, pages and elements share duplicate-name checks.

## Properties

| Kind | Core type | Assigned properties |
|---|---|---|
| Field | `HalogenFieldElement<P>` | `component`, `value`, `controlId`, `describedBy`, `error`, `disabled` |
| Column | `HalogenColumnElement<P>` | `column`, `value`, `record` |
| Entry | `HalogenEntryElement<P>` | `component`, `value` |
| Widget | `HalogenWidgetElement<P>` | `widget`, `data` |
| Hook | `HalogenHookElement<P>` | `props` |
| Page | `HalogenPageElement<P>` | `pageTitle`, `maxContentWidth`, `props` |

Field and entry schemas carry application data in `component.props`; columns use `column.props`. A widget receives its custom data as `data`. Properties aren't JSON-encoded HTML attributes.

The element uses `controlId` instead of the component's `id`, `describedBy` instead of `ariaDescribedBy`, and `pageTitle` instead of `title`. These avoid platform-property and renderer conflicts. Page header actions stay in the panel layout and aren't assigned to the element.

## Events

| Event | Source | Detail | Result |
|---|---|---|---|
| `halogen-change` | Field | Value to submit | Updates the form store |
| Native `focusout` | Field control | Native event | Marks touched and enables live blur behavior |
| `halogen-layout` | Page | `{ title?, breadcrumbs? }` | Updates layout title and breadcrumbs |

Core exports the event names as `HALOGEN_CHANGE` and `HALOGEN_LAYOUT`. Change events must bubble. A layout breadcrumb has `title` and optional `href`.

```ts {title="resources/js/halogen/elements/change.ts"}
import { HALOGEN_CHANGE } from '@halogenhq/core';

export function changeValue(element: HTMLElement, value: unknown): void {
    element.dispatchEvent(new CustomEvent(HALOGEN_CHANGE, {
        detail: value,
        bubbles: true,
    }));
}
```

## Lifecycle

The renderer loads the definition, creates the element, assigns properties before connection and updates them in place on later renders. The constructor must not depend on assigned props. Render initial content in `connectedCallback`; property setters handle later values.

Keep connection idempotent. Remove listeners, subscriptions and observers in `disconnectedCallback`. Repeated connection must not duplicate controls or handlers. Don't rebuild a focused input on each value update.

## Light DOM and styling

Render controls into light DOM. The panel renders the field's label, helper text and errors outside the element. A light-DOM input with `id = controlId` lets the label find it. Assign `describedBy` to `aria-describedby`, expose invalid state and honor `disabled`.

Use panel tokens and utilities compiled into the theme. Shadow DOM isolates both label relationships and inherited utility styles, so it doesn't meet this hosting contract.

## Loading failures

`defineHalogenElement` caches the definition promise. A rejected loader or a module that fails to define its promised tag resolves as unavailable and logs its cause. The renderer shows a notice, or an error page for a custom page, while other content stays usable.

## Testing

`runElements` checks every kind, including property assignment, label targeting, field changes and blur, widget and hook data, and page layout events with header actions. Add application checks for disconnection, repeated updates and keyboard operation.

## See also

- How-to: [Build a custom element](custom-elements.md)
- Reference: [Asset loading](asset-module-contract.md)
- Testing: [Frontend conformance](frontend-conformance.md)
