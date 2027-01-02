---
title: Custom Elements
description: Write a component that works in every panel, in plain JavaScript or with a small library such as Lit.
---

## Introduction

A custom element is an HTML tag that you define in JavaScript. Browsers support custom elements themselves, so you don't need a framework or a build step. If an element grows, you may [write it with a library](#using-a-library) such as Lit.

You may use one for everything that a [custom component](custom-components.md) can be: a field, a column, an entry, a filter, a layout, a widget, a page or the content of a [render hook](render-hooks.md). You write the server half in the same way. Only the file that draws the component is different.

Before you write one, check whether a field of the panel already does the job. These fields load and save a value in your own code, without any JavaScript:

- a [tags input](../forms/tags-input.md#store-related-values), for a list of short texts,
- a [checkbox list](../forms/checkbox-list.md#store-related-values), for a choice from a list,
- a [text column](custom-components.md#showing-the-value-in-a-table), an [image column](../tables/image-column.md#related) or an [image entry](../infolists/image-entry.md#related), to show the value.

Choose a custom element when no field fits and:

- you write a plugin for others, since an element works with every renderer, or
- the component is small, and you don't want to set up a build for it.

If you need the panel's own [buttons and menus](panel-controls.md), write a custom component instead.

## Creating an element

You may create an element for a form field using this command:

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

These commands create the other kinds:

| Command | Creates |
|---|---|
| `make:halogen-component StockLevel --element --column` | A table column |
| `make:halogen-component StockLevelEntry --element --entry` | An infolist entry |
| :rust[`make:halogen-component StockMap --element --widget`]:go[`make:halogen-component StockMap --element --widget`]:php[`make:halogen-widget StockMap --element`] | The content of a [widget](../widgets/index.md) |
| `make:halogen-component LoginHelp --element --hook` | The content of a [render hook](render-hooks.md) |
| `make:halogen-page Restock --custom --element` | A [custom page](../panels/custom-pages.md#custom-pages) |

On the server, name the element and describe the data that it receives:

::include[../../rust/examples/shop/docs/extending/src/custom_elements.rs#extending/custom-elements/2]{meta='title="src/admin/components/stock_stepper.rs"'}

::include[../../go/examples/shop/docs/extending/custom-elements/admin/stock_stepper.go#extending/custom-elements/2]{meta='title="admin/stock_stepper.go"'}

::include[../../php/examples/shop/docs/app/Components/StockStepper.php#extending/custom-elements/2]{meta='title="app/Admin/Components/StockStepper.php"'}

See [Custom Components](custom-components.md#describing-the-field-on-the-server) for what each part does, and for how to add the field to a form.

## Writing the element [#build]

The panel passes data to your element through properties, such as `value` and `disabled`. It sets them before it adds the element to the page, and again when one changes. Write a setter for each property that you need:

```js {title="public/halogen/components/stock-stepper.js"}
class StockStepper extends HTMLElement {
    #input = document.createElement('input');

    constructor() {
        super();
        this.#input.type = 'number';
        this.#input.className = 'halogen-input';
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

When the user changes the value, dispatch a `halogen-change` event with the value in `detail`, or `null` if the field is empty. Set `bubbles: true`, or the panel doesn't receive the event. The panel notices by itself when the user leaves the field.

The `halogen-input` class gives a text input the look of the panel's own fields, with their focus, error and disabled styles.

Follow these rules when you write an element:

- Create the input once, in the constructor. If you create it again on each change, the user loses the cursor.
- Don't use a shadow root for a field, because the label can't find a control inside it.
- Don't dispatch an event from the `value` setter. The panel also sets the value itself, such as when it resets the form.
- Write text from a record with `textContent`, and never with `innerHTML`.
- If you listen to `window` or another object, stop listening in `disconnectedCallback`.

## Registering the element

Choose a tag for the element, and say which file defines it:

```js {title="public/halogen/elements.js"}
import { registerHalogenElement } from '@halogenhq/core/registry';

registerHalogenElement('StockStepper', 'app-stock-stepper',
    () => import('./components/stock-stepper.js'));
```

The first argument is the name that you gave the element on the server. Elements, custom components and custom pages share their names, so use each name once. A name can't start with `Halogen/` or be the name of a built-in component.

The second argument is the tag. It must be in lowercase, start with a letter and have a hyphen, and can't start with `halogen-`. The browser loads the file when a page first uses the element.

:rust[Then add the file to the panel as an asset module for `CustomElements`:]:go[Then add the file to the panel as an asset module for `halogen.CustomElements{}`:]:php[Then add the file to the panel as an asset module:]

::include[../../rust/examples/shop/docs/extending/src/custom_elements.rs#extending/custom-elements/5]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/extending/custom-elements/admin/panel.go#extending/custom-elements/5]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Components/Snippets.php#extending/custom-elements/5]{meta='title="app/Providers/AdminPanelProvider.php"'}

When you create an element with a command, it writes the JavaScript file and adds the module to the panel. For each element that you add yourself, add its name to :rust[`components`]:go[`Components`]:php[`components`], or to :rust[`pages`]:go[`Pages`]:php[`pages`] if it is a page.

## Properties of each kind

The properties depend on the kind of element:

| Kind | Properties | Events |
|---|---|---|
| Field | `props`, `component`, `value`, `disabled`, `error`, `controlId`, `describedBy`, `options`, `upload`, `form` | `halogen-change` with the value, or `null` |
| Column | `props`, `column`, `value`, `record` | |
| Entry | `props`, `component`, `value`, and `form` inside a form | |
| Filter | `props`, `filter`, `value`, `labelId` | `halogen-change` with an object, or `undefined` to clear the filter |
| Layout | `props`, `component`, `slotNames`, and `form` inside a form | |
| Widget | `props`, `widget` | |
| Render hook | `props`, `recordKey` beside the buttons of a row, and `form` inside a form | |
| Page | `props`, `pageTitle`, `maxContentWidth` | `halogen-layout`, to change the title or the breadcrumbs |
| Any | | `halogen-visit`, to open a page of the panel |

Every kind receives the data that you sent from the server as `props`.

The `props` of a page also have what every page of the panel receives, such as the user. To change the title or the breadcrumbs of a page, dispatch a `halogen-layout` event with one or both of them:

```js
this.dispatchEvent(new CustomEvent('halogen-layout', {
    bubbles: true,
    detail: { title: 'Restock', breadcrumbs: [{ title: 'Products', href: '/admin/products' }] },
}));
```

Any element may open another page of the panel. Dispatch a `halogen-visit` event with its address:

```js
this.dispatchEvent(new CustomEvent('halogen-visit', {
    bubbles: true,
    detail: { url: '/admin/orders/1042' },
}));
```

The page opens like a link in the panel. If a form on the page has unsaved changes, the panel asks the user first. The address must be a page of the panel, so open any other one yourself.

`options` and `upload` work as they do in a custom component. See [searching for options](custom-components.md#searching-for-options) and [uploading files](custom-components.md#uploading-files).

`@halogenhq/core` has a TypeScript type for each kind, such as `HalogenFieldElement`. For every property and event, see the [element contract](../shared/element-contract.md).

To send a request to your application, import [`requestJson`](../shared/javascript-packages.md#sending-requests) from `@halogenhq/core`. It sends the session and the CSRF token. The panel's [`toast`](panel-controls.md#messages-and-the-frame-of-the-page) belongs to its renderer, so an element shows its messages itself.

### Reading and changing other fields [#form-context]

`form` is the form around your element. `form.get(name)` reads a field, `form.set(name, value)` changes one as if the user had typed the value, and `form.operation` is `create`, `edit` or `view`. This element shows the regular price beside a sale price:

```js {title="public/halogen/components/regular-price.js"}
class RegularPrice extends HTMLElement {
    #form;
    #stop;

    set form(form) {
        this.#form = form;
        if (this.isConnected) this.#follow();
    }

    connectedCallback() { this.#follow(); }
    disconnectedCallback() { this.#stop(); }

    #follow() {
        this.#stop?.();
        this.#stop = this.#form.subscribe(() => this.#draw());
        this.#draw();
    }

    #draw() { this.textContent = `Regular price: ${this.#form.get('price') ?? ''}`; }
}

customElements.define('app-regular-price', RegularPrice);
```

`form.subscribe(callback)` calls your function after each change of the form. It returns a function that stops the calls. The panel may set `form` again, such as when the user moves an item of a repeater, so follow the form that you received last.

The same rules apply as for [custom components](custom-components.md#form-context): `set` leaves a field alone if the user can't change it, and inside a repeater the names are those of the same item.

### Writing a layout

A layout holds fields that the panel draws, so it is the only kind that needs a shadow root. Add a slot for each name in `slotNames`, and the browser puts the fields there:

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

The panel's stylesheet doesn't reach into a shadow root, so give the layout its own styles. The panel's [content security policy](../production/security.md#csp) applies there too, and refuses a `<style>` element without the page's nonce. A constructed stylesheet needs no nonce. Create one above the class:

```js {title="public/halogen/components/shelf-tag.js"}
const sheet = new CSSStyleSheet();
sheet.replaceSync(':host { display: grid; gap: 1rem; border: 1px solid var(--border); }');
```

Then give it to the shadow root in the constructor of `ShelfTag`:

```js {title="public/halogen/components/shelf-tag.js"}
constructor() {
    super();
    this.#root.adoptedStyleSheets = [sheet];
}
```

Every tag on the page shares this stylesheet. If you write a `<style>` element instead, [copy the nonce](../production/security.md#adding-a-script-or-style-of-your-own) to it first.

## Using a library

A larger element, such as one with a list and a dialog, has many parts to keep up to date. A library such as [Lit](https://lit.dev) does that for you: you describe the whole element once, and Lit changes only the parts that differ. The element is still a custom element, so it works with every renderer.

This is the stepper from above, written with Lit:

```js {title="ui/src/stock-stepper.js"}
import { html, LitElement, nothing } from 'lit';
import { live } from 'lit/directives/live.js';

class StockStepper extends LitElement {
    static properties = {
        component: { attribute: false },
        value: { attribute: false },
        disabled: { attribute: false },
        controlId: { attribute: false },
        describedBy: { attribute: false },
        error: { attribute: false },
    };

    createRenderRoot() {
        return this;
    }

    render() {
        return html`<input
            type="number"
            class="halogen-input"
            id=${this.controlId}
            step=${this.component.props.step}
            aria-invalid=${Boolean(this.error)}
            aria-describedby=${this.describedBy ?? nothing}
            .value=${live(String(this.value ?? ''))}
            ?disabled=${this.disabled}
            @input=${this.#change}
        />`;
    }

    #change(event) {
        const units = event.target.valueAsNumber;
        this.dispatchEvent(new CustomEvent('halogen-change', {
            bubbles: true,
            detail: Number.isNaN(units) ? null : units,
        }));
    }
}

customElements.define('app-stock-stepper', StockStepper);
```

The rules for a plain element apply here too, and Lit adds these:

- List each property that you read in `static properties`. Lit then draws the element again when the panel changes one.
- Give a property of your own its first value in the constructor. A class field would hide the property from Lit.
- Return `this` from `createRenderRoot`. Lit otherwise uses a shadow root, where neither the label nor the panel's styles reach your input.
- Wrap the value of an input in `live`. Lit then compares it with what the user typed, and not with what it drew last.

An element with a library needs a build, because the panel doesn't share Lit with you. See [bundling a library](../plugins/build-a-plugin.md#bundling-a-library).

## Styling the element

The panel's stylesheet applies to your element. Give a text input, such as one for a name, a number or a time, the `halogen-input` class, and it looks like the panel's own on every screen size.

For everything else, you may use the [design tokens](design-tokens.md), such as `var(--border)`, which also follow dark mode.

For a style that depends on a value, such as the width of a bar, set the `style` attribute. Lit's `styleMap` writes one too. The panel's [content security policy](../production/security.md#csp) allows it, but refuses a `<style>` element without the [page's nonce](../production/security.md#adding-a-script-or-style-of-your-own).

To use Tailwind classes, [compile a stylesheet](themes.md#compiling-your-own-stylesheet) that reads your files. In a plugin, [ship your own CSS](../plugins/build-a-plugin.md#styling-the-plugin) with the module.
