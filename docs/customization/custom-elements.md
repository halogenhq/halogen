---
title: Custom Elements
description: Write a component in plain JavaScript, without a build step, and use it in a panel that any framework draws.
type: how-to
api:
  rust: halogen::CustomElements
  go: halogenhq.dev/halogen.CustomElements
  php: Halogen\AssetModule
related:
  - customization/custom-components
  - customization/render-hooks
  - shared/element-contract
  - plugins/build-a-plugin
---

## Introduction

A custom element is an HTML tag that you define yourself in JavaScript. The browser supports them without any library, so you don't need a framework or a build step.

You may use one wherever you would use a [custom component](custom-components.md): as a field, a column, an entry, a filter, a layout, a widget, a page, or the content of a [render hook](render-hooks.md). The server half is the same for both. Only the file that draws the component is different.

Choose a custom element when:

- you write a plugin for others, because it works in every panel, whichever renderer draws it,
- the component is small, and you don't want to set up a build for it.

If the component needs the panel's own [buttons and menus](panel-controls.md), write a custom component instead.

## Creating an element

This command creates an element for a form field:

:::rust
```shell
laravel make:halogen-component StockStepper --element
```
:::

:::go
```shell
laravel make:halogen-component StockStepper --element
```
:::

:::php
```shell
php artisan make:halogen-component StockStepper --element
```
:::

Other options create other kinds:

| Command | Creates |
|---|---|
| `make:halogen-component StockLevel --element --column` | A table column |
| `make:halogen-component StockLevelEntry --element --entry` | An infolist entry |
| `make:halogen-component StockMap --element --widget` | The content of a [widget](../widgets/index.md) |
| `make:halogen-component LoginHelp --element --hook` | The content of a [render hook](render-hooks.md) |
| `make:halogen-page Restock --custom --element` | A [custom page](../panels/custom-pages.md#custom-pages) |

On the server, name the element and describe the data that it receives:

::include[../../rust/examples/shop/docs/extending/src/custom_elements.rs#extending/custom-elements/2]{meta='title="src/admin/components/stock_stepper.rs"'}

::include[../../go/examples/shop/docs/extending/custom-elements/admin/stock_stepper.go#extending/custom-elements/2]{meta='title="admin/stock_stepper.go"'}

::include[../../php/examples/shop/docs/app/Components/StockStepper.php#extending/custom-elements/2]{meta='title="app/Admin/Components/StockStepper.php"'}

[Custom Components](custom-components.md#describing-the-field-on-the-server) explains each part, and how to add the field to a form.

## Writing the element [#build]

The panel sets the data as properties of your element, such as `value` and `disabled`. It sets them before it adds the element to the page, and again when one changes. Write a setter for each one that you need:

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

When the user changes the value, send a `halogen-change` event with the next value in `detail`. Send `null` if the field is empty. The event must have `bubbles: true`, so that the panel receives it. You don't need an event for leaving the field, because the panel listens to the browser's own `focusout`.

A few rules keep the element working well:

- Create the input once, in the constructor. If you create it again on every change, the user loses the cursor.
- Don't use a shadow root for a field. The label can't find a control inside it.
- Don't send an event from the `value` setter. The panel sets the value itself when it resets the form.
- Write text from a record with `textContent`, and never with `innerHTML`.
- If you listen to `window` or another object, stop listening in `disconnectedCallback`.

## Registering the element

Give the element a tag, and say which file defines it:

```js {title="public/halogen/elements.js"}
import { registerHalogenElement } from '@halogenhq/core/registry';

registerHalogenElement('StockStepper', 'app-stock-stepper',
    () => import('./components/stock-stepper.js'));
```

The first value is the name from the server. Custom components and custom pages share the same names, so each one may only be used once. A name can't start with `Halogen/` or be the name of a built-in component.

The second value is the tag. It is in lowercase, starts with a letter, has a hyphen and can't start with `halogen-`. The browser loads the file when a page first uses the element.

:::rust
Then add the file to the panel with an asset module. Use `CustomElements` as its first value:
:::

:::go
Then add the file to the panel with an asset module. Use `halogen.CustomElements{}` as its first value:
:::

:::php
Then add the file to the panel with an asset module:
:::

::include[../../rust/examples/shop/docs/extending/src/custom_elements.rs#extending/custom-elements/5]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/extending/custom-elements/admin/panel.go#extending/custom-elements/5]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Components/Snippets.php#extending/custom-elements/5]{meta='title="app/Providers/AdminPanelProvider.php"'}

The command writes the JavaScript file for you, and :rust[adds the module to the panel]:go[prints the line to add to the panel]:php[prints the line to add to the panel]. List each element that you add later in :rust[`components`]:go[`Components`]:php[`components`], or in :rust[`pages`]:go[`Pages`]:php[`pages`] if it is a page.

## Properties of each kind

Each kind of element receives different properties:

| Kind | Properties | Events |
|---|---|---|
| Field | `component`, `value`, `disabled`, `error`, `controlId`, `describedBy`, `options`, `upload` | `halogen-change` with the value, or `null` |
| Column | `column`, `value`, `record` | |
| Entry | `component`, `value` | |
| Filter | `filter`, `value`, `labelId` | `halogen-change` with an object, or `undefined` to clear the filter |
| Layout | `component`, `slotNames` | |
| Widget | `widget`, `data` | |
| Render hook | `props`, and `recordKey` beside the buttons of a row | |
| Page | `props`, `pageTitle`, `maxContentWidth` | `halogen-layout`, to change the title or the breadcrumbs |

The data that you sent from the server is in `component.props`, `column.props` or `filter.props`. A widget receives it as `data`, and a page or a render hook as `props`.

For a page, `props` also has what every page of the panel receives, such as the user and the panel itself. To change its title or its breadcrumbs, send a `halogen-layout` event. Its `detail` may have a `title` and a list of `breadcrumbs`, each with a `title` and an `href`:

```js
this.dispatchEvent(new CustomEvent('halogen-layout', {
    bubbles: true,
    detail: { title: 'Restock', breadcrumbs: [{ title: 'Products', href: '/admin/products' }] },
}));
```

`options` and `upload` work as they do in a custom component. See [searching for options](custom-components.md#searching-for-options) and [uploading files](custom-components.md#uploading-files).

`@halogenhq/core` has a TypeScript type for each kind, such as `HalogenFieldElement`. The [element contract](../shared/element-contract.md) has the full list of properties and events.

### Writing a layout

A layout is the one kind that needs a shadow root. Add a slot for each name in `slotNames`, and the browser puts the fields there:

```js {title="public/halogen/components/shelf-tag.js"}
class ShelfTag extends HTMLElement {
    #root = this.attachShadow({ mode: 'open' });

    set slotNames(names) {
        this.#root.replaceChildren(...names.map((name) => {
            const slot = document.createElement('slot');
            slot.name = name;
            return slot;
        }));
    }
}

customElements.define('app-shelf-tag', ShelfTag);
```

## Styling the element

The panel's stylesheet applies to your element. You may use its [design tokens](design-tokens.md), such as `var(--border)`, and they follow dark mode.

If you use Tailwind classes, [compile a stylesheet](themes.md#compiling-your-own-stylesheet) that reads your files. In a plugin, [ship your own CSS](../plugins/build-a-plugin.md#styling-the-plugin) with the module.
