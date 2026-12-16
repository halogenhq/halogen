---
title: Integrate custom fields, columns and entries
description: Draw a field, column, entry, filter or layout with your own component, typed in Go and registered in an asset module.
type: how-to
related:
  - extending/asset-modules
  - extending/custom-elements
  - extending/themes
  - pages/custom-pages
  - testing/extensions
prerequisites:
  - concepts/schema-and-renderers
filament: Custom fields
---

Give Shop a stock stepper on the product form and a stock bar on the list and View pages. The same [schema and renderer](../concepts/schema-and-renderers.md) support a range filter and a shelf tag around the price inputs. See [Draw custom components](../../shared/custom-components.md) for the browser code.

## Generate the component

Start with the field that edits a product's `Stock`.

```shell
laravel make:halogen-component StockStepper
```

The generator writes the Go constructor with its props, the frontend component, the JSON Schema and the asset module registration. The panel's renderer supplies the frontend stubs. The first component also sets up the build and scripts.

Use `--column` or `--entry` for a read-only display. The generated constructor takes a pointer to a field of any type, and the schema starts with a string value. Change both to match your column. Write the filter and layout constructors directly as shown below.

## Type the props and the value [#type-the-props]

`StockStepper` returns a `form.CustomField`. Its second argument to `form.NewCustomField` names the browser registration. `StockStepperProps` tells the control how many units to add or subtract per press. The `*int` parameter is the type of the stock count it writes.

