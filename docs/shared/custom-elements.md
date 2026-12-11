---
title: "Build a custom element"
description: Implement renderer-independent application content using properties, light DOM and bubbling value events.
type: how-to
related:
  - shared/element-contract
  - shared/asset-module-contract
  - shared/frontend-conformance
prerequisites:
  - shared/schema
---

A custom element gives every renderer the same application component. The panel assigns its properties; the element renders light-DOM content and dispatches the documented events.

Before writing it, declare the component and its props with the [edition element guide](../rust/extending/custom-elements.md). List its name in a custom-elements asset module. The example below is read-only hook content showing the supplied low-stock count.

## Define an element

The component receives `{ lowStockCount: number }` as `props`. A setter handles updates before and after connection without rebuilding its DOM.

```ts {title="resources/js/halogen/elements/stock-notice.ts"}
class StockNotice extends HTMLElement {
    #props = { lowStockCount: 0 };
    #output: HTMLParagraphElement | undefined;

    set props(value: { lowStockCount: number }) {
        this.#props = value;
        this.#render();
    }

    connectedCallback(): void {
        if (!this.#output) {
            this.#output = document.createElement('p');
            this.#output.className = 'text-sm text-muted-foreground';
            this.append(this.#output);
        }
        this.#render();
    }

    #render(): void {
        if (this.#output) {
            this.#output.textContent = String(this.#props.lowStockCount);
        }
    }
}

customElements.define('shop-stock-notice', StockNotice);
```

Its enclosing hook content should label the count through the application's catalog. Text is assigned with `textContent`; no HTML interpolation is needed for the data.

The constructor can't rely on properties assigned by the renderer. Connection is safe to repeat, and the property setter also works while detached. If you add event listeners or observers outside the element, release them in `disconnectedCallback` and restore them on connection.

## Register the definition

```ts {title="resources/js/halogen-extensions.ts"}
import { registerHalogenElement } from '@halogenhq/core/registry';

registerHalogenElement('StockNotice', 'shop-stock-notice',
    () => import('./halogen/elements/stock-notice'));
```

The module must define the promised tag. The component name must match the server declaration and manifest. Use a lowercase hyphenated tag outside `halogen-`. Components, pages and elements share a name registry.

## Receive the properties for your kind

A field receives schema and value plus `controlId`, `describedBy`, `error` and `disabled`. A column receives `column`, `value` and `record`; an entry receives `component` and `value`. Widgets receive `widget` and `data`. A page receives `pageTitle`, `maxContentWidth` and `props`.

TypeScript can check an element against `HalogenFieldElement<P>` or the corresponding kind from core. The [element contract](element-contract.md#properties) lists every assigned property and its lifecycle.

## Emit field and layout changes

A field dispatches a bubbling `halogen-change` with the value as `detail`. The native control's `focusout` marks it touched. A page can dispatch `halogen-layout` with title and breadcrumbs.

```ts {title="resources/js/halogen/elements/value-events.ts"}
import { HALOGEN_CHANGE, HALOGEN_LAYOUT } from '@halogenhq/core';

export function setFieldValue(element: HTMLElement, value: unknown): void {
    element.dispatchEvent(new CustomEvent(HALOGEN_CHANGE, {
        bubbles: true,
        detail: value,
    }));
}

export function setPageTitle(element: HTMLElement, title: string): void {
    element.dispatchEvent(new CustomEvent(HALOGEN_LAYOUT, {
        bubbles: true,
        detail: { title },
    }));
}
```

A field's label and descriptions live outside the element. Render the real control in light DOM, give it `controlId`, forward `describedBy`, expose invalid state and honor disabled state. The element doesn't draw another outer field wrapper.

## Style and verify

Use inherited panel tokens and utility classes compiled into the application theme. Plain JavaScript elements can be served without transpilation; TypeScript imports require the asset-module build. Deploy every imported file.

Test assignment before connection, updates after connection, removal and reconnection. For fields, also test label activation, value changes, blur, keyboard use and disabled behavior. `runElements` verifies the renderer's hosting contract; application checks verify your internal DOM and interaction.

## See also

- Reference: [Element lifecycle](element-contract.md)
- How-to: [Build a theme](themes.md)
- Reference: [Asset modules](asset-module-contract.md)
- Testing: [Frontend conformance](frontend-conformance.md)
