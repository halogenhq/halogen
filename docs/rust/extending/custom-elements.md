---
title: Integrate custom elements
description: Write a custom field, column, entry, filter, layout, widget, render hook or page as a standard custom element, which every renderer hosts with no build step.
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

Build Shop's stock stepper as a standard custom element so it can run on any renderer. Start with the [extension points](index.md) and use [Build a custom element](../../shared/custom-elements.md) for the browser implementation.

## Generate the declaration

Choose the element target when generating `StockStepper`.

```shell
laravel make:halogen-component StockStepper --element
```

`--element` writes the Rust declaration, JSON Schema, element source and registration. You can serve the generated JavaScript directly.

## Declare typed props

Implement `CustomField` for `StockStepper`. The `COMPONENT` constant gives the registry name. `StockStepperProps::step` tells the element how far each press moves the count. The count itself is an `i32`.

::include[../../../rust/examples/shop/docs/extending/src/custom_elements.rs#extending/custom-elements/2]{meta='title="src/admin/components/stock_stepper.rs"'}

Bind the stepper to `Product::stock` in the [resource form](custom-components.md#bind-the-field-to-a-column). For a nullable column, keep `Value` as the inner type. The same authorization and validation rules apply to changes sent by the element.

## Describe the props contract

Keep the JSON Schema with the element source. Require a positive integer for `step` and describe the stock value separately under `$defs`. Choose a positive step in Rust too, since `i32` alone permits zero and negative values.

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
    "additionalProperties": false,
    "$defs": {
        "StockStepperValue": { "type": "integer" }
    }
}
```

Generate `StockStepperProps` and `StockStepperValue` together. `--unreachableDefinitions` includes the definition under `$defs`.

```shell
npx json2ts -i 'resources/js/halogen/*.schema.json' -o resources/js/halogen --unreachableDefinitions
```

Test representative props with `assert_custom_props`. Include absent and null values when your schema allows them. Each backend serving the element can use the same schema.

## Register the module on the panel

The panel uses `halogen_react::React` to render pages. Its `/halogen/elements.js` entry targets `halogen::CustomElements` so the element can also run with other renderers.

::include[../../../rust/examples/shop/docs/extending/src/custom_elements.rs#extending/custom-elements/5]{meta='title="src/admin/mod.rs"'}

Match `StockStepper` in the manifest and the browser registration. The registration maps that name to a lowercase HTML tag with a hyphen. The [element contract](../../shared/element-contract.md) specifies properties, events, focus and disabled state.

Serve plain JavaScript under `public`. For TypeScript or bundled dependencies, deploy all emitted files. Keep core and registry imports external as described in the [asset module contract](../../shared/element-contract.md#asset-module-contract).

## Share an element beyond a field

Use the trait and typed props for the kind you need. List fields, columns, entries, filters, layouts, widgets and render hooks in `components`. Put custom pages in `pages`.

A [filter](custom-components.md#add-a-filter) sends `halogen-change` like a field. Its value becomes the typed input that the filter's `query_with` closure receives. A [layout](custom-components.md#add-a-layout) receives children in its light DOM. Give each child a corresponding `<slot>` in the shadow root so the panel can render fields with their labels and theme.

To distribute the element in a [plugin](../plugins/build.md), embed its module, target `CustomElements` and declare its schema version.

## Test the integration

Check props against the schema and boot the panel to verify registration. Run [frontend conformance](../../shared/write-a-renderer.md#frontend-conformance) to check the properties and events in the browser.

## See also

- How-to: [Build a custom element](../../shared/custom-elements.md)
- How-to: [Integrate custom fields, columns and entries](custom-components.md)
- How-to: [Package a plugin](../plugins/publish.md)
- Reference: [Asset modules](asset-modules.md)