::include[../../../go/examples/shop/docs/extending/custom-components/admin/stock_stepper.go#extending/custom-components/2]{meta='title="admin/stock_stepper.go"'}

Name your own props in camel case with `json` tags. Halogen supplies the standard field props separately. A field's column decodes what the component submits. A display column or entry only reads the value.

Describe `StockStepperProps` at the root of the schema. Put `StockStepperValue` under `$defs`. Both `step` and the stock value are integers.

```json {title="resources/js/halogen/stock-stepper.schema.json"}
{
    "$schema": "https://json-schema.org/draft/2020-12/schema",
    "title": "StockStepperProps",
    "description": "What the `StockStepper` control receives besides its field's props.",
    "type": "object",
    "properties": {
        "step": {
            "description": "How many units one press of a button adds or takes away.",
            "type": "integer"
        }
    },
    "required": ["step"],
    "additionalProperties": false,
    "$defs": {
        "StockStepperValue": {
            "description": "The units on the shelf.",
            "type": "integer"
        }
    }
}
```

Generate the TypeScript declarations after each schema change. `--unreachableDefinitions` includes the value type even though the props don't reference it.

```shell
npx json2ts -i 'resources/js/halogen/*.schema.json' -o resources/js/halogen --unreachableDefinitions
```

## Bind the field to a column

Call the constructor with a pointer to the probe's field. This products resource makes the name searchable and adds a required stepper that moves in tens.

::include[../../../go/examples/shop/docs/extending/custom-components/admin/products.go#extending/custom-components/5]{meta='title="admin/products.go"'}

The control sends changes through `onChange`. The resource authorizes and saves stock with the other fields. Input that can't decode as an `int` fails validation with an error on `stock`.

`LiveOnBlur` sends the value when focus leaves the stepper. The other [field options](../forms/field-basics.md) include `Live`, `LiveDebounced` and `AfterStateUpdated`.

The constructor's parameter decides which columns the stepper takes. `StockStepper(&p.SKU, StockStepperProps{Step: 10})` doesn't compile.

```text
cannot use &p.SKU (value of type *string) as *int value in argument to StockStepper
```

`SKU` is a `string`. Use `&p.Stock`, or write a component with a string value. Columns and entries follow the same rule. To take a nullable column too, give the constructor a type parameter, `StockStepper[V int | *int](field *V, props StockStepperProps)`. The component then receives `null` for an empty value.

## Register the asset module

List each component your entry registers on every panel that uses it. This `Panel` function chooses React and registers one React entry for all five components.

::include[../../../go/examples/shop/docs/extending/custom-components/admin/panel.go#extending/custom-components/7]{meta='title="admin/panel.go"'}

Match the manifest to the name that each constructor passes. The boot check verifies the renderer and names. A browser test checks that each loader resolves.

Run `npm run build:halogen` and deploy the entry and all emitted chunks. Keep the [import map dependencies](../../shared/asset-module-contract.md) external.

## Add a column

Define both displays in `stock_level.go`. `StockLevel` returns a `table.CustomColumn` and `StockLevelEntry` an `entries.CustomEntry`. They share an `int` value and the thresholds in `levels`. Below 10 units the bar warns the user. At 100 it looks full.

::include[../../../go/examples/shop/docs/extending/custom-components/admin/stock_level.go#extending/custom-components/8]{meta='title="admin/stock_level.go"'}

Give the products resource this table. It aligns the sortable bar at the end of its cell, shows the SKU below it and computes the tooltip from the product.

::include[../../../go/examples/shop/docs/extending/custom-components/admin/stock_table.go#extending/custom-components/9]{meta='title="admin/products.go"'}

`TooltipFunc` computes text per record on the server. Use `Tooltip` for fixed text. `Description` reads a column and `DescriptionFunc` computes text. Both descriptions appear in smaller, muted type. A custom column takes the [settings that every column shares](https://pkg.go.dev/halogenhq.dev/halogen/table#CustomColumn) too.

Keep search on the product name. `SearchableIndividually`, `WithoutGlobalSearch` and `WithoutSearchFolding` suit a custom column over text.

The component gets the projected record values and your props. Empty nullable values arrive as `null`. Send only data the user may read, including props the component leaves off screen.

## Add an entry

For the View page, pass `StockInfolist` to the resource's `Infolist`. It places the stock bar after the product name.

::include[../../../go/examples/shop/docs/extending/custom-components/admin/stock_table.go#extending/custom-components/10]{meta='title="admin/products.go"'}

List both display names in the module so the renderer can resolve the cell and entry separately.

## Add a filter

Use a [custom filter](../tables/filter-basics.md) to keep products between two stock levels. The slider receives `StockSliderProps` with an upper limit of 100. Its value decodes as a `StockBounds` with both thumb positions, and `QueryFunc` keeps the products whose stock lies between them.

::include[../../../go/examples/shop/docs/extending/custom-components/admin/stock_slider.go#extending/custom-components/11]{meta='title="admin/products.go"'}

The browser sends a range such as `filter[stock][min]=10&filter[stock][max]=40`. The function takes a `*model.Builder[models.Product]`, the user and the decoded `*StockBounds`, and both endpoints count. `IndicatorsFunc` gives the user a removable range indicator. Without it the indicator uses the filter label.

If the input can't decode, for example `filter[stock][min]=ten`, the list omits the stock condition and its indicator. As with a [QueryFilter](../tables/query-filter.md#schema), a custom filter without `QueryFunc` would keep every record, so the panel refuses to boot.

```text
the stock filter has no query: give it one with QueryFunc
```

## Add a layout

Return a `form.CustomLayout` to frame the price and sale price as a shelf tag. `ShelfTagProps` supplies the currency. The renderer places each child in a slot and the form retains both values.

::include[../../../go/examples/shop/docs/extending/custom-components/admin/shelf_tag.go#extending/custom-components/13]{meta='title="admin/products.go"'}

The tag takes one grid column and hides on View. Use `ColumnStart` and `ColumnOrder` to position it. The fields inherit `HiddenOn`, `VisibleWhen`, `HiddenWhen` and `VisibleFor`. The resource skips denied fields during validation and writes. A layout can hold entries in an infolist too.

## Check props and registration

Run `halogentest.AssertCustomProps` against the schema with a page that holds the component. Boot the panel with `halogentest.AssertPanelBoots` to check the manifests. [Test server extensions](../testing/extensions.md) covers both checks. Use [frontend conformance](../../shared/frontend-conformance.md) for the control, filter and layout in the browser.

## See also

- How-to: [Draw custom components](../../shared/custom-components.md)
- How-to: [Integrate custom elements](custom-elements.md)
- Reference: [Asset modules](asset-modules.md)
- Reference: [QueryFilter](../tables/query-filter.md)
- Explanation: [Types, boot checks and request checks](../concepts/type-safety.md)
