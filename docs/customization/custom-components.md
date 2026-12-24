---
title: Custom Components
description: Draw your own field, column, entry, filter or layout in React, and let Halogen validate and save its value.
type: how-to
api:
  rust: halogen::custom
  go: halogenhq.dev/halogen/form.CustomField
  php: Halogen\Form\CustomField
related:
  - customization/custom-elements
  - customization/render-hooks
  - forms/fields
  - plugins/build-a-plugin
---

## Introduction

Halogen has a field for most kinds of data. Sometimes your data needs a control of its own, such as a stepper for counting stock or a map for picking an address. You may write that control in React and use it like any other field.

A custom component has two halves:

- On the server, you give the component a name and say what data it receives.
- In the browser, you write the React component that draws it.

Halogen does the rest. It shows the label, the help text and the errors, checks the value, and saves it with the form.

This page starts with a field. :rust[[Columns and entries](#drawing-a-column-or-an-entry), [filters](#drawing-a-filter)]:go[[Columns and entries](#drawing-a-column-or-an-entry), [filters](#drawing-a-filter)]:php[[Columns, entries](#drawing-a-column-or-an-entry)] and [layouts](#drawing-a-layout) work the same way. If you want to write plain JavaScript instead of React, read [Custom Elements](custom-elements.md).

## Creating a field

This command creates the files of a field:

:::rust
```shell
laravel make:halogen-component StockStepper
```

The command also adds the component to your panel.
:::

:::go
```shell
laravel make:halogen-component StockStepper
```

The command prints the `AssetModules` line for your panel. [Add it yourself](#registering-the-component).
:::

:::php
```shell
php artisan make:halogen-component StockStepper
```

The command prints the `assetModules` line for your panel. [Add it yourself](#registering-the-component).
:::

Then install the packages that build the component and its types:

```shell
npm install --save-dev @halogenhq/react @vitejs/plugin-react vite json-schema-to-typescript
```

Add `--column` for a table column or `--entry` for an infolist entry. You write the server half of a :rust[filter or a layout]:go[filter or a layout]:php[layout] by hand.

### Describing the field on the server

The stepper receives the number of units that one press adds:

::include[../../rust/examples/shop/src/admin/components/stock_stepper.rs#extending/custom-components/2]{meta='title="src/admin/components/stock_stepper.rs"'}

::include[../../go/examples/shop/docs/extending/custom-components/admin/stock_stepper.go#extending/custom-components/2]{meta='title="admin/stock_stepper.go"'}

::include[../../php/examples/shop/docs/app/Components/StockStepper.php#extending/custom-components/2]{meta='title="app/Admin/Components/StockStepper.php"'}

:::rust
- `COMPONENT` is the name that you register the React component with.
- `Props` is the data that the component receives. Use `()` if it needs none.
- `Value` is the type of the value. The column in the database holds the same type, or an `Option` of it. Numbers, texts, booleans and dates work as they are. A type of your own must implement `FormValue`.
:::

:::go
- `StockStepper` is the name that you register the React component with.
- `Props` takes the data that the component receives. Give its fields `json` tags, so that JavaScript reads them in camelCase. Leave `Props` out if the component needs no data.
- The parameter's type is the type of the value. For a column that may be empty, take a `**int`.
:::

:::php
- `StockStepper` in `CustomField::make` is the name that you register the React component with.
- `props` takes the data that the component receives. Leave it out if the component needs no data.
- The column's cast says what value the field takes. This one is an integer, so Halogen refuses text. For a cast of your own, add a [rule](../forms/validation.md).
:::

The browser can read the props, so don't put anything in them that the user may not see.

### Adding the field to a form

Use the component like a built-in field. It has the [methods that all fields have](../forms/fields.md), such as :rust[`label`]:go[`Label`]:php[`label`] and :rust[`required`]:go[`Required`]:php[`required`]:

::include[../../rust/examples/shop/docs/extending/src/custom_components.rs#extending/custom-components/5]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/extending/custom-components/admin/products.go#extending/custom-components/5]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/app/Components/ProductResource.php#extending/custom-components/5]{meta='title="app/Admin/ProductResource.php"'}

:::rust
If you use the field for a column of another type, your code doesn't compile. A stepper for numbers can't edit the SKU:
:::

::include[../../rust/examples/shop/tests/compile_fail/extending/custom_components/bind_field_column_2.rs#extending/custom-components/6]{lang="rust,compile_fail" meta='title="src/admin/resources/products.rs"'}

:::rust
The compiler reports:

```text
error[E0277]: a component whose `Value` is `i32` can't bind to a column of type `String`
```
:::

:::go
The function takes an `*int`, so your code doesn't compile if you pass `&p.SKU`, which is a string.
:::

:::php
The `Column<Product, int>` comment tells PHPStan which columns the field may edit. It reports `$product->sku`, which is a string.
:::

### Setting a default value

You may fill the field in on the create page using the :rust[`default`]:go[`Default`]:php[`default`] method:

::include[../../rust/examples/shop/docs/extending/src/custom_components.rs#extending/custom-components/default]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/extending/custom-components/admin/stock_default.go#extending/custom-components/default]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/customization/custom-components.php#extending/custom-components/default]{meta='title="app/Admin/ProductResource.php"'}

## Drawing the field [#draw]

The command also wrote a JSON Schema, which describes the props and the value. Update it when you change the server half:

```json {title="resources/js/halogen/stock-stepper.schema.json"}
{
  "title": "StockStepperProps",
  "type": "object",
  "properties": { "step": { "type": "integer" } },
  "required": ["step"],
  "additionalProperties": false,
  "$defs": { "StockStepperValue": { "type": "integer" } }
}
```

You may then generate the TypeScript types from it:

```shell
npx json2ts -i 'resources/js/halogen/*.schema.json' -o resources/js/halogen --unreachableDefinitions
```

The component reads the value from `field.value` and sends every change with `field.onChange`:

```tsx {title="resources/js/halogen/components/stock-stepper.tsx"}
import type { CustomFieldProps } from '@halogenhq/core';
import type { StockStepperProps, StockStepperValue } from '../stock-stepper.schema';

export default function StockStepper(field: CustomFieldProps<StockStepperProps, StockStepperValue>) {
    return <input type="number" id={field.id} step={field.component.props.step}
        disabled={field.disabled} value={field.value ?? ''}
        aria-describedby={field.ariaDescribedBy} aria-invalid={Boolean(field.error)}
        onBlur={field.onBlur} onChange={({ currentTarget }) =>
            field.onChange(Number.isNaN(currentTarget.valueAsNumber) ? null : currentTarget.valueAsNumber)
        } />;
}
```

A field receives these props:

| Prop | Use |
|---|---|
| `component.props` | The data from the server. |
| `value` | The current value, or `null` when the field is empty. |
| `onChange` | Call it with the next value. Send `null` when the user clears the field. |
| `onBlur` | Call it when the user leaves the control. Halogen then sends a value that it held back, and checks the field if it uses [live validation](../forms/validation.md). |
| `id` | Put it on the control, so that a click on the label focuses it. |
| `ariaDescribedBy`, `error` | Put them on the control, so that a screen reader reads the help text and the error. |
| `disabled` | Don't let the user change the value while it is true. |
| `options` | :rust[[Search for options](#searching-for-options).]:go[[Search for options](#searching-for-options).]:php[Not sent in PHP.] |
| `upload` | :rust[[Upload a file](#uploading-files).]:go[[Upload a file](#uploading-files).]:php[Not sent in PHP.] |

### Translating the text [#give-the-component-words]

If the component has text of its own, send it in the props as :rust[a `Label`]:go[an `i18n.Label`]:php[a call to `__()`]. The user then reads it in the language of the panel, once you [add the translations](../panels/languages.md). Replace a placeholder such as `:count` in the component.

## Registering the component

The browser finds the component by its name. The command writes this file for you:

```ts {title="resources/js/halogen-extensions.ts"}
import { registerHalogenComponent } from '@halogenhq/core/registry';

registerHalogenComponent('StockStepper', () => import('./halogen/components/stock-stepper'));
```

The name must be the same as on the server, and different from Halogen's own components.

An asset module is the built JavaScript file with a list of the components in it. The panel loads it with the :rust[`asset_module`]:go[`AssetModules`]:php[`assetModules`] method. It only has the stepper so far:

::include[../../rust/examples/shop/docs/extending/src/custom_components.rs#extending/custom-components/7]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/extending/custom-components/admin/panel.go#extending/custom-components/7]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Components/Snippets.php#extending/custom-components/7]{meta='title="app/Providers/AdminPanelProvider.php"'}

When you write another component, register it in the file above and add its name to this list. If a page uses a component that no module lists, or two modules list the same one, the panel doesn't start.

### Building the JavaScript

Build the file before you :rust[start the application]:go[start the application]:php[open the panel], because the panel checks that it exists:

```shell
npm run build:halogen
```

While you work on a component, run `npm run watch:halogen` instead. It builds the file again after each change.

The build empties `public/build/halogen-extensions` first, so don't keep other files there. Deploy the whole directory, with its `manifest.json`:rust[, and restart the application afterwards]:go[, and restart the application afterwards]. The manifest tells browsers when a file has changed.

If your components use Tailwind classes, also [compile a stylesheet](themes.md#compiling-your-own-stylesheet) that includes them.

### Loading more than one module [#targets]

A module holds either React components or [custom elements](custom-elements.md). :rust[The first value says which, so a panel]:go[The first value says which, so a panel]:php[A panel] that has both adds two modules:

::include[../../rust/examples/shop/docs/extending/src/asset_modules.rs#extending/asset-modules/1]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/extending/asset-modules/admin/panel.go#extending/asset-modules/1]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Components/Snippets.php#extending/asset-modules/1]{meta='title="app/Providers/AdminPanelProvider.php"'}

List the components of [custom pages](../panels/custom-pages.md#custom-pages) with :rust[`pages`]:go[`Pages`]:php[`pages`], and everything else with :rust[`components`]:go[`Components`]:php[`components`].

:rust[A plugin embeds its files in its own package, which [Building a Plugin](../plugins/build-a-plugin.md#adding-javascript-to-the-plugin) explains.]:go[A plugin embeds its files in its own package, which [Building a Plugin](../plugins/build-a-plugin.md#adding-javascript-to-the-plugin) explains.]

### Loading a stylesheet

If you have plain CSS that needs no Tailwind, load it using the :rust[`stylesheet`]:go[`Stylesheet`]:php[`stylesheet`] method. It comes after Halogen's own CSS, so your rules win:

::include[../../rust/examples/shop/docs/extending/src/asset_modules.rs#extending/asset-modules/stylesheet]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/extending/asset-modules/stylesheet/panel.go#extending/asset-modules/stylesheet]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Components/Snippets.php#extending/asset-modules/stylesheet]{meta='title="app/Providers/AdminPanelProvider.php"'}

The file is under `public/`. :rust[For a stylesheet on another site, also allow its address in the [content security policy](../production/security.md#csp).]:go[For a stylesheet on another site, also allow its address in the [content security policy](../production/security.md#csp).]:php[A stylesheet on another site isn't accepted.]

### When a component fails

If a component throws an error or its file doesn't load, a short notice takes its place, with a **Try again** button. The rest of the page keeps working, and your users can still fill in and save the form.

You don't need an error boundary of your own. React writes the error to the console of the browser, so look there first.

## Drawing a column or an entry

A column shows a value in the table, and an entry shows it on the view page. This bar shows how full a shelf is. Both use the same data:

::include[../../rust/examples/shop/src/admin/components/stock_level.rs#extending/custom-components/8]{meta='title="src/admin/components/stock_level.rs"'}

::include[../../go/examples/shop/docs/extending/custom-components/admin/stock_level.go#extending/custom-components/8]{meta='title="admin/stock_level.go"'}

::include[../../php/examples/shop/docs/app/Components/StockLevel.php#extending/custom-components/8]{meta='title="app/Admin/Components/StockLevel.php"'}

Add the column to the table. It has the [methods that all columns have](../tables/columns.md), so your team may sort by it or read more in a tooltip:

::include[../../rust/examples/shop/docs/extending/src/custom_components.rs#extending/custom-components/9]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/extending/custom-components/admin/stock_table.go#extending/custom-components/9]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/app/Components/ProductResource.php#extending/custom-components/9]{meta='title="app/Admin/ProductResource.php"'}

Add the entry to the infolist:

::include[../../rust/examples/shop/docs/extending/src/custom_components.rs#extending/custom-components/10]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/extending/custom-components/admin/stock_table.go#extending/custom-components/10]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/app/Components/ProductResource.php#extending/custom-components/10]{meta='title="app/Admin/ProductResource.php"'}

Describe the data of the column in its schema, then [generate the types](#draw) again:

```json {title="resources/js/halogen/stock-level.schema.json"}
{
  "title": "StockLevelProps",
  "type": "object",
  "properties": { "reorderAt": { "type": "integer" }, "fullAt": { "type": "integer" } },
  "required": ["reorderAt", "fullAt"],
  "additionalProperties": false,
  "$defs": { "StockLevelValue": { "type": "integer" } }
}
```

The React component of a column receives `column`, `value` and `record`. Your data is in `column.props`:

```tsx {title="resources/js/halogen/components/stock-level.tsx"}
import type { CustomColumnProps } from '@halogenhq/core';
import type { StockLevelProps, StockLevelValue } from '../stock-level.schema';

export default function StockLevel({ column, value }: CustomColumnProps<StockLevelProps, StockLevelValue>) {
    const { reorderAt, fullAt } = column.props;

    return <meter aria-label={`${value ?? 0} units`} value={value ?? 0}
        max={fullAt} low={reorderAt} optimum={fullAt} />;
}
```

An entry receives `component` and `value`, so its data is in `component.props`. The type is `CustomEntryProps`. In both, `value` is `null` if the database column is empty.

## Drawing a filter

A filter component lets the user choose which records to see. This slider keeps the products with a stock between two numbers:

::include[../../rust/examples/shop/docs/extending/src/custom_components.rs#extending/custom-components/11]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/extending/custom-components/admin/stock_slider.go#extending/custom-components/11]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/app/Components/Slider/StockBounds.php#extending/custom-components/11]{meta='title="app/Admin/StockBounds.php"'}

::include[../../php/examples/shop/docs/app/Components/Slider/ProductResource.php#extending/custom-components/11]{meta='title="app/Admin/ProductResource.php"'}

:rust[`query_with`]:go[`QueryFunc`]:php[`queryUsing`] receives what the user chose and narrows the query. Every custom filter needs it. :rust[`indicators_with`]:go[`IndicatorsFunc`]:php[`indicatorsUsing`] returns the labels that show above the table while the filter is on.

By default, the filter is behind the filter button. Use :rust[`always_visible`]:go[`AlwaysVisible`]:php[`alwaysVisible`] to show it above the table instead, as [Filters](../tables/filters.md) explains.

The React component receives `filter`, `value`, `onChange` and `labelId`, with the type `CustomFilterProps`:

- Read your data from `filter.props`.
- Call `onChange` with an object whose values are strings, such as `{ min: '10', max: '50' }`. Call it with `undefined` to clear the filter.
- Put `aria-labelledby={labelId}` on the control.

The value is part of the page's address. If someone changes it to something that the server can't read, Halogen ignores that filter. The other filters still apply.

## Drawing a layout

A layout is a frame around other fields. This one draws the prices of a product inside a shelf tag:

::include[../../rust/examples/shop/docs/extending/src/custom_components.rs#extending/custom-components/13]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/extending/custom-components/admin/shelf_tag.go#extending/custom-components/13]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/customization/custom-components.php#extending/custom-components/13]{meta='title="app/Admin/ProductResource.php"'}

:rust[Put the fields in `schema`.]:go[Pass the fields after the name.]:php[Put the fields in `schema`.] They keep their own names and validation, as if the layout weren't there. If you hide the layout, its fields are hidden too.

By default, the layout is as wide as the form. Use :rust[`column_span`]:go[`ColumnSpan`]:php[`columnSpan`] to make it narrower, and :rust[`column_start` and `column_order`]:go[`ColumnStart` and `ColumnOrder`]:php[`columnStart` and `columnOrder`] to place it. They work as they do for a [field](../forms/fields.md). You may also show or hide the layout with the same methods as a field, such as :rust[`hidden_on`]:go[`HiddenOn`]:php[`hiddenOn`].

The React component has the type `CustomLayoutProps`. It receives your data in `component.props` and the fields in `slots`, a list in the order that you wrote them:

```tsx {title="resources/js/halogen/components/shelf-tag.tsx"}
import type { CustomLayoutProps } from '@halogenhq/core';
import type { ReactNode } from 'react';

export default function ShelfTag({ component, slots }: CustomLayoutProps<{ currency: string }, ReactNode>) {
    return <div className="grid gap-4 border border-dashed p-4">
        <span>{component.props.currency}</span>
        {slots}
    </div>;
}
```

## Storing a value in another table

Usually a field edits one column of its record. If the value is in a table of your own, :rust[implement `RelatedValue`]:go[implement `form.RelatedValue`]:php[extend `RelatedValue`]. It has one method that loads the value and one that saves it. This one keeps the stock at which a product must be ordered again:

::include[../../rust/examples/shop/src/admin/plugins/stock_alerts.rs#extending/build-a-plugin/reorder-points]{meta='title="src/admin/plugins/stock_alerts.rs"'}

::include[../../go/examples/shop/admin/plugins/reorder_points.go#extending/build-a-plugin/reorder-points]{meta='title="admin/plugins/reorder_points.go"'}

::include[../../php/examples/shop/app/Admin/Plugins/ReorderPoints.php#extending/build-a-plugin/reorder-points]{meta='title="app/Admin/Plugins/ReorderPoints.php"'}

:rust[The table needs a [migration](../plugins/build-a-plugin.md#keep-a-products-reorder-point) of its own.]:go[The table needs a [migration](../plugins/build-a-plugin.md#keep-a-products-reorder-point) of its own.]:php[The table needs a [migration](../plugins/build-a-plugin.md#keep-a-products-reorder-point) of its own, with the ID of the product as its key.]

:php[`cast` says what the value is, as the `casts` of a model do.]

:rust[`load`]:go[`Load`]:php[`load`] receives all the records of a page at once. :rust[Return one value for each, in the same order.]:go[Return one value for each, in the same order.]:php[Return the values by the ID of their record. You may leave out a record without a value.] :rust[`save`]:go[`Save`]:php[`save`] runs in the same transaction as the record, so either both are saved or neither is.

::::rust
The field takes a name, the props and the value. The name must differ from the model's columns and relationships:

:::warning
The type of the value must implement `Serialize`, `Deserialize` and `JsonSchema`. For a field, it must also implement `FormValue`, and be the `Value` of your component or an `Option` of it.
:::
::::

:::go
The model needs a field for the value, with the tag `db:"-"` because it isn't a column. Pass a pointer to it:
:::

:::php
Name the field with `input`, since no column holds its value. The name must differ from the model's columns and relationships:
:::

::include[../../rust/examples/shop/src/admin/resources/products.rs#extending/build-a-plugin/reorder-point-field]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/admin/products.go#extending/build-a-plugin/reorder-point-field]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/app/Admin/ProductResource.php#extending/build-a-plugin/reorder-point-field]{meta='title="app/Admin/ProductResource.php"'}

:::php
The [HTTP API](../ai-and-api/http-api.md) and AI clients read and write the value too. Return a JSON Schema from `schema` if they should know more about it than its cast says.
:::

This needs a model in your database. A [resource that reads from an API](../resources/custom-data-sources.md) saves everything in its own store instead.

If the user only picks from a list of options, use a [checkbox list](../forms/checkbox-list.md#store-related-values), which needs no JavaScript. Its value is a list, and your type must also return the options. The reorder point has neither, so it needs a field of its own.

### Knowing who saves and what changed

The next examples belong to a field that edits a product's tags. Its :rust[`save`]:go[`Save`]:php[`save`] returns the old and the new names for the [activity log](../resources/activity-log.md), or :rust[`None`]:go[`nil`]:php[`null`] if there is nothing to log:

::include[../../rust/examples/shop/docs/extending/src/custom_components.rs#extending/custom-components/related-save]{meta='title="src/admin/tag_slugs.rs"'}

::include[../../go/examples/shop/docs/extending/custom-components/admin/tag_slugs.go#extending/custom-components/related-save]{meta='title="admin/tag_slugs.go"'}

::include[../../php/examples/shop/docs/app/RelatedValues/TagSlugs.php#extending/custom-components/related-save]{meta='title="app/Admin/TagSlugs.php"'}

:::rust
`Change::new` takes the two values. The last argument of `save` and `check` tells you about the request:
:::

:::go
`form.Change` holds the two values. The last argument of `Save` and `Check` tells you about the field and the record, and the context about the request:
:::

:::php
`Change` holds the two values. The last argument of `save` and `check` tells you about the field and the record:
:::

| To read | Rust | Go | PHP |
|---|---|---|---|
| The name of the field, for an error | `field()` | `Field` | `$save->field`, `$check->field` |
| Whether the record is new | `created()` in `save`, `creates()` in `check` | `Created` in `Save`, `Creates` in `Check` | `$save->created`, `$check->creates` |
| The user | `user::<User>()` | `auth.User[models.User](ctx)` | `Auth::user()` |
| The language of the page | `locale()`, in `load` too | `i18n.Locale(ctx)` | `app()->getLocale()` |

:rust[`user` returns `None` if the panel's users have another type.]

### Showing the value in a table

A text column or entry may show the same value:

::include[../../rust/examples/shop/docs/extending/src/custom_components.rs#extending/custom-components/related-columns]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/extending/custom-components/admin/reorder_points.go#extending/custom-components/related-columns]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/app/RelatedValues/ReorderedProductResource.php#extending/custom-components/related-columns]{meta='title="app/Admin/ProductResource.php"'}

The column only needs :rust[`load`, but its type must implement the whole trait]:go[the `Load` method, which is the `form.RelatedLoader` interface]:php[the `load` method]. It loads its values after the table is on the page, with one call for all rows. It can't be sorted or searched:rust[, and it stays empty in relation managers and table widgets]:go[, and it stays empty in relation managers and table widgets]. :php[In a relation manager or a table widget, it loads with the rows.]

:rust[The entry reads its value from the form, so the form must have a field with the same name.]:go[The entry reads its value from the form, so the form must have a field with the same name.]:php[The entry calls `load` with one record.] If only some users may see :rust[that field, give the column]:go[that field, give the column]:php[the form's field, give the column and the entry] the same :rust[`visible_for`]:go[`VisibleFor`]:php[`visibleFor`].

You may also draw the value with a component of your own:

::include[../../rust/examples/shop/docs/extending/src/custom_components.rs#extending/custom-components/related-custom-columns]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/extending/custom-components/admin/reorder_mark.go#extending/custom-components/related-custom-columns]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/app/RelatedValues/ProductResource.php#extending/custom-components/related-custom-columns]{meta='title="app/Admin/ProductResource.php"'}

:php[A custom column loads its values with the table, in one call.]

### Validating the value

To refuse a value, :rust[implement `check`]:go[implement `form.RelatedChecker`]:php[write a `check` method that throws a `ValidationException`]:

::include[../../rust/examples/shop/docs/extending/src/custom_components.rs#extending/custom-components/related-check]{meta='title="src/admin/tag_slugs.rs"'}

::include[../../go/examples/shop/docs/extending/custom-components/admin/tag_slugs.go#extending/custom-components/related-check]{meta='title="admin/tag_slugs.go"'}

::include[../../php/examples/shop/docs/app/RelatedValues/TagSlugs.php#extending/custom-components/related-check]{meta='title="app/Admin/TagSlugs.php"'}

This always runs before the record is saved. If the field uses [live validation](../forms/validation.md), it also runs when the user changes the value and leaves the field. The error shows under the field. For an error about one item of a list, add its position to the name of the field.

### Noticing changes by someone else

Halogen warns the user when someone else changed the value while they were editing it. It compares the whole value as JSON. If two values can look different and mean the same, return a version of your own from :rust[`version`]:go[`Version`, the method of `form.RelatedVersioner`]:php[`version`]. Here, the order of the tags doesn't matter:

::include[../../rust/examples/shop/docs/extending/src/custom_components.rs#extending/custom-components/related-version]{meta='title="src/admin/tag_slugs.rs"'}

::include[../../go/examples/shop/docs/extending/custom-components/admin/tag_slugs.go#extending/custom-components/related-version]{meta='title="admin/tag_slugs.go"'}

::include[../../php/examples/shop/docs/app/RelatedValues/TagSlugs.php#extending/custom-components/related-version]{meta='title="app/Admin/TagSlugs.php"'}

### Searching for options

If there are too many options to send at once, let the component search for them. :rust[Set `SEARCHES` to `true` and implement `search` and `labels`:]:go[Implement `form.RelatedSearcher`:]:php[Implement the `SearchesOptions` interface:]

::include[../../rust/examples/shop/docs/extending/src/custom_components.rs#extending/custom-components/related-search]{meta='title="src/admin/tag_slugs.rs"'}

::include[../../go/examples/shop/docs/extending/custom-components/admin/tag_slugs.go#extending/custom-components/related-search]{meta='title="admin/tag_slugs.go"'}

::include[../../php/examples/shop/docs/app/RelatedValues/TagSlugs.php#extending/custom-components/related-search]{meta='title="app/Admin/TagSlugs.php"'}

In the browser, `options.search(text)` returns the options that match. `options.labels(values)` returns the names of the values that are already saved, up to 50 at a time.

### Uploading files

The component may also take files. Use :rust[`uploads`]:go[`Uploads`]:php[`uploads`] to say which ones:

::include[../../rust/examples/shop/docs/extending/src/custom_components.rs#extending/custom-components/related-upload-field]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/extending/custom-components/admin/certificates_form.go#extending/custom-components/related-upload-field]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/app/RelatedValues/ProductResource.php#extending/custom-components/related-upload-field]{meta='title="app/Admin/ProductResource.php"'}

:rust[`accepted_file_types`]:go[`AcceptedFileTypes`]:php[`acceptedFileTypes`] takes MIME types, such as `application/pdf`, or extensions. :rust[`max_size`]:go[`MaxSize`]:php[`maxSize`] is the largest size in kilobytes of 1,024 bytes. You may also set the smallest size using :rust[`min_size`]:go[`MinSize`]:php[`minSize`], or only accept images using :rust[`image`]:go[`Image`]:php[`image`].

In the browser, `upload(file, { signal, onProgress })` sends the file and returns a token. Put the token in the value. When the user saves the form, your code exchanges it for the file:

::include[../../rust/examples/shop/docs/extending/src/custom_components.rs#extending/custom-components/related-uploads]{meta='title="src/admin/certificates.rs"'}

::include[../../go/examples/shop/docs/extending/custom-components/admin/certificates.go#extending/custom-components/related-uploads]{meta='title="admin/certificates.go"'}

::include[../../php/examples/shop/docs/app/RelatedValues/Certificates.php#extending/custom-components/related-uploads]{meta='title="app/Admin/Certificates.php"'}

Both methods find the file by its token, but they do different things:

- In :rust[`check`, `upload` only looks at the file. It returns `None`]:go[`Check`, `Upload` only looks at the file. It returns `nil`]:php[`check`, `upload` only looks at the file. It returns `null`] if the token isn't valid. :rust[Imports have no uploaded files, so it returns `None` there too.]:go[Imports have no uploaded files, so it returns `nil` there too.]
- In :rust[`save`, `upload`]:go[`Save`, `Upload`]:php[`save`, `upload`] takes the file. Halogen deletes the uploaded copy once the record is saved, so store the file somewhere else. If the save fails, the copy stays and the user can save again.

:rust[`name` returns]:go[`Name` returns]:php[`name` is] the file's name on the user's device. :rust[`read` returns its contents as a stream, so a large file doesn't fill the memory.]:go[`Open` returns its contents as a stream, so a large file doesn't fill the memory. Close the stream when you are done.]:php[`file()` returns the file itself, which `putFile` stores without reading it into memory.]

If the save fails later, the database goes back to how it was, but the file that you stored is still on the disk. :rust[`on_rollback`]:go[`OnRollback`]:php[`onRollback`] runs your code in that case, so you can delete it. :rust[It never runs for a save without a transaction.]:go[It never runs for a save without a transaction.]

### Copying and importing the value

When the user [replicates a record](../actions/built-in-actions.md), the copy starts without the value. :rust[Implement `replicate`]:go[Implement `form.RelatedReplicator`]:php[Write a `replicate` method] to copy it:

::include[../../rust/examples/shop/docs/extending/src/custom_components.rs#extending/custom-components/related-replicate]{meta='title="src/admin/tag_slugs.rs"'}

::include[../../go/examples/shop/docs/extending/custom-components/admin/tag_slugs.go#extending/custom-components/related-replicate]{meta='title="admin/tag_slugs.go"'}

::include[../../php/examples/shop/docs/app/RelatedValues/TagSlugs.php#extending/custom-components/related-replicate]{meta='title="app/Admin/TagSlugs.php"'}

The person who writes the action can still leave the value out, with :rust[`excluded_attributes`]:go[`ExcludedAttributes`]:php[`excludedAttributes`]. Your method isn't called then, or when the user may not see or change the field.

An [import](../resources/importing.md) reads the value from one cell of a file. :rust[Set `IMPORTS` to `true` and implement `import`]:go[Implement `form.RelatedImporter`]:php[Implement the `ImportsValue` interface] to turn that text into a value:

::include[../../rust/examples/shop/docs/extending/src/custom_components.rs#extending/custom-components/related-import]{meta='title="src/admin/tag_slugs.rs"'}

::include[../../go/examples/shop/docs/extending/custom-components/admin/tag_slugs.go#extending/custom-components/related-import]{meta='title="admin/tag_slugs.go"'}

::include[../../php/examples/shop/docs/app/RelatedValues/TagSlugs.php#extending/custom-components/related-import]{meta='title="app/Admin/TagSlugs.php"'}

### Checking your settings at startup

If your type has settings that could be wrong, return a message for each problem from :rust[`problems`]:go[a method named `Problems`]:php[`problems`]. The application then stops at startup and prints them:

::include[../../rust/examples/shop/docs/extending/src/custom_components.rs#extending/custom-components/related-problems]{meta='title="src/admin/tag_slugs.rs"'}

::include[../../go/examples/shop/docs/extending/custom-components/admin/tag_slugs.go#extending/custom-components/related-problems]{meta='title="admin/tag_slugs.go"'}

::include[../../php/examples/shop/docs/app/RelatedValues/TagSlugs.php#extending/custom-components/related-problems]{meta='title="app/Admin/TagSlugs.php"'}

## Testing the component

A test can check that the props match the JSON Schema, so that the two halves don't drift apart. Use :rust[`assert_custom_props`, which [Testing plugins](../testing/plugins-and-apis.md) shows.]:go[`halogentest.AssertCustomProps`, which [Testing plugins](../testing/plugins-and-apis.md) shows.]:php[`assertCustomProps` on a page that shows the component, with the component's name and the path of its schema.]

## Available methods

A custom field, column or entry also has the methods that every [field](../forms/fields.md#available-methods), [column](../tables/columns.md#available-methods) or [entry](../infolists/entries.md#available-methods) has.

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Field | `CustomField` | `form.NewCustomField` | `CustomField::make` | Edit a value with your component. |
| Column | `CustomColumn` | `table.NewCustomColumn` | `CustomColumn::make` | Show a value in a table. |
| Entry | `CustomEntry` | `entries.NewCustomEntry` | `CustomEntry::make` | Show a value on the view page. |
| Filter | `CustomFilter` | `table.NewCustomFilter` | `CustomFilter::make` | Narrow a list with your component. |
| Layout | `CustomLayout`, with `schema` | `form.NewCustomLayout` | `CustomLayout::make`, with `schema` | Draw a frame around fields. |
| Layout's place | `column_span`, `column_span_full`, `column_start`, `column_order` | `ColumnSpan`, `ColumnSpanFull`, `ColumnStart`, `ColumnOrder` | `columnSpan`, `columnSpanFull`, `columnStart`, `columnOrder` | Set its width and position in the grid. |
| Data | `Props`, set in `new` | `Props` | `props` | Send data to the component. |
| Default | `default` | `Default` | `default` | Fill the field in on the create page. |
| Filter query | `query_with` | `QueryFunc` | `queryUsing` | Narrow the query with the chosen value. |
| Filter labels | `indicators_with` | `IndicatorsFunc` | `indicatorsUsing` | Show what the filter keeps. |
| Filter position | `always_visible` | `AlwaysVisible` | `alwaysVisible` | Show the filter above the table. |
| Module | `asset_module` | `AssetModules` | `assetModules` | Load your JavaScript. |
| Module's lists | `components`, `pages` | `Components`, `Pages` | `components`, `pages` | Name what the JavaScript contains. |
| Stylesheet | `stylesheet` | `Stylesheet` | `stylesheet` | Load plain CSS after Halogen's. |

### Values in another table

These belong to a value that you [store in another table](#storing-a-value-in-another-table):

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Field | `CustomField::related` | `form.NewRelatedCustomField` | `CustomField::related` | Edit the value. |
| Column | `TextColumn::related`, `CustomColumn::related` | `table.NewRelatedTextColumn`, `table.NewRelatedCustomColumn` | `TextColumn::loaded`, `CustomColumn::loaded` | Show the value in a table. |
| Entry | `TextEntry::related`, `CustomEntry::related` | `entries.NewRelatedTextEntry`, `entries.NewRelatedCustomEntry` | `TextEntry::loaded`, `CustomEntry::loaded` | Show the value on the view page. |
| Load and save | `load`, `save` | `Load`, `Save` | `cast`, `load`, `save` | Read and write your table. |
| Validation | `check` | `RelatedChecker` | `check` | Refuse a value. |
| Version | `version` | `RelatedVersioner` | `version` | Decide when two values are the same. |
| Search | `SEARCHES`, `search`, `labels` | `RelatedSearcher` | `SearchesOptions` | Send options to the component. |
| Uploads | `uploads`, with `FileRules` | `Uploads`, with `form.NewFileRules` | `uploads`, with `FileRules::make` | Accept files. |
| Request | `Check`, `Save` and `Read` | `Check` and `Save` | `Check` and `Save` | Read the field, the user and the language. |
| Change | `Change::new` | `form.Change` | `Change` | Report the old and new value to the activity log. |
| File rules | `accepted_file_types`, `max_size`, `min_size`, `image` | `AcceptedFileTypes`, `MaxSize`, `MinSize`, `Image` | `acceptedFileTypes`, `maxSize`, `minSize`, `image` | Limit the type and size of the files. |
| Uploaded file | `Check::upload`, `Save::upload`, with `name` and `read` | `Check.Upload`, `Save.Upload`, with `Name` and `Open` | `Check::upload`, `Save::upload`, with `name` and `file` | Look at a file, or take it. |
| Undo | `Save::on_rollback` | `Save.OnRollback` | `Save::onRollback` | Clean up when a save fails. |
| Copy | `replicate` | `RelatedReplicator` | `replicate` | Copy the value with its record. |
| Import | `IMPORTS`, `import` | `RelatedImporter` | `ImportsValue` | Read the value from a file's cell. |
| Description | | | `schema` | Tell scripts and AI clients what the value is. |
| Problems | `problems` | `Problems` | `problems` | Stop the application if a setting is wrong. |
