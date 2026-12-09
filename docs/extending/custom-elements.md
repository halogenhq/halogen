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

Build Shop's stock stepper as a custom element that every renderer can host, using plain JavaScript files served without a build.

Before you start: [Write a custom field, column or entry](custom-components.md) explains the Rust declaration and typed column binding.

## Generate the element

```shell
laravel make:halogen-component StockStepper --element
```

The command implements the [stock-stepper example](custom-components.md#generate-the-component) in `src/admin/components/stock_stepper.rs` and `public/halogen/components/stock-stepper.js`. It registers the tag `app-stock-stepper` in `public/halogen/elements.js` and loads that module on the panel.

Use `--column` or `--entry` for other record displays. `--widget` and `--hook` require `--element` and generate widget content or a [render-hook component](render-hooks.md). For a [custom page](../panels/custom-pages.md), use `make:halogen-page Restock --custom --element`, which writes the tag `app-restock-page`.

## Type the field's props

Set the step size through a serializable Rust struct:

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

Run `cargo test` to export the props. Bind the field to `Product::stock` with a positive step, such as 10, using the resource example under [Type the props in Rust](custom-components.md#type-the-props-in-rust).

## Write the element

Define setters for the properties the control reads. Send edits as bubbling `halogen-change` events whose `detail` contains the value:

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

The renderer assigns properties before connection and updates them in place. Here the setters update the input and buttons, and `connectedCallback` inserts them into the element's children.

The panel supplies the surrounding label, helper text and error. Assign `controlId` to the input and `describedBy` to its `aria-describedby`. Render into light DOM so both labels and theme styles reach the control. Native `focusout` marks the field touched.

The JSDoc type `HalogenFieldElement<StockStepperProps>` checks these properties against the exported Rust props. A component built with a framework follows the same [element contract](element-contract.md).

## Register it in the module of custom elements

```js {title="public/halogen/elements.js"}
import { registerHalogenElement } from '@halogenhq/core/registry';

registerHalogenElement('StockStepper', 'app-stock-stepper', () => import('./components/stock-stepper.js'));
```

The loader imports the file that calls `customElements.define`. Its tag must match the registration. Names are case-sensitive, tags need a lowercase name with a hyphen, and the `halogen-` prefix is reserved.

The page's import map resolves `@halogenhq/core/registry`, so these public files run directly in the browser. Load the module with the `CustomElements` target:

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

List field, column, entry, widget and hook names in `components`; custom page names go in `pages`. Boot checks the manifest against what the panel renders.

## Switch a component between the two kinds

Keep the Rust type, props and resource binding. Remove the component from its renderer module's registration and manifest, then register and list it in the custom-element module. Reverse those steps to use a renderer component.

A panel can load both module types, but each component name has one registration. Registering a name twice throws when the second registration runs.

## Style the element

Use the panel's [design tokens](themes.md#override-the-tokens) in CSS or through Tailwind utilities. Build a [custom theme](themes.md) for utilities used only by your elements; the generated theme scans `public/halogen`.

A reusable plugin can carry a stylesheet through [`AssetModule::stylesheets`](asset-modules.md#stylesheets). An element builds its own markup or uses a framework that produces custom elements. The React primitives exported by `@halogenhq/react` require React components.

## Troubleshooting

### The field shows a notice in place of the element

Inspect the browser console for a failed import or a missing tag definition. The message "the module of StockStepper defines no custom element app-stock-stepper" means the loaded file didn't define the registered tag.

### The label doesn't focus the input

Assign `controlId` to the input's ID and keep the input in light DOM, where an external label can reach it.

### The form never saves the value

Dispatch `halogen-change` with `bubbles: true` and the edited value in `detail`. Changing the DOM input alone doesn't update the form.

## See also

- Reference: [The custom element contract](element-contract.md)
- Reference: [Asset modules](asset-modules.md)
- How-to: [Build a plugin](build-a-plugin.md)
- Concept: [Renderers](renderers.md)
