---
title: Integrate custom elements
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

Declare a stock stepper that any renderer can host through the custom-element contract. Start with [extension boundaries](index.md) and use Shared's [custom-element guide](../../shared/custom-elements.md) for its browser implementation.

## Generate the declaration

```shell
laravel make:halogen-component StockStepper --element
```

`--element` selects a custom-element implementation rather than the renderer's component template. It writes the Rust declaration, props schema, element file and registry loader.

## Declare typed props

The server declaration uses the ordinary custom field trait:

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

The declaration identifies a component name, not its HTML tag. Its props are serializable data sent with the field. Use the typed column constructor in the resource form, as with any custom field. Its saved values still pass resource validation and field authorization.

## Describe the props contract

Keep the props schema beside the browser source:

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

Generate the frontend declaration from it:

```shell
npx json2ts -i 'resources/js/halogen/*.schema.json' -o resources/js/halogen
```

The Rust props type and JSON Schema must describe the same serialization. `assert_custom_props` checks representative values, including optional and nullable states. JSON Schema remains the language-independent contract when another backend consumes the element.

## Register the module on the panel

Target `CustomElements` rather than a renderer:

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

The manifest name must match the Rust component and registry registration. The browser loader maps that name to a valid hyphenated custom-element tag. Shared's [element contract](../../shared/element-contract.md) defines property delivery, field events, focus and disabled behavior.

Plain JavaScript elements can be served from `public` without a bundler. If building TypeScript or dependencies, deploy all emitted files with the entry. Keep core and registry imports external according to the asset-module contract.

## Share an element beyond a field

Custom columns, entries, widgets, hooks and pages can also use element implementations. Declare their server traits and typed props in the relevant area, then list component names under `components` and page names under `pages`.

Use a plugin to distribute declarations and assets together. Its embedded module targets `CustomElements` and declares the schema version implemented by the bundle.

## Test the integration

Check Rust props against the schema and boot the configured panel. Browser element conformance verifies the properties and events the renderer relies on; a successful server boot alone doesn't exercise those interactions.

## See also

- How-to: [Integrate custom components](custom-components.md)
- How-to: [Package a plugin](../plugins/publish.md)
- Reference: [Asset modules](asset-modules.md)
- Testing: [Frontend conformance](../../shared/frontend-conformance.md)
