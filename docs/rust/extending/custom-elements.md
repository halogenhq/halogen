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

Declare Shop's stock stepper once and draw it as a custom element, which any renderer hosts through the [element contract](../../shared/element-contract.md). Start with the [extension points](index.md); Shared's [Build a custom element](../../shared/custom-elements.md) writes the element itself.

## Generate the declaration

```shell
laravel make:halogen-component StockStepper --element
```

`--element` writes a custom element in place of the renderer's component: the Rust declaration, the component's schema, the element's file and its registration.

## Declare typed props

An element's declaration is the custom kind's trait, as a renderer's component's is:

```rust,standalone_crate {title="src/admin/components/stock_stepper.rs"}
use halogen::custom::CustomField;
use serde::Serialize;

/// What the `StockStepper` element receives besides its field's props.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StockStepperProps {
    /// How many units one press of a button adds or takes away.
    pub step: i32,
}

pub struct StockStepper;

impl CustomField for StockStepper {
    const COMPONENT: &'static str = "StockStepper";
    type Props = StockStepperProps;
    type Value = i32;
}
# fn main() {}
```

The declaration names the component, not its HTML tag, and its props are data that travel with the field. `Value` is the type of the column it writes, Shop's stock, without its `Option`. Bind it to a column in the resource's form as you bind [any custom field](custom-components.md#bind-the-field-to-a-column): the values it writes pass the resource's validation and the field's authorization.

## Describe the props contract

Keep the component's schema beside the element's source, with the props as the schema and the value under `$defs`:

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

Generate the frontend's types from it, `StockStepperProps` and, through `--unreachableDefinitions`, `StockStepperValue`:

```shell
npx json2ts -i 'resources/js/halogen/*.schema.json' -o resources/js/halogen --unreachableDefinitions
```

The Rust types and the schema describe the same JSON. `assert_custom_props` checks representative values against the schema, their optional and nullable states among them, and the schema stays the contract when another backend serves the same element.

## Register the module on the panel

An element's module targets `CustomElements` rather than a renderer:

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

The listed name matches the Rust constant and the module's registration, which maps it to the element's tag, lowercase with a hyphen. Shared's [element contract](../../shared/element-contract.md) gives each kind's properties, its events, its focus and its disabled state.

An element of plain JavaScript can be served from `public` without a bundler. One written in TypeScript or with dependencies is built, and every file the build emits is deployed with its entry, with core's and the registry's imports kept external as the [asset module contract](../../shared/asset-module-contract.md) says.

## Share an element beyond a field

Every custom kind can be an element: a column, an entry, a filter, a layout, a widget, a render hook and a page. Each declares its trait and its typed props where its area does, as [Integrate custom fields, columns and entries](custom-components.md) shows for filters and layouts, and its module lists the components under `components` and the pages under `pages`.

A filter's element writes the value that the resource's `#[filter]` method reads, through the same `halogen-change` event as a field's. A layout's element places the components it holds, which the panel renders in its light DOM, each under a slot of its own, with a `<slot>` for each in its shadow root, so that the fields keep their labels and their theme.

A [plugin](../plugins/build.md) ships the declarations and their elements together: its embedded module targets `CustomElements` and declares the schema version its elements implement.

## Test the integration

Check the Rust props against their schema and boot the configured panel. The browser's [frontend conformance](../../shared/frontend-conformance.md) checks the properties and events that the renderer relies on for each kind, which a server's boot doesn't reach.

## See also

- How-to: [Build a custom element](../../shared/custom-elements.md)
- How-to: [Integrate custom fields, columns and entries](custom-components.md)
- How-to: [Package a plugin](../plugins/publish.md)
- Reference: [Asset modules](asset-modules.md)
