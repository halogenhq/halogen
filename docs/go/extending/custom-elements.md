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

Declare Shop's stock stepper once and draw it as a custom element, which any renderer hosts through the [element contract](../../shared/element-contract.md). Start with the [extension points](index.md). Shared's [Build a custom element](../../shared/custom-elements.md) writes the element itself.

## Generate the declaration

```shell
laravel make:halogen-component StockStepper --element
```

`--element` writes a custom element in place of the renderer's component: the Go constructor and props in `admin/stock_stepper.go`, the component's schema, the element's file in `public/halogen/components/stock-stepper.js` and its registration in `public/halogen/elements.js`. The command prints the line that loads the module.

## Declare typed props

An element's declaration is the custom kind's constructor, as a renderer's [custom component](custom-components.md) is:

::include[../../../go/examples/shop/docs/extending/custom-elements/admin/stock_stepper.go#extending/custom-elements/2]{meta='title="admin/stock_stepper.go"'}

The declaration names the component, not its HTML tag, and its props are data that travel with the field. The field's pointer, `&p.Stock`, binds it to the column it writes, Shop's stock, an `int`. Place it in the resource's form as `StockStepper(&p.Stock)`, as [Bind the field to a column](custom-components.md#bind-the-field-to-a-column) shows. The values it writes pass the resource's validation and the field's authorization.

## Describe the props contract

Keep the component's schema beside the element's source, with the props as the schema and the value under `$defs`:

```json {title="resources/js/halogen/stock-stepper.schema.json"}
{
    "$schema": "https://json-schema.org/draft/2020-12/schema",
    "title": "StockStepperProps",
    "description": "What the `StockStepper` component receives from the server's `StockStepperProps`, and under `$defs` its column's value.",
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

The Go props and the schema describe the same JSON, and the props' `json` tags give its property names. `halogentest.AssertCustomProps` checks the props that a page gives the component against the schema. The schema stays the contract when another backend serves the same element.

## Register the module on the panel

An element's module targets `halogen.CustomElements{}` rather than a renderer:

::include[../../../go/examples/shop/docs/extending/custom-elements/admin/panel.go#extending/custom-elements/5]{meta='title="admin/panel.go"'}

The listed name matches the constructor's component and the module's registration. The registration maps the name to the element's tag, lowercase with a hyphen, `app-stock-stepper` as the generator writes it. Shared's [element contract](../../shared/element-contract.md) gives each kind's properties, its events, its focus and its disabled state.

Serve an element of plain JavaScript from `public` with no bundler. Build one written in TypeScript or with dependencies, and deploy every file the build emits with its entry. Keep core's and the registry's imports external, as the [asset module contract](../../shared/element-contract.md#asset-module-contract) says.

## Share an element beyond a field

A column, an entry, a widget's content, a render hook and a page can be elements too. `--column`, `--entry`, `--widget` and `--hook` beside `--element` write each, as `table.NewCustomColumn`, `entries.NewCustomEntry`, `widgets.NewCustom` and a render hook's component, and `make:halogen-page --custom --element` writes a page. The module lists the components under `Components` and the pages under `Pages`.

A [filter](custom-components.md#add-a-filter), `table.NewCustomFilter`, sends `halogen-change` as a field does. Its value is the typed input that the filter's `QueryFunc` receives. A [layout](custom-components.md#add-a-layout), `form.NewCustomLayout`, receives its children in its light DOM. Give each child a `<slot>` in the shadow root, so the panel draws the fields with their labels and theme.

A [plugin](../plugins/build.md) ships the declarations and their elements together: its embedded module targets `halogen.CustomElements{}` and states the schema version its elements implement.

## Test the integration

Check the Go props against their schema with `halogentest.AssertCustomProps`, and boot the configured panel with `halogentest.AssertPanelBoots`. The browser's [frontend conformance](../../shared/write-a-renderer.md#frontend-conformance) checks the properties and events that the renderer relies on for each kind, which a server's boot doesn't reach.

## See also

- How-to: [Build a custom element](../../shared/custom-elements.md)
- How-to: [Integrate custom fields, columns and entries](custom-components.md)
- Reference: [Register and serve asset modules](asset-modules.md)
- How-to: [Package and publish a plugin](../plugins/publish.md)
- Testing: [Test server extensions and stores](../testing/extensions.md)
