---
title: Custom Elements
description: Write a stock control that works across renderers and sends its value through the form.
type: how-to
api:
  rust: halogen::CustomElements
  go: halogenhq.dev/halogen.CustomElements
related:
  - extending/custom-components
  - extending/asset-modules
  - shared/element-contract
  - extending/render-hooks
---

A custom element lets every renderer use the same browser implementation of a component.

::include[../../rust/examples/shop/docs/extending/src/custom_elements.rs#extending/custom-elements/2]{meta='title="src/admin/components/stock_stepper.rs"'}

::include[../../go/examples/shop/docs/extending/custom-elements/admin/stock_stepper.go#extending/custom-elements/2]{meta='title="admin/stock_stepper.go"'}

Run `laravel make:halogen-component StockStepper --element` for the field declaration and browser files. Match the integer stock and step in the [props schema](custom-components.md#draw). Bind the field to :rust[`Product::stock`]:go[`&p.Stock`].

## Options

| Option | Rust | Go | Does |
|---|---|---|---|
| Display | `--column`, `--entry` | `--column`, `--entry` | Generates a table cell or infolist entry. |
| Content | `--widget`, `--hook` | `--widget`, `--hook` | Generates widget or render hook content with `--element`. |
| Page | `--custom --element` | `--custom --element` | Generates a [custom page](../panels/pages.md#custom-pages) with `make:halogen-page`. |
| Target | `CustomElements` | `halogen.CustomElements{}` | Loads the module on any renderer. |

## Build the element [#build]

The panel sets properties before the element connects and updates them in place. Create the input once so a change of props leaves focus and selection intact. Put it in the light DOM so the panel's label can name it.

```js {title="public/halogen/components/stock-stepper.js"}
class StockStepper extends HTMLElement {
    #input = document.createElement('input');

    constructor() {
        super();
        this.#input.type = 'number';
        this.#input.addEventListener('input', () => {
            const units = this.#input.valueAsNumber;
            this.dispatchEvent(new CustomEvent('halogen-change', {
                bubbles: true,
                detail: Number.isNaN(units) ? null : units,
            }));
        });
    }

    connectedCallback() {
        if (!this.contains(this.#input)) this.append(this.#input);
    }

    set component(field) { this.#input.step = String(field.props.step); }
    set value(units) { this.#input.value = units ?? ''; }
    set disabled(state) { this.#input.disabled = state; }
    set controlId(id) { this.#input.id = id; }
    set error(message) { this.#input.setAttribute('aria-invalid', String(Boolean(message))); }
    set describedBy(ids) {
        if (ids) this.#input.setAttribute('aria-describedby', ids);
        else this.#input.removeAttribute('aria-describedby');
    }
}

customElements.define('app-stock-stepper', StockStepper);
```

The form takes the bubbling event's `detail` as the value. The native `focusout` marks the field touched. Avoid dispatching a change from the value setter, which also runs when the form resets. Remove any listeners on external objects when the element disconnects.

## Register the definition

The browser entry maps the component name to a lowercase tag and a module that defines it. Start the tag with a letter and include a hyphen. Halogen reserves `halogen-` for tags and `Halogen/` for names. Components, pages and elements share a registry, so choose a unique name outside the built-ins.

```js {title="public/halogen/elements.js"}
import { registerHalogenElement } from '@halogenhq/core/registry';

registerHalogenElement('StockStepper', 'app-stock-stepper',
    () => import('./components/stock-stepper.js'));
```

Serve both files under `public/halogen`. List the component on the panel's [asset module](asset-modules.md). The browser loads its definition on first use.

::include[../../rust/examples/shop/docs/extending/src/custom_elements.rs#extending/custom-elements/5]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/extending/custom-elements/admin/panel.go#extending/custom-elements/5]{meta='title="admin/panel.go"'}

## Choose the properties and events

Use the [element contract](../shared/element-contract.md) to type the properties, for example `HalogenFieldElement` from `@halogenhq/core`. Read values directly from properties. Use `textContent` for text from a record.

| Kind | What to read or send |
|---|---|
| Field | Read `component.props` and the nullable `value`. Use [options](custom-components.md#offer-options-to-search) and [upload](custom-components.md#take-files) as in a renderer component. |
| Column or entry | Read `column`, `record` and `value` for a cell, or `component` and `value` for an entry. |
| Filter | Read `filter`, `value` and `labelId`. Send `halogen-change` with the filter object or `undefined` to clear it. |
| Layout | Read `component` and `slotNames`. Create a named slot for each child in the shadow root. Leave the children in the light DOM. |
| Widget or hook | Read `widget` and `data` for a widget, `props` and any `recordKey` for a hook. |
| Page | Read `pageTitle`, `maxContentWidth`, `props` and shared props. Send a bubbling `halogen-layout` with `title` or `breadcrumbs` in its detail. |
