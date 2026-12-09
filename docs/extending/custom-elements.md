---
title: Write a component for every renderer
description: Write a custom field, column, entry, widget, render hook or page as a standard custom element, which every renderer hosts with no build step.
type: how-to
related:
  - extending/element-contract
  - extending/custom-components
  - extending/asset-modules
  - extending/build-a-plugin
prerequisites:
  - extending/renderers
filament: JsField
---

Write a component as a standard custom element that every renderer hosts. This guide uses plain JavaScript, so it needs no build step or UI framework.

Before you start: [Write a custom field, column or entry](custom-components.md) shows the Rust half that every custom component has. This page writes the other half as a custom element.

A custom element is a component that the browser defines through `customElements.define(tag, class)`. This guide uses a plain JavaScript class. Components built with a framework must keep the same properties, events and light DOM described in [the custom element contract](element-contract.md). A plugin can use custom elements to support every renderer.

## Generate the element

The shop's stock stepper from [Write a custom field, column or entry](custom-components.md#generate-the-component), as a custom element:

```shell
laravel make:halogen-component StockStepper --element
```

The command writes the Rust type in `src/admin/components/stock_stepper.rs`, as it does without `--element`, and the element in `public/halogen/components/stock-stepper.js`, under the tag `app-stock-stepper`. It registers the element in `public/halogen/elements.js`, the application's module of custom elements. When that module doesn't exist yet, the command creates it, and adds the line that loads it to the panel.

`--column` and `--entry` write a column's or an entry's element. `--widget` and `--hook` write a widget's content or a [render hook](render-hooks.md)'s component, which this command writes only as elements. `make:halogen-page Restock --custom --element` writes a [custom page](../panels/custom-pages.md)'s element, under the tag `app-restock-page`.

## Type the field's props

Replace the generated Rust type with the stock stepper's props. Use it on `Product::stock` as shown in [Write a custom field, column or entry](custom-components.md#type-the-props-in-rust).

```rust,standalone_crate {title="src/admin/components/stock_stepper.rs"}
use halogen::custom::CustomField;
use serde::Serialize;

#[derive(Serialize, halogen::TS)]
#[ts(
    crate = "halogen::ts_rs",
    export,
    export_to = "../resources/js/halogen/stock-stepper.gen.ts"
)]
#[serde(rename_all = "camelCase")]
pub struct StockStepperProps {
    pub step: i32,
}

pub struct StockStepper;

impl CustomField for StockStepper {
    const COMPONENT: &'static str = "StockStepper";
    type Props = StockStepperProps;
}
# fn main() {}
```

Run `cargo test` to export the props to TypeScript before checking the element's JavaScript. Pass a positive `step`, such as 10 units, when you build the field.

## Write the element

The renderer sets the field's props as properties of the element, before it connects and again on each render. The element defines a property for each prop it reads, and announces each value with a bubbling `halogen-change` event:

