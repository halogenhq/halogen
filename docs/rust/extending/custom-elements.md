---
title: Write a component for every renderer
description: Write a custom field, column, entry, widget, render hook or page as a standard custom element, which every renderer hosts with no build step.
type: how-to
related:
  - shared/element-contract
  - extending/custom-components
  - extending/asset-modules
  - plugins/build
prerequisites:
  - concepts/schema-and-renderers
filament: JsField
---

Build Shop's stock stepper as a custom element that every renderer hosts, from plain JavaScript files that the panel serves without a build.

Before you start: [Write a custom field, column or entry](custom-components.md) explains the Rust declaration and how a field binds to a typed column.

## Generate the element

```shell
laravel make:halogen-component StockStepper --element
```

The command writes the [stock-stepper example](custom-components.md#generate-the-component) as `src/admin/components/stock_stepper.rs`, `public/halogen/components/stock-stepper.js` and `resources/js/halogen/stock-stepper.schema.json`. It registers the tag `app-stock-stepper` in `public/halogen/elements.js` and loads that module on the panel. It refuses to replace any of these files when one exists, unless you pass `--force`.

Use `--column` or `--entry` for the other record displays. `--widget` and `--hook` require `--element` and write a widget's content or a [render-hook component](render-hooks.md). For a [custom page](../pages/custom-pages.md), `make:halogen-page Restock --custom --element` writes the tag `app-restock-page`.

## Type the field's props

The step size comes from a serializable Rust struct:

```rust,standalone_crate {title="src/admin/components/stock_stepper.rs"}
use halogen::custom::CustomField;
use serde::Serialize;

#[derive(Serialize)]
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

Describe the same props in `resources/js/halogen/stock-stepper.schema.json`, one property for each field under the name that its serde attributes give it:

```json {title="resources/js/halogen/stock-stepper.schema.json"}
{
    "$schema": "https://json-schema.org/draft/2020-12/schema",
    "title": "StockStepperProps",
    "description": "What the `StockStepper` component receives from the server's `StockStepperProps`.",
    "type": "object",
    "properties": {
        "step": { "type": "integer", "minimum": 1 }
    },
    "required": ["step"],
    "additionalProperties": false
}
```

Generate the element's type from it with json-schema-to-typescript, which writes `stock-stepper.schema.d.ts` beside the schema:

```shell
npx json2ts -i 'resources/js/halogen/*.schema.json' -o resources/js/halogen
```

Bind the field to `Product::stock` with a positive step, such as 10, as the resource under [Type the props in Rust](custom-components.md#type-the-props-in-rust) does.

## Write the element

Define a setter for each property that the control reads, and send each edit as a bubbling `halogen-change` event whose `detail` holds the value:

```js {title="public/halogen/components/stock-stepper.js"}
/**
 * The stock of a product, in units, with buttons that add or take away a carton.
 *
 * @typedef {import('@halogenhq/core').HalogenFieldElement<import('../../../resources/js/halogen/stock-stepper.schema').StockStepperProps>} Field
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

The renderer assigns the properties before it connects the element and updates them in place afterwards. Here the setters update the input and the buttons, and `connectedCallback` puts them among the element's children.

The panel draws the label, the helper text and the error around the element. Give `controlId` to the input as its ID and `describedBy` to its `aria-describedby`. Render into the light DOM, so that both the label and the theme's styles reach the control. A native `focusout` marks the field as touched.

The JSDoc type `HalogenFieldElement<StockStepperProps>` checks these properties against the type that json2ts generated from the props' schema. A component built with a framework follows the same [element contract](../../shared/element-contract.md).

## Register it in the module of custom elements

```js {title="public/halogen/elements.js"}
import { registerHalogenElement } from '@halogenhq/core/registry';

registerHalogenElement('StockStepper', 'app-stock-stepper', () => import('./components/stock-stepper.js'));
```

The loader imports the file that calls `customElements.define`, whose tag must match the registration. Names are case-sensitive, a tag needs a lowercase name with a hyphen, and the `halogen-` prefix is reserved.

The page's import map resolves `@halogenhq/core/registry`, so these public files run in the browser as they are. Load the module with the `CustomElements` target:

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

List the names of fields, columns, entries, widgets and hooks in `components`, and the names of custom pages in `pages`. The boot check compares the list with what the panel renders.

## Switch a component between the two kinds

Keep the Rust type, its props, their schema and the resource's binding. Remove the component from its renderer module's registration and list, then register and list it in the module of custom elements. Reverse those steps to make it a renderer's component again.

A panel can load both kinds of module, but each component name has one registration: registering a name twice throws when the second registration runs.

## Style the element

Use the panel's [design tokens](themes.md#override-the-tokens) in CSS or through Tailwind utilities. Build a [custom theme](themes.md) for utilities that only your elements use; the generated theme scans `public/halogen`.

A reusable plugin can carry a stylesheet through [`AssetModule::stylesheets`](asset-modules.md#stylesheets). An element builds its own markup or uses a framework that produces custom elements; the React primitives that `@halogenhq/react` exports need React components.

## Troubleshooting

### The field shows a notice in place of the element

Look in the browser console for a failed import or a missing tag definition. The message "the module of StockStepper defines no custom element app-stock-stepper" means that the file the loader imported didn't define the registered tag.

### The label doesn't focus the input

Give `controlId` to the input as its ID, and keep the input in the light DOM, where a label outside the element reaches it.

### The form never saves the value

Dispatch `halogen-change` with `bubbles: true` and the edited value in `detail`. Changing the DOM input alone doesn't update the form.

## See also

- Reference: [The custom element contract](../../shared/element-contract.md)
- Reference: [Asset modules](asset-modules.md)
- How-to: [Build a plugin](../plugins/build.md)
- Concept: [Renderers](../concepts/schema-and-renderers.md)
