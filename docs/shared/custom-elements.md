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

A custom element gives every renderer the same component of your application. The panel sets its props as properties, and the element draws its content and dispatches the [element contract](element-contract.md)'s events.

Declare the component and its props on the server first, as your language's [element guide](../rust/extending/custom-elements.md) shows, and list its name in an asset module that targets custom elements. This guide writes three elements over Shop's products: a render hook's notice of the products low on stock, and the [stock filter](../rust/extending/custom-components.md#add-a-filter) and [shelf tag](../rust/extending/custom-components.md#add-a-layout) that the custom components guide declares.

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

The constructor reads no property that the panel sets. Connecting twice is safe, and the setter works while the element is detached. Remove listeners and observers that reach outside the element in `disconnectedCallback`, and add them again on connection.

## Register the definition

`registerHalogenElement` from `@halogenhq/core/registry` maps the server's component name to the element's tag and the module that defines it:

```ts {title="resources/js/halogen-extensions.ts"}
import { registerHalogenElement } from '@halogenhq/core/registry';

registerHalogenElement('StockNotice', 'shop-stock-notice',
    () => import('./halogen/elements/stock-notice'));
registerHalogenElement('StockSlider', 'shop-stock-slider',
    () => import('./halogen/elements/stock-slider'));
registerHalogenElement('ShelfTag', 'shop-shelf-tag',
    () => import('./halogen/elements/shelf-tag'));
```

Each module defines the tag that its registration promises, and each name matches the server's declaration and the asset module's list. The registration throws when:

- the tag isn't a lowercase name that starts with a letter and holds a hyphen, as `shop-stock-notice` is;
- the tag starts with Halogen's own `halogen-`;
- the name is a built-in component's, or starts with `Halogen/`;
- the name is already registered, since components, pages and elements share one set of names.

## Receive the properties for your kind

Each kind receives the props of the server's component as properties:

| Kind | Properties |
|---|---|
| Field | `component`, its schema with your props, `value`, `controlId`, `describedBy`, `error`, `disabled`, `options` and `upload` |
| Column | `column`, `value` and `record` |
| Entry | `component` and `value` |
| Filter | `filter`, `value` and `labelId` |
| Layout | `component` and `slotNames` |
| Widget | `widget` and `data` |
| Render hook | `props`, and in a hook of each table row, `recordKey` |
| Page | `pageTitle`, `maxContentWidth`, `props` and the page's shared props, such as `auth` and `panel` |

A field gets `controlId` and `describedBy`, and a page `pageTitle`, where a renderer's component gets `id`, `ariaDescribedBy` and `title`, since an element has properties of those names already. A field's, column's or entry's `value` is `null` when the record holds none.

A field that [offers options](../rust/extending/custom-components.md#offer-options-to-search), such as a plugin's tags, finds them through `options`, as a select does. `options.search(text)` resolves to a page of the options whose labels match, and `options.labels(values)` to the labels of values outside that page. A field that [takes files](../rust/extending/custom-components.md#take-files) sends each through `upload(file)`, which resolves to the token that the value holds in the file's place. Each rejects for a field that offers no options or takes no files.

Core's type for each kind, such as `HalogenFieldElement<P>` or `HalogenFilterElement<P>`, types what an element receives. The [element contract](element-contract.md#properties) describes each property.

## Emit field and layout changes

A field dispatches a bubbling `halogen-change` with its value as `detail`, and its native control's `focusout` marks it touched. A page may dispatch `halogen-layout` with its title and breadcrumbs:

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

A field's label, helper text and error are outside the element. Draw the real control in the light DOM with `controlId` as its `id`, set its `aria-describedby` from `describedBy`, say when it's invalid and honor `disabled`. The element draws no field wrapper of its own.

## Write a filter's control

A filter's element draws its control and dispatches `halogen-change` with the filter's value, an object of the fields that the server's input reads, and the list visits itself with it. `undefined` turns the filter off. Its `value` is the filter's in the query string, whose values are strings, and `filter.props` holds the props of its declaration:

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

The filter's label names both thumbs through `labelId`. The element sends the bounds when a thumb comes to rest, and the filter's chip and the list's **Reset** turn it off. The server reads a value that decodes as the filter's input, and leaves the list unfiltered by one that doesn't.

## Place a layout's children

The panel renders a layout's children in the element's light DOM, each with a `slot` attribute that `slotNames` lists. The element draws its own markup in an open shadow root, with a `<slot>` of each name:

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

The fields stay in the light DOM, so they keep their labels, their errors and the theme's utilities. The shadow root's markup reads the panel's tokens, which inherit into it as CSS custom properties, and styles of its own, since the theme's utility classes don't reach it. Keep the root open: a closed one hides its slots from the children's `assignedSlot` and its markup from accessibility checks.

## Style and verify

Style the light DOM with the panel's tokens and the utilities that your theme compiles. A module of plain JavaScript is served as it is. One written in TypeScript, as these are, goes through the asset module's build, which emits every file to deploy.

Test assignment before connection, updates after it, removal and connection again. For a field, test its label, its changes, its blur, the keyboard and its disabled state. For a filter, test its label and the value that the list's URL gives it, and for a layout, each child in its slot.

A renderer passes `runElements`, and a plugin checks its own elements with `runPluginElements`, as [Test frontend contracts and accessibility](frontend-conformance.md) shows. Those suites check the contract. Your own tests cover the element's markup and behaviour.

## See also

- Reference: [Custom element properties, events and lifecycle](element-contract.md)
- How-to: [Draw custom fields, columns, entries and hook content](custom-components.md)
- How-to: [Build and style a theme](themes.md)
- Testing: [Test frontend contracts and accessibility](frontend-conformance.md)