```js {title="public/halogen/components/stock-stepper.js"}
/**
 * The stock of a product, in units, with buttons that add or take away a carton.
 *
 * @typedef {import('@halogenhq/core').HalogenFieldElement<import('../../../resources/js/halogen/stock-stepper.gen').StockStepperProps>} Field
 */
class StockStepper extends HTMLElement {
    #input = document.createElement('input');
    #less = document.createElement('button');
    #more = document.createElement('button');
    #step = 1;

    constructor() {
        super();
        this.#input.type = 'number';
        this.#input.min = '0';
        this.#input.className = 'h-8 w-24 rounded-lg border border-input bg-transparent px-2 text-sm tabular-nums';
        for (const [button, text] of [[this.#less, '−'], [this.#more, '+']]) {
            button.type = 'button';
            button.textContent = text;
            button.className = 'size-8 rounded-lg border border-input text-sm';
        }
        this.#input.addEventListener('input', () => this.#change(this.#input.value));
        this.#less.addEventListener('click', () => this.#change(Math.max(0, this.#units() - this.#step)));
        this.#more.addEventListener('click', () => this.#change(this.#units() + this.#step));
    }

    /** @param {Field['component']} component */
    set component(component) {
        this.#step = component.props.step;
        this.#less.setAttribute('aria-label', `Take away ${this.#step}`);
        this.#more.setAttribute('aria-label', `Add ${this.#step}`);
    }

    /** @param {Field['value']} value */
    set value(value) {
        this.#input.value = value == null ? '' : String(value);
    }

    /** @param {Field['controlId']} id */
    set controlId(id) {
        this.#input.id = id;
    }

    /** @param {Field['describedBy']} ids */
    set describedBy(ids) {
        if (ids) this.#input.setAttribute('aria-describedby', ids);
        else this.#input.removeAttribute('aria-describedby');
    }

    /** @param {Field['error']} error */
    set error(error) {
        if (error) this.#input.setAttribute('aria-invalid', 'true');
        else this.#input.removeAttribute('aria-invalid');
    }

    /** @param {Field['disabled']} disabled */
    set disabled(disabled) {
        for (const control of [this.#input, this.#less, this.#more]) control.disabled = disabled;
    }

    connectedCallback() {
        this.className = 'flex items-center gap-2';
        this.append(this.#less, this.#input, this.#more);
    }

    #units() {
        return Number.isFinite(this.#input.valueAsNumber) ? this.#input.valueAsNumber : 0;
    }

    #change(units) {
        this.#input.value = String(units);
        this.dispatchEvent(new CustomEvent('halogen-change', { bubbles: true, detail: units }));
    }
}

customElements.define('app-stock-stepper', StockStepper);
```

The panel draws the field's label, helper text and error around the element. The element renders only the control, into its own children rather than a shadow root, so the label reaches the input through the `controlId` that the element gives it. The native `focusout` that leaves the element marks the field touched.

`HalogenFieldElement<StockStepperProps>` from `@halogenhq/core` types the properties for an editor that reads JSDoc, from the same `.gen.ts` file that `cargo test` exports for a React component. [The custom element contract](element-contract.md) lists every kind's properties and events.

## Register it in the module of custom elements

```js {title="public/halogen/elements.js"}
import { registerHalogenElement } from '@halogenhq/core/registry';

registerHalogenElement('StockStepper', 'app-stock-stepper', () => import('./components/stock-stepper.js'));
```

`registerHalogenElement` takes the Rust type's `COMPONENT`, the element's tag and the loader of the file that defines it. The renderer imports the file the first time a page shows the field, then renders the tag in the field's place. The page's import map resolves `@halogenhq/core/registry` to the panel's own registry, so the module needs no build: it is a file of the public directory, served as it is.

A tag needs a hyphen, as every custom element's name does, and `halogen-` is Halogen's own prefix. `registerHalogenElement` throws on a tag without a hyphen or under `halogen-`, and on a name that a built-in component or another registration has.

The panel loads the module whatever its renderer, since its target is `CustomElements`:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use halogen::{AssetModule, CustomElements, Panel};
use halogen_react::React;

use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .asset_module(
            AssetModule::new::<CustomElements>("/halogen/elements.js")
                .components(["StockStepper"]),
        )
}
# fn main() {}
```

## Switch a component between the two kinds

Which kind a component is depends only on the module that registers it. The Rust type, its props and the resource that uses it stay as they are. To move the stepper from a React component to a custom element, remove its line from `resources/js/halogen-extensions.ts` and its name from that module's `components([..])`, then register and list it in the module of custom elements, as above. Moving back is the same in reverse.

The React renderer's module and the module of custom elements can both serve one panel, each listing what it registers. A name registered twice throws when the second module loads.

## Style the element

The element's classes are Tailwind utilities, such as `rounded-lg` and `border-input`, which read the panel's [design tokens](themes.md#override-the-tokens) and follow light and dark mode and the brand color. Utilities that no Halogen component uses need a [custom theme](themes.md): the theme that `make:halogen-theme` writes reads `public/halogen` as a source already. A plugin's element brings its own stylesheet instead, which [`AssetModule::stylesheets`](asset-modules.md#stylesheets) links after the panel's.

A custom element can't use the React renderer's primitives from `@halogenhq/react`, which are React components. It builds its markup itself, or with whichever framework produced it, styled by the same tokens.

## Troubleshooting

### The field shows a notice in place of the element

The element's module failed to load, or loaded and defined no element of the registered tag. The browser's console names which: "the module of StockStepper defines no custom element app-stock-stepper" means the tag in `customElements.define` differs from the one in `registerHalogenElement`. The rest of the page keeps working.

### The label doesn't focus the input

The element didn't give its control the `controlId`, or it rendered into a shadow root, which a label outside can't reach. Render into the element's own children, and set the control's `id` from `controlId`.

### The form never saves the value

The element changed its input without dispatching `halogen-change`, or dispatched it without `bubbles: true`. The form writes only what the event carries as `detail`.

## See also

- Reference: [The custom element contract](element-contract.md)
- Reference: [Asset modules](asset-modules.md)
- How-to: [Build a plugin](build-a-plugin.md)
- Concept: [Renderers](renderers.md)
