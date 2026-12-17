---
title: "Build a custom element"
description: Implement renderer-independent application content with properties, light DOM, slots and bubbling value events.
type: how-to
related:
  - shared/element-contract
  - shared/asset-module-contract
  - shared/frontend-conformance
prerequisites:
  - shared/schema
---

A custom element gives every renderer the same component of your application. The panel assigns its properties, and the element draws its content and dispatches the [element contract](element-contract.md)'s events.

Declare the component and its props first, as the [edition's element guide](../rust/extending/custom-elements.md) shows, and list its name in an asset module that targets custom elements. This guide writes three of Shop's elements: a notice of the products low on stock, a filter of the stock between two bounds, and a shelf tag that holds the product's prices.

## Define an element

The notice receives `{ lowStockCount: number }` as `props`. Its setter draws each value, before and after connection, without rebuilding its content:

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

The hook content around it labels the count with your catalog's words. The element writes the count with `textContent`, so no data is read as HTML.

The constructor reads no property that the renderer assigns. Connecting twice is safe, and the setter works while the element is detached. Listeners and observers that reach outside the element are removed in `disconnectedCallback` and added again on connection.

## Register the definition

```ts {title="resources/js/halogen-extensions.ts"}
import { registerHalogenElement } from '@halogenhq/core/registry';

registerHalogenElement('StockNotice', 'shop-stock-notice',
    () => import('./halogen/elements/stock-notice'));
registerHalogenElement('StockSlider', 'shop-stock-slider',
    () => import('./halogen/elements/stock-slider'));
registerHalogenElement('ShelfTag', 'shop-shelf-tag',
    () => import('./halogen/elements/shelf-tag'));
```

Each module defines the promised tag, and each name matches the server's declaration and the module's list. A tag is lowercase with a hyphen and doesn't start with `halogen-`. Components, pages and elements share one set of names.

## Receive the properties for your kind

A field receives its schema and value, `options`, `controlId`, `describedBy`, `error` and `disabled`. A column receives `column`, `value` and `record`, and an entry `component` and `value`. A filter receives `filter`, `value` and `labelId`, and a layout `component` and `slotNames`. A widget receives `widget` and `data`, and a page `pageTitle`, `maxContentWidth` and `props`.

A field that [offers options](../rust/extending/custom-components.md#offer-options-to-search), such as a plugin's tags, finds them through `options` as a select does: `options.search(text)` resolves to a page of the options whose labels match, and `options.labels(values)` to those of the values that the field holds outside that page. Both reject for a field that offers none.

Core's type for each kind, such as `HalogenFieldElement<P>` or `HalogenFilterElement<P>`, types the properties an element receives. The [element contract](element-contract.md#properties) lists every property each kind receives.

## Emit field and layout changes

A field dispatches a bubbling `halogen-change` with its value as `detail`, and its native control's `focusout` marks it touched. A page may dispatch `halogen-layout` with its title and breadcrumbs.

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

A field's label and descriptions are outside the element. Draw the real control in the light DOM with `controlId` as its `id`, set its `aria-describedby` from `describedBy`, say when it's invalid and honor `disabled`. The element draws no field wrapper of its own.

## Write a filter's control

A filter's element draws its control and dispatches `halogen-change` with the filter's value, an object of the fields that the server's input reads, and the list visits itself with it; `undefined` turns the filter off. Its `value` is the filter's in the query string, whose values are strings, and `filter.props` holds the props of its declaration:

```ts {title="resources/js/halogen/elements/stock-slider.ts"}
import { HALOGEN_CHANGE, type FilterValue, type HalogenFilterElement } from '@halogenhq/core';

class StockSlider extends HTMLElement {
    #min = Object.assign(document.createElement('input'), { type: 'range', min: '0' });
    #max = Object.assign(document.createElement('input'), { type: 'range', min: '0' });
    #bounds: Record<string, FilterValue> = {};

    constructor() {
        super();
        this.addEventListener('change', (event) => {
            event.stopPropagation();
            const detail = { min: this.#min.value, max: this.#max.value };
            this.dispatchEvent(new CustomEvent(HALOGEN_CHANGE, { bubbles: true, detail }));
        });
    }

    set filter(filter: HalogenFilterElement<{ most: number }>['filter']) {
        this.#min.max = this.#max.max = String(filter.props.most);
        this.#render();
    }

    set labelId(id: string) {
        this.#min.setAttribute('aria-labelledby', id);
        this.#max.setAttribute('aria-labelledby', id);
    }

    set value(value: FilterValue | undefined) {
        this.#bounds = typeof value === 'object' && !Array.isArray(value) ? value : {};
        this.#render();
    }

    connectedCallback(): void {
        if (!this.contains(this.#min)) {
            this.append(this.#min, this.#max);
        }
    }

    #render(): void {
        const { min, max } = this.#bounds;
        this.#min.value = typeof min === 'string' ? min : '0';
        this.#max.value = typeof max === 'string' ? max : this.#max.max;
    }
}

customElements.define('shop-stock-slider', StockSlider);
```

The filter's label above the element names both thumbs through `labelId`. The element sends the bounds when a thumb comes to rest, and the filter's chip and the list's **Reset** turn it off. The server reads a value once it decodes as the filter's input, and ignores one that doesn't.

## Place a layout's children

A layout's element draws its own markup in a shadow root and places the components it holds, which the panel renders in its light DOM, each under the slot that `slotNames` names, with a `<slot>` of each name:

```ts {title="resources/js/halogen/elements/shelf-tag.ts"}
import type { HalogenLayoutElement } from '@halogenhq/core';

class ShelfTag extends HTMLElement {
    #root = this.attachShadow({ mode: 'open' });
    #component: HalogenLayoutElement<{ currency: string }>['component'] | undefined;
    #slotNames: string[] = [];

    set component(component: HalogenLayoutElement<{ currency: string }>['component']) {
        this.#component = component;
        this.#render();
    }

    set slotNames(names: string[]) {
        this.#slotNames = names;
        this.#render();
    }

    #render(): void {
        const tag = document.createElement('section');
        tag.setAttribute('aria-label', `Prices in ${this.#component?.props.currency ?? ''}`);
        tag.style.cssText = 'display: grid; gap: 0.75rem; padding: 1rem;'
            + ' border: 1px dashed var(--border); border-radius: var(--radius);';
        tag.append(...this.#slotNames.map((name) => Object.assign(document.createElement('slot'), { name })));
        this.#root.replaceChildren(tag);
    }
}

customElements.define('shop-shelf-tag', ShelfTag);
```

The fields stay in the light DOM, so they keep their labels, their errors and the theme's utilities. The shadow root's markup takes the panel's tokens, which inherit into it as CSS custom properties, and styles of its own, since the theme's utility classes don't reach it.

## Style and verify

Style the light DOM with the panel's tokens and the utilities that your theme compiles. An element of plain JavaScript is served without a build; one written in TypeScript, as these are, goes through the asset module's build, which emits every file to deploy.

Test assignment before connection, updates after it, removal and connection again. For a field, test its label, its changes, its blur, the keyboard and its disabled state; for a filter, its label and the value that the list's URL gives it; for a layout, each child in its slot. `runElements` checks the renderer's half of the contract, and your own checks cover the element's markup and behaviour.

## See also

- Reference: [Custom element properties, events and lifecycle](element-contract.md)
- How-to: [Draw custom fields, columns, entries and hook content](custom-components.md)
- How-to: [Build a theme](themes.md)
- Testing: [Frontend conformance](frontend-conformance.md)
