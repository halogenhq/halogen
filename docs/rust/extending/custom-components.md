---
title: Integrate custom fields, columns and entries
description: Draw a field, column, entry, filter or layout with your own component, typed in Rust and registered in an asset module.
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

Start with the field that edits `Product::stock`.

```shell
laravel make:halogen-component StockStepper
```

The generator writes the Rust declaration, frontend component, JSON Schema and asset module registration. The panel's renderer supplies the frontend stubs. The first component also sets up the build and scripts.

Use `--column` or `--entry` for a read-only display. Those stubs and the field stub start with a `String` value. Change both the Rust type and the schema to match your column. Write the filter and layout declarations directly as shown below.

## Type the props and the value [#type-the-props]

Implement `CustomField` for `StockStepper`. `COMPONENT` names the browser registration. `StockStepperProps` tells the control how many units to add or subtract per press. `Value` describes the stock count it writes.

::include[../../../rust/examples/shop/src/admin/components/stock_stepper.rs#extending/custom-components/2]{meta='title="src/admin/components/stock_stepper.rs"'}

Serialize your own props in camel case. Halogen supplies the standard field props separately. Use the column's inner type for `Value`, even on a nullable column. A field needs [`FormValue`](https://docs.rs/halogen/latest/halogen/form/trait.FormValue.html) to decode submissions. A display column or entry only reads the value.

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

Import `StockStepper` and `StockStepperProps` from `crate::admin::components`. Bring `CustomField` into scope for the constructor. This `ProductResource` makes the name searchable and adds a required stepper that moves in tens.

::include[../../../rust/examples/shop/docs/extending/src/custom_components.rs#extending/custom-components/5]{meta='title="src/admin/resources/products.rs"'}

The control sends changes through `onChange`. The resource authorizes and saves stock with the other fields. Input that can't decode as `i32` fails validation with “The stock field is invalid.”

`live_on_blur` sends the value when focus leaves the stepper. The other [field options](../forms/field-basics.md) include `live`, `live_debounced` and `after_state_updated`.

An `i32` stepper accepts an `i32` or `Option<i32>` column. The latter allows an empty value. This `Form<Product>` tries to bind the stepper to the SKU.

::include[../../../rust/examples/shop/tests/compile_fail/extending/custom_components/bind_field_column_2.rs#extending/custom-components/6]{lang="rust,compile_fail" meta='title="src/admin/resources/products.rs"'}

`Product::sku` holds a `String`, so Rust rejects the binding. Use `Product::stock` or define a component with a string value. Columns and entries follow the same type rule.

## Register the asset module

List each component your entry registers on every panel that uses it. This `panel` function chooses `React` and registers one React entry for all five components.

::include[../../../rust/examples/shop/docs/extending/src/custom_components.rs#extending/custom-components/7]{meta='title="src/admin/mod.rs"'}

Match the manifest to each `COMPONENT` constant. The boot check verifies the renderer and names. A browser test checks that each loader resolves.

Run `npm run build:halogen` and deploy the entry and all emitted chunks. Keep the [import map dependencies](../../shared/asset-module-contract.md) external.

## Add a column

Define both displays in `stock_level.rs`. `StockLevel` implements `CustomColumn` and `StockLevelEntry` implements `CustomEntry`. They share an `i32` value and the `LEVELS` thresholds. Below 10 units the bar warns the user. At 100 it looks full.

::include[../../../rust/examples/shop/src/admin/components/stock_level.rs#extending/custom-components/8]{meta='title="src/admin/components/stock_level.rs"'}

In this version of `ProductResource::table`, import `LEVELS` and `StockLevel` from `crate::admin::components`. Align the sortable bar at the end of its cell. Show the SKU below it and compute the tooltip from `&Product`.

::include[../../../rust/examples/shop/docs/extending/src/custom_components.rs#extending/custom-components/9]{meta='title="src/admin/resources/products.rs"'}

`tooltip_with` computes text per record on the server. Use `tooltip` for fixed text. `description` reads a column and `description_with` computes text. Both descriptions appear in smaller, muted type.

Keep search on the product name. `searchable`, `searchable_individually`, `without_global_search` and `without_search_folding` require a text column.

The component gets the projected record values and your props. Empty nullable values arrive as `null`. Send only data the user may read, including props the component leaves off screen.

## Add an entry

For the View page, bring `CustomEntry` into scope and import `StockLevelEntry` with `LEVELS`. The resource's `infolist` places the stock bar after the product name.

::include[../../../rust/examples/shop/docs/extending/src/custom_components.rs#extending/custom-components/10]{meta='title="src/admin/resources/products.rs"'}

List both display names in the module so the renderer can resolve the cell and entry separately.

## Add a filter

Use a [custom filter](../tables/filter-basics.md) to keep products between two stock levels. The slider receives `StockSliderProps` with an upper limit of 100. Its `Value` is a `StockBounds` input with both thumb positions, and `query_with` keeps the products whose stock lies between them.

::include[../../../rust/examples/shop/docs/extending/src/custom_components.rs#extending/custom-components/11]{meta='title="src/admin/resources/products.rs"'}

The browser sends a range such as `filter[stock][min]=10&filter[stock][max]=40`. The closure takes a `Builder<Product>`, the user and the decoded `&StockBounds`, and both endpoints count. `indicators_with` gives the user a removable range indicator. Without it the indicator uses the filter label.

If the input can't decode, for example `filter[stock][min]=ten`, the list omits the stock condition and its indicator. As with a [QueryFilter](../tables/query-filter.md#schema), a custom filter without `query_with` would keep every record, so the panel refuses to boot.

```text
ProductResource's `stock` filter keeps every record: give it its query with `query_with`
```

## Add a layout

Implement `CustomLayout` to frame the price and sale price as a shelf tag. `ShelfTagProps` supplies the currency. The renderer places each child in a slot and the form retains both values.

::include[../../../rust/examples/shop/docs/extending/src/custom_components.rs#extending/custom-components/13]{meta='title="src/admin/resources/products.rs"'}

The tag takes one grid column and hides on View. Use `column_start` and `column_order` to position it. The fields inherit `hidden_on`, `visible_when`, `hidden_when` and `visible_for`. The resource skips denied fields during validation and writes. A layout can hold entries in an infolist too.

## Check props and registration

Run `assert_custom_props` against the schema with representative values. Boot the panel to check the manifests. [Test server extensions](../testing/extensions.md) covers both checks. Use [frontend conformance](../../shared/frontend-conformance.md) for the control, filter and layout in the browser.

## See also

- How-to: [Draw custom components](../../shared/custom-components.md)
- How-to: [Integrate custom elements](custom-elements.md)
- Reference: [Asset modules](asset-modules.md)
- Reference: [QueryFilter](../tables/query-filter.md)
- Explanation: [Types, boot checks and request checks](../concepts/type-safety.md)
