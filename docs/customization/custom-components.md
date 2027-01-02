---
title: Custom Components
description: Draw your own field, column, entry, filter or layout, and let Halogen validate and save its value.
---

## Introduction

When none of Halogen's fields fits your data, you may write your own control and use it like any other field. For example, you may write a stepper for counting stock, or a map for picking an address.

A custom component has two halves:

- **On the server**, you name the component and describe the data that it receives.
- **In the browser**, you write the component that draws it with React, Vue or Svelte, whichever [your panel's renderer](../getting-started/installation.md#choosing-a-renderer) uses.

Halogen shows the label, the help text and the errors, validates the value and saves it with the form.

This page starts with a field. [Columns and entries](#drawing-a-column-or-an-entry), [filters](#drawing-a-filter) and [layouts](#drawing-a-layout) work in the same way. To use the panel's own buttons and menus in your component, see [Panel Controls](panel-controls.md). To write a component that works with every renderer, see [Custom Elements](custom-elements.md).

## Creating a field

You may create the files of a field using this command:

:::rust
```shell
laravel make:halogen-component StockStepper
```

It also adds the component to your panel.
:::

:::go
```shell
laravel make:halogen-component StockStepper
```

It also [adds the component to your panel](#registering-the-component).
:::

:::php
```shell
php artisan make:halogen-component StockStepper
```

It also [adds the component to your panel](#registering-the-component).
:::

For a table column, add `--column`. For an infolist entry, add `--entry`. For a filter or a layout, you write the server half yourself.

The first component also gets a build of its own. The command writes `vite.halogen.config.ts`, adds the scripts that build your components to `package.json`, and prints an `npm install` line with the packages that you still need. Run that line, and not one of your own, since your application's Vite must keep its version.

In Vue, the build needs TypeScript 5 or 6 to read the types of your props. `@halogenhq/vue` brings it, unless your application has another version.

### Describing the field on the server

This stepper receives the number of units that one press adds:

::include[../../rust/examples/shop/src/admin/components/stock_stepper.rs#extending/custom-components/2]{meta='title="src/admin/components/stock_stepper.rs"'}

::include[../../go/examples/shop/docs/extending/custom-components/admin/stock_stepper.go#extending/custom-components/2]{meta='title="admin/stock_stepper.go"'}

::include[../../php/examples/shop/docs/app/Components/StockStepper.php#extending/custom-components/2]{meta='title="app/Admin/Components/StockStepper.php"'}

:::rust
- `COMPONENT` is the name that you register the component with.
- `Props` is the data that the component receives. Use `()` if it needs none.
- `Value` is the type of the value. The database column must have the same type, or an `Option` of it. You may use numbers, texts, booleans and dates. A type of your own must implement `FormValue`.
:::

:::go
- `StockStepper` is the name that you register the component with.
- `Props` takes the data that the component receives. Add `json` tags to its fields, so that JavaScript reads them in camelCase. If the component needs no data, leave `Props` out.
- The type of the parameter is the type of the value. For a column that may be empty, use `**int`.
:::

:::php
- `StockStepper` in `CustomField::make` is the name that you register the component with.
- `props` takes the data that the component receives. If the component needs no data, leave it out.
- The column's cast says which values the field accepts. This one is an integer, so Halogen refuses text. For a cast of your own, add a [rule](../forms/validation.md).
:::

Users can read the props in their browser, so only send what they may see.

### Adding the field to a form

Add the component to a form like any other field. You may call the [methods that all fields have](../forms/fields.md) on it, such as :rust[`label`]:go[`Label`]:php[`label`] and :rust[`required`]:go[`Required`]:php[`required`]:

::include[../../rust/examples/shop/docs/extending/src/custom_components.rs#extending/custom-components/5]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/extending/custom-components/admin/products.go#extending/custom-components/5]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/app/Components/ProductResource.php#extending/custom-components/5]{meta='title="app/Admin/ProductResource.php"'}

:::rust
Your code doesn't compile if you use the field for a column of another type, such as the SKU:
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
The `Column<Product, int>` comment tells PHPStan which columns the field may edit. It then reports an error for `$product->sku`, which is a string.
:::

### Setting a default value

You may fill in the field on the create page using the :rust[`default`]:go[`Default`]:php[`default`] method:

::include[../../rust/examples/shop/docs/extending/src/custom_components.rs#extending/custom-components/default]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/extending/custom-components/admin/stock_default.go#extending/custom-components/default]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/customization/custom-components.php#extending/custom-components/default]{meta='title="app/Admin/ProductResource.php"'}

### Sending data that depends on the user

You may choose the data for each user :rust[in a closure, using the `props_with` method. `halogen::user` returns the user who opens the form]:go[in a function, using the `PropsFunc` method. `auth.User` returns the user who opens the form]:php[in `props` itself, since Halogen builds the form on each request. The form is also built at startup, when there is no user yet]. Here one press moves more units for an admin:

::include[../../rust/examples/shop/docs/extending/src/custom_components.rs#extending/custom-components/user-props]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/extending/custom-components/admin/stock_user.go#extending/custom-components/user-props]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/customization/custom-components.php#extending/custom-components/user-props]{meta='title="app/Admin/ProductResource.php"'}

:::rust
Halogen uses the data of `new` where there is no user, such as in the panel's startup check.
:::

:::go
Halogen uses the data of `Props` where there is no user, such as in the panel's startup check.
:::

The data only changes what the browser shows. If the user must not do something, check it again on the server.

## Drawing the field [#draw]

The command also creates a JSON Schema that describes the props and the value. Keep it the same as the server half:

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

You may generate TypeScript types from the schema:

```shell
npm run types:halogen
```

Run it again after you change a schema. It writes a `.schema.d.ts` file beside each one.

Your component shows `field.value`, and calls `field.onChange` when the user changes it:

::include[../../packages/{renderer}/samples/customization/custom-components/halogen/components/stock-stepper.{ext}]{meta='title="resources/js/halogen/components/stock-stepper.{ext}"'}

`Input` is the panel's own input, so your field has the size, focus and error style of the fields around it. [Panel Controls](panel-controls.md) lists the other controls that you may use.

A field receives these props, with the same names in every framework:

| Prop | Use |
|---|---|
| `props` | The data from the server. |
| `component` | The field's own settings, such as its `name` and `label`. |
| `value` | The current value, or `null` when the field is empty. |
| `onChange` | Call it with the next value, or with `null` when the user clears the field. |
| `onBlur` | Call it when the user leaves the control. Halogen then sends a value that it held back, and checks the field if it uses [live validation](../forms/validation.md). |
| `controlId` | Use it as the `id` of the control, so that a click on the label focuses it. |
| `describedBy`, `error` | Use `describedBy` as the `aria-describedby` of the control, and mark the control as invalid when there is an `error`. A screen reader then reads the help text and the error. |
| `disabled` | Don't let the user change the value while it is `true`. |
| `options` | [Search for options](#searching-for-options), when the field offers them. |
| `upload` | [Upload a file](#uploading-files), when the field accepts files. |

In Vue, `onChange` and `onBlur` are also functions that you call, and not events that you emit.

### Reading and changing other fields [#form-context]

`useFormContext` returns the form around your component. This field for a sale price shows the discount from the `price` field. Its button also clears the date on which the sale ends:

::include[../../packages/{renderer}/samples/customization/custom-components/halogen/components/sale-price.{ext}]{meta='title="resources/js/halogen/components/sale-price.{ext}"'}

| On the form | Does |
|---|---|
| `operation` | Is `create`, `edit` or `view`. |
| `get(name)` | Reads the value of a field. |
| `set(name, value)` | Changes a field, as if the user had typed the value. |

Your component doesn't draw again when another field changes. To follow a value, read it with `useFormSelector`, as the example does with the price. In Vue, the result is a computed ref, and in Svelte you read its `current`.

`set` leaves a field alone if the user can't change it, because it is disabled, read-only or hidden, or because the form doesn't have it. The server still validates every value.

Inside a [repeater](../forms/repeater.md), the names are those of the same item. This also works in a layout, in an entry inside a form, and in a [render hook](render-hooks.md) at the start or the end of a form. Everywhere else, `useFormContext` returns `undefined`.

### Reading the panel and the user

`usePanel` returns the panel, with its `path` and `locale` among others. `useAuth` returns the logged-in user as `user`, which is `null` for a guest. In Vue, both are computed refs, and in Svelte you read their `current`. Every kind of component may use them.

### Asking the server

To send something to your application, or to read data from it, use [`requestJson`](../shared/javascript-packages.md#sending-requests) from `@halogenhq/core`. It sends the session and the CSRF token. To tell the user how it went, use [`toast`](panel-controls.md#messages-and-the-frame-of-the-page) from your panel's renderer. The page that [scans parcels](../panels/custom-pages.md#draw-a-custom-page) uses both.

### Translating the text [#give-the-component-words]

If your component has text of its own, send it in the props as :rust[a `Label`]:go[an `i18n.Label`]:php[a call to `__()`]. Once you [add the translations](../panels/languages.md), users read it in the language of the panel. Replace placeholders such as `:count` in the component.

## Registering the component

The browser finds your component by its name, which you register in this file. The command creates it for you:

::include[../../packages/{renderer}/samples/customization/custom-components/halogen-extensions.{ext}]{meta='title="resources/js/halogen-extensions.{ext}"'}

Use the same name as on the server. It can't be the name of one of Halogen's own components.

Your panel loads the built file as an asset module, which also lists the components in it. Add it using the :rust[`asset_module`]:go[`AssetModules`]:php[`assetModules`] method:

::include[../../rust/examples/shop/docs/extending/src/custom_components.rs#extending/custom-components/7]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/extending/custom-components/admin/panel.go#extending/custom-components/7]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Components/Snippets.php#extending/custom-components/7]{meta='title="app/Providers/AdminPanelProvider.php"'}

For each component that you write later, register it in the file above and add its name to this list. :rust[If a page uses a component that no module lists, or two modules list the same name, the application doesn't start.]:go[If a page uses a component that no module lists, or two modules list the same name, the application doesn't start.]:php[If a page uses a component that no module lists, or two modules list the same name, `assertPanelBoots` fails, and so does the panel while `APP_DEBUG` is on.]

### Building the JavaScript

Build the file before you :rust[start the application]:go[start the application]:php[open the panel], which checks that it exists:

```shell
npm run build:halogen
```

While you work on a component, run `npm run watch:halogen` instead. It builds the file again after each change.

The command that wrote your first component also added this build to the end of Laravel's `npm run build`, which empties `public/build`. If the `build` script does more than run Vite, the command leaves it alone and tells you what to add:

```json {title="package.json"}
"build": "node prepare.js && vite build --mode staging && npm run build:halogen"
```

Each build empties `public/build/halogen-extensions`, so don't keep other files there. When you deploy, include the whole directory with its `manifest.json`:rust[, and restart the application]:go[, and restart the application]. The panel uses this file to tell browsers when your components have changed.

If your components use Tailwind classes, also [compile a stylesheet](themes.md#compiling-your-own-stylesheet) that includes them.

### Using a library

Your component may use any npm package that runs in a browser, such as one that draws charts. Install it, and import it in your component:

```shell
npm install recharts
```

The build puts the library in the file of the component that imports it, so a page only loads it when it shows that component. A library for your framework runs on the panel's own copy of React, Vue or Svelte.

If you import CSS, or write a `<style>` block in Vue or Svelte, the build collects it in `public/build/halogen-extensions/style.css`. [Load this file](#loading-a-stylesheet) in your panel with the path `/build/halogen-extensions/style.css`.

The build needs Vite 8 or later, which Laravel's starter kits have. Two lines of `vite.halogen.config.ts` make libraries work, so keep them if you change the file:

- `esmExternalRequirePlugin` lists the packages that the panel shares. Many libraries load React or Vue with `require`, which a browser doesn't have, and the plugin turns that into an `import`. Don't list a package in `rolldownOptions.external` too, because the plugin then skips it.
- `define` replaces `process.env.NODE_ENV`, which many libraries read and a browser doesn't have either.

### Loading more than one module [#targets]

An asset module contains either components for the panel's renderer or [custom elements](custom-elements.md). :rust[Its first argument says which.]:go[Its first argument says which.] If your panel uses both, add two modules:

::include[../../rust/examples/shop/docs/extending/src/asset_modules.rs#extending/asset-modules/1]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/extending/asset-modules/admin/panel.go#extending/asset-modules/1]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Components/Snippets.php#extending/asset-modules/1]{meta='title="app/Providers/AdminPanelProvider.php"'}

List the components of [custom pages](../panels/custom-pages.md#custom-pages) with :rust[`pages`]:go[`Pages`]:php[`pages`], and all others with :rust[`components`]:go[`Components`]:php[`components`].

A plugin ships its JavaScript inside its own package. See [Building a Plugin](../plugins/build-a-plugin.md#adding-javascript-to-the-plugin).

### Loading a stylesheet

You may load plain CSS, which doesn't need Tailwind, using the :rust[`stylesheet`]:go[`Stylesheet`]:php[`stylesheet`] method. It loads after Halogen's own CSS, so your rules win:

::include[../../rust/examples/shop/docs/extending/src/asset_modules.rs#extending/asset-modules/stylesheet]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/extending/asset-modules/stylesheet/panel.go#extending/asset-modules/stylesheet]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Components/Snippets.php#extending/asset-modules/stylesheet]{meta='title="app/Providers/AdminPanelProvider.php"'}

The path is relative to `public/`. :rust[You may also load a stylesheet from another site, if you allow its address in the [content security policy](../production/security.md#csp).]:go[You may also load a stylesheet from another site, if you allow its address in the [content security policy](../production/security.md#csp).]:php[You can't load a stylesheet from another site.]

### When a component fails

If a component throws an error or its file doesn't load, the panel shows a short notice in its place, with a **Try again** button. The rest of the page keeps working, so users can still fill in and save the form.

The notice names your component. You find the error in the browser's console, and the window gets it as an `error` event. An error tracker in the browser, such as Sentry, therefore reports it by itself.

## Drawing a column or an entry

A column shows a value in a table, and an entry shows it on the View page. Here, both show how full a shelf is, using the same data:

::include[../../rust/examples/shop/src/admin/components/stock_level.rs#extending/custom-components/8]{meta='title="src/admin/components/stock_level.rs"'}

::include[../../go/examples/shop/docs/extending/custom-components/admin/stock_level.go#extending/custom-components/8]{meta='title="admin/stock_level.go"'}

::include[../../php/examples/shop/docs/app/Components/StockLevel.php#extending/custom-components/8]{meta='title="app/Admin/Components/StockLevel.php"'}

Add the column to your table. You may call the [methods that all columns have](../tables/columns.md) on it, such as those for sorting and tooltips:

::include[../../rust/examples/shop/docs/extending/src/custom_components.rs#extending/custom-components/9]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/extending/custom-components/admin/stock_table.go#extending/custom-components/9]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/app/Components/ProductResource.php#extending/custom-components/9]{meta='title="app/Admin/ProductResource.php"'}

Then add the entry to the infolist:

::include[../../rust/examples/shop/docs/extending/src/custom_components.rs#extending/custom-components/10]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/extending/custom-components/admin/stock_table.go#extending/custom-components/10]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/app/Components/ProductResource.php#extending/custom-components/10]{meta='title="app/Admin/ProductResource.php"'}

Describe the data in the column's schema, then [generate the types](#draw) again:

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

A column receives your data as `props`, with `column`, `value` and `record`:

::include[../../packages/{renderer}/samples/customization/custom-components/halogen/components/stock-level.{ext}]{meta='title="resources/js/halogen/components/stock-level.{ext}"'}

An entry receives `props`, `component` and `value`, with the type `CustomEntryProps`. In both, `value` is `null` if the database column is empty.

Your component may also show a value that no database column has, such as one made of two columns. Give :rust[`CustomColumn::computed` or `CustomEntry::computed`]:go[`table.NewComputedCustomColumn` or `entries.NewComputedCustomEntry`]:php[`CustomColumn::computed` or `CustomEntry::computed`] a name and a function that returns the value from the record. A list can't sort or search by such a column until you name database columns in :rust[`sortable_by` and `searchable_by`]:go[`SortableBy` and `SearchableBy`]:php[`sortableBy` and `searchableBy`].

:::go
Your component's data may also [depend on the user](#sending-data-that-depends-on-the-user), using the same `PropsFunc` method.
:::

## Drawing a filter

You may write a filter with a control of your own. This slider keeps the products whose stock is between two numbers:

::include[../../rust/examples/shop/docs/extending/src/custom_components.rs#extending/custom-components/11]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/extending/custom-components/admin/stock_slider.go#extending/custom-components/11]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/app/Components/Slider/StockBounds.php#extending/custom-components/11]{meta='title="app/Admin/StockBounds.php"'}

::include[../../php/examples/shop/docs/app/Components/Slider/ProductResource.php#extending/custom-components/11]{meta='title="app/Admin/ProductResource.php"'}

:rust[`query_with`]:go[`QueryFunc`]:php[`queryUsing`] receives what the user chose and narrows the query. Every custom filter needs it. :rust[`indicators_with`]:go[`IndicatorsFunc`]:php[`indicatorsUsing`] returns the labels that appear above the table while the filter is on.

By default, users open the filter with the filter button. Call :rust[`always_visible`]:go[`AlwaysVisible`]:php[`alwaysVisible`] to show it above the table instead. See [Filters](../tables/filters.md) for more.

Your component receives `props`, `filter`, `value`, `onChange` and `labelId`, with the type `CustomFilterProps`:

- Read your data from `props`.
- Call `onChange` with an object whose values are strings, such as `{ min: '10', max: '50' }`. To clear the filter, call it with `undefined`.
- Set the `aria-labelledby` attribute of the control to `labelId`.

The value is part of the page's address, where a user may change it. If the server can't read the value, Halogen ignores this filter and still applies the others.

## Drawing a layout

A layout is a frame around other fields. This one draws the prices of a product inside a shelf tag:

::include[../../rust/examples/shop/docs/extending/src/custom_components.rs#extending/custom-components/13]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/extending/custom-components/admin/shelf_tag.go#extending/custom-components/13]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/customization/custom-components.php#extending/custom-components/13]{meta='title="app/Admin/ProductResource.php"'}

:rust[Pass the fields to `schema`.]:go[Pass the fields after the name.]:php[Pass the fields to `schema`.] They keep their names and validation, as if the layout weren't there. When the layout is hidden, its fields are hidden too.

By default, a layout is as wide as the form. You may make it narrower using :rust[`column_span`]:go[`ColumnSpan`]:php[`columnSpan`], and place it using :rust[`column_start` and `column_order`]:go[`ColumnStart` and `ColumnOrder`]:php[`columnStart` and `columnOrder`]. These methods, and those that show or hide it such as :rust[`hidden_on`]:go[`HiddenOn`]:php[`hiddenOn`], work as they do for a [field](../forms/fields.md).

Your component receives your data in `props` and the fields in `slots`, with the type `CustomLayoutProps`. `slots` is a list, in the order that you wrote the fields. In React, each item is an element that you put in your markup. In Vue and Svelte, each item is a component that you draw:

::include[../../packages/{renderer}/samples/customization/custom-components/halogen/components/shelf-tag.{ext}]{meta='title="resources/js/halogen/components/shelf-tag.{ext}"'}

## Storing a value in another table

A field usually edits a column of its record. To store its value in another table, :rust[implement `RelatedValue`]:go[implement `form.RelatedValue`]:php[extend `RelatedValue`], with one method that loads the value and one that saves it. This one stores the stock at which a product must be ordered again:

::include[../../rust/examples/shop/src/admin/plugins/stock_alerts.rs#extending/build-a-plugin/reorder-points]{meta='title="src/admin/plugins/stock_alerts.rs"'}

::include[../../go/examples/shop/admin/plugins/reorder_points.go#extending/build-a-plugin/reorder-points]{meta='title="admin/plugins/reorder_points.go"'}

::include[../../php/examples/shop/app/Admin/Plugins/ReorderPoints.php#extending/build-a-plugin/reorder-points]{meta='title="app/Admin/Plugins/ReorderPoints.php"'}

Create a [migration](../plugins/build-a-plugin.md#keep-a-products-reorder-point) for the table. :php[Use the ID of the product as its key.]

:php[`cast` returns the type of the value, as in the `casts` of a model.]

:rust[`load`]:go[`Load`]:php[`load`] receives all the records of a page at once, so that you can read their values with one query. :rust[Return one value for each record, in the same order.]:go[Return one value for each record, in the same order.]:php[Return the values by the ID of their record. You may leave out a record without a value.] :rust[`save`]:go[`Save`]:php[`save`] runs in the same transaction as the record, so both are saved or neither is.

::::rust
Add the field to your form with a name, the props and the value. The name can't be that of a column or a relationship of the model:

:::warning
The type of the value must implement `Serialize`, `Deserialize` and `JsonSchema`. For a field, it must also implement `FormValue`, and be the `Value` of your component or an `Option` of it.
:::
::::

:::go
Add a field for the value to your model, with the tag `db:"-"` because it isn't a column. Then pass a pointer to it:
:::

:::php
Name the field with `input`, since no column holds its value. The name can't be that of a column or a relationship of the model:
:::

::include[../../rust/examples/shop/src/admin/resources/products.rs#extending/build-a-plugin/reorder-point-field]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/admin/products.go#extending/build-a-plugin/reorder-point-field]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/app/Admin/ProductResource.php#extending/build-a-plugin/reorder-point-field]{meta='title="app/Admin/ProductResource.php"'}

:::php
The [HTTP API](../ai-and-api/http-api.md) and AI clients also read and write the value. To tell them more about it than its cast does, return a JSON Schema from `schema`.
:::

You need a database model for this. A [resource that reads from an API](../resources/custom-data-sources.md) saves all of its values in its own store.

If users choose from a list, use a [checkbox list](../forms/checkbox-list.md#store-related-values) instead. If they type or search for short words, use a [tags input](../forms/tags-input.md#store-related-values). Neither needs JavaScript.

### Knowing who saves and what changed

The next examples edit the tags of a product. :rust[`save`]:go[`Save`]:php[`save`] returns the old and the new names for the [activity log](../resources/activity-log.md), or :rust[`None`]:go[`nil`]:php[`null`] if there is nothing to log:

::include[../../rust/examples/shop/docs/extending/src/custom_components.rs#extending/custom-components/related-save]{meta='title="src/admin/tag_slugs.rs"'}

::include[../../go/examples/shop/docs/extending/custom-components/admin/tag_slugs.go#extending/custom-components/related-save]{meta='title="admin/tag_slugs.go"'}

::include[../../php/examples/shop/docs/app/RelatedValues/TagSlugs.php#extending/custom-components/related-save]{meta='title="app/Admin/TagSlugs.php"'}

:::rust
Pass the old and the new value to `Change::new`. The last argument of `save` and `check` tells you about the request:
:::

:::go
Return the old and the new value in a `form.Change`. The last argument of `Save` and `Check` tells you about the field and the record, and the context tells you about the request:
:::

:::php
Return the old and the new value in a `Change`. The last argument of `save` and `check` tells you about the field and the record:
:::

| To read | Rust | Go | PHP |
|---|---|---|---|
| The name of the field, for an error | `field()` | `Field` | `$save->field`, `$check->field` |
| Whether the record is new | `created()` in `save`, `creates()` in `check` | `Created` in `Save`, `Creates` in `Check` | `$save->created`, `$check->creates` |
| The user | `user::<User>()`, in `load` and `search` too | `auth.User[models.User](ctx)` | `Auth::user()` |
| The language of the page | `locale()`, in `load` too | `i18n.Locale(ctx)` | `app()->getLocale()` |

:rust[`user` returns `None` if the panel's users have another type. In `load`, `search` and `labels`, it also returns `None` outside a request, such as in a job.]

### Showing the value in a table

You may show the same value in a text column or a text entry:

::include[../../rust/examples/shop/docs/extending/src/custom_components.rs#extending/custom-components/related-columns]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/extending/custom-components/admin/reorder_points.go#extending/custom-components/related-columns]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/app/RelatedValues/ReorderedProductResource.php#extending/custom-components/related-columns]{meta='title="app/Admin/ProductResource.php"'}

The column only uses :rust[`load`, but its type must implement the whole trait]:go[the `Load` method, which is the `form.RelatedLoader` interface]:php[the `load` method]. It calls it once for all rows, after the table is on the page. Users can't sort or search by this column. :rust[In a relation manager or a table widget, the column stays empty.]:go[In a relation manager or a table widget, the column stays empty.]:php[In a relation manager or a table widget, the values load with the rows.]

:rust[The entry reads its value from the form, so the form must have a field with the same name.]:go[The entry reads its value from the form, so the form must have a field with the same name.]:php[The entry calls `load` with one record.]

:::warning
The column doesn't check who may see the form's field. If only some users may, give :rust[the column]:go[the column]:php[the column and the entry] the same :rust[`visible_for`]:go[`VisibleFor`]:php[`visibleFor`].
:::

You may also draw the value with your own component:

::include[../../rust/examples/shop/docs/extending/src/custom_components.rs#extending/custom-components/related-custom-columns]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/extending/custom-components/admin/reorder_mark.go#extending/custom-components/related-custom-columns]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/app/RelatedValues/ProductResource.php#extending/custom-components/related-custom-columns]{meta='title="app/Admin/ProductResource.php"'}

:php[A custom column loads its values together with the table, in one call.]

### Validating the value

To refuse a value, :rust[implement `check`]:go[implement `form.RelatedChecker`]:php[write a `check` method that throws a `ValidationException`]:

::include[../../rust/examples/shop/docs/extending/src/custom_components.rs#extending/custom-components/related-check]{meta='title="src/admin/tag_slugs.rs"'}

::include[../../go/examples/shop/docs/extending/custom-components/admin/tag_slugs.go#extending/custom-components/related-check]{meta='title="admin/tag_slugs.go"'}

::include[../../php/examples/shop/docs/app/RelatedValues/TagSlugs.php#extending/custom-components/related-check]{meta='title="app/Admin/TagSlugs.php"'}

Halogen always calls this method before it saves the record. If the field uses [live validation](../forms/validation.md), Halogen also calls it when the user changes the value and leaves the field. The error appears under the field. For an error about one item of a list, add its position to the name of the field.

### Asking your policy

Some changes may be for a few users only, such as removing a customer's signature. :rust[Keep the ability in your type as a `RelatedAbility`, which you make with `RelatedAbility::new(ability!(OrderPolicy::clear_signature))`. In `check`, call its `allows` method with the record, and refuse the value if it returns `false`.]:go[Keep the ability in your type as a `form.RelatedAbility`, which you make by passing one from `ability.NewRecord` to `form.NewRelatedAbility`. In `Check`, call its `Allows` method with the record, and refuse the value if it returns `false`.]:php[In `check`, ask `CurrentPanel::allows('clearSignature', $record)`, and refuse the value if it returns `false`.]

Then return the ability from :rust[`abilities`]:go[`Abilities`, the method of `form.RelatedAuthorizer`]:php[`abilities`, with the class of its model]. The panel lists it with the others of the resource, and a [role](../users/authorization.md#answering-before-the-policies) can decide it.

### Noticing changes by someone else

Halogen warns users when someone else changed the value while they were editing it. By default, it compares the whole value as JSON. If two different values may mean the same, return what to compare from :rust[`version`]:go[`Version`, the method of `form.RelatedVersioner`]:php[`version`]. Here, the order of the tags doesn't matter:

::include[../../rust/examples/shop/docs/extending/src/custom_components.rs#extending/custom-components/related-version]{meta='title="src/admin/tag_slugs.rs"'}

::include[../../go/examples/shop/docs/extending/custom-components/admin/tag_slugs.go#extending/custom-components/related-version]{meta='title="admin/tag_slugs.go"'}

::include[../../php/examples/shop/docs/app/RelatedValues/TagSlugs.php#extending/custom-components/related-version]{meta='title="app/Admin/TagSlugs.php"'}

### Searching for options

If there are too many options to send at once, let the component search for them. :rust[Set `SEARCHES` to `true`, and implement `search` and `labels`:]:go[Implement `form.RelatedSearcher`:]:php[Implement the `SearchesOptions` interface:]

::include[../../rust/examples/shop/docs/extending/src/custom_components.rs#extending/custom-components/related-search]{meta='title="src/admin/tag_slugs.rs"'}

::include[../../go/examples/shop/docs/extending/custom-components/admin/tag_slugs.go#extending/custom-components/related-search]{meta='title="admin/tag_slugs.go"'}

::include[../../php/examples/shop/docs/app/RelatedValues/TagSlugs.php#extending/custom-components/related-search]{meta='title="app/Admin/TagSlugs.php"'}

In your component, `options.search(text)` returns the options that match. `options.labels(values)` returns the options of the values that are already saved, for up to 50 values at a time.

:::rust
Each option has a value and a label. Add a line of text with `description`, and an image with `image`, which takes its URL. To send anything else your component draws, such as the size of a file, use `props`, which takes a value that turns into JSON. To know who searches, call `read.user::<User>()`.
:::

:::go
Each option has a value and a label. Add a line of text in its `Description` field, and the URL of an image in its `Image` field. To send anything else your component draws, such as the size of a file, put a value that turns into JSON in `Props`.
:::

:::php
An option is a label by its value. To add a line of text or an image, return `Option::make($value, $label)` with its `description` or `image` method. To send anything else your component draws, such as the size of a file, pass an array to `props`. To leave out what the user may not see, ask `CurrentPanel::allows('view', $tag)`, which checks your policy as the panel does.
:::

Everyone who finds an option may read its props, so leave out what they shouldn't see.

### Uploading files

Your component may also accept files. Say which ones using :rust[`uploads`]:go[`Uploads`]:php[`uploads`]:

::include[../../rust/examples/shop/docs/extending/src/custom_components.rs#extending/custom-components/related-upload-field]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/extending/custom-components/admin/certificates_form.go#extending/custom-components/related-upload-field]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/app/RelatedValues/ProductResource.php#extending/custom-components/related-upload-field]{meta='title="app/Admin/ProductResource.php"'}

:rust[`accepted_file_types`]:go[`AcceptedFileTypes`]:php[`acceptedFileTypes`] takes MIME types, such as `application/pdf`, or extensions. :rust[`max_size`]:go[`MaxSize`]:php[`maxSize`] is the largest size in kilobytes of 1,024 bytes. You may also set the smallest size using :rust[`min_size`]:go[`MinSize`]:php[`minSize`], or accept only images using :rust[`image`]:go[`Image`]:php[`image`].

In your component, `upload(file, { signal, onProgress })` sends the file and returns a token. Put the token in the value. When the user saves the form, your code exchanges the token for the file:

::include[../../rust/examples/shop/docs/extending/src/custom_components.rs#extending/custom-components/related-uploads]{meta='title="src/admin/certificates.rs"'}

::include[../../go/examples/shop/docs/extending/custom-components/admin/certificates.go#extending/custom-components/related-uploads]{meta='title="admin/certificates.go"'}

::include[../../php/examples/shop/docs/app/RelatedValues/Certificates.php#extending/custom-components/related-uploads]{meta='title="app/Admin/Certificates.php"'}

Call :rust[`upload`]:go[`Upload`]:php[`upload`] in both methods:

- In :rust[`check`]:go[`Check`]:php[`check`], it only looks at the file, and returns :rust[`None`]:go[`nil`]:php[`null`] if the token isn't valid. :rust[An import has no uploaded files, so it returns `None` there too.]:go[An import has no uploaded files, so it returns `nil` there too.]
- In :rust[`save`]:go[`Save`]:php[`save`], it takes the file. Store the file somewhere else, because Halogen deletes the uploaded copy once the record is saved. If the save fails, the copy stays, and the user can save again.

:rust[`name` returns]:go[`Name` returns]:php[`name` is] the file's name on the user's device. :rust[`read` returns the contents as a stream, so a large file doesn't fill the memory.]:go[`Open` returns the contents as a stream, so a large file doesn't fill the memory. Close the stream when you are done.]:php[`file()` returns the file itself, which `putFile` stores without reading it into memory.]

If the save fails after you stored the file, the database goes back to how it was, but your file is still on the disk. Delete it in :rust[`on_rollback`]:go[`OnRollback`]:php[`onRollback`], which runs in that case. :rust[It never runs for a save without a transaction.]:go[It never runs for a save without a transaction.]

### Uploading files in an action

A component in the [modal of an action](../actions/modals.md) may upload files too. The value is a field of the action's input, and it holds the token. This action asks the customer to sign for an order, in a component that draws the signature box:

::include[../../rust/examples/shop/docs/extending/src/custom_components.rs#extending/custom-components/action-upload]{meta='title="src/admin/actions/sign_for_delivery.rs"'}

::include[../../go/examples/shop/docs/extending/custom-components/admin/sign_for_delivery.go#extending/custom-components/action-upload]{meta='title="admin/sign_for_delivery.go"'}

::include[../../php/examples/shop/docs/app/RelatedValues/SignInput.php#extending/custom-components/action-upload]{meta='title="app/Admin/Actions/SignInput.php"'}

::include[../../php/examples/shop/docs/app/RelatedValues/SignForDelivery.php#extending/custom-components/action-upload]{meta='title="app/Admin/Actions/SignForDelivery.php"'}

:rust[`Upload::take`]:go[`form.TakeUpload`]:php[`Upload::take`] returns the file, and shows an error under the field if the token isn't valid. Store the file somewhere else, because Halogen deletes the uploaded copy once the action has run. If the action fails, the copy stays, and the user can run it again.

An action can take files wherever it can have a [file upload](../actions/modals.md#uploading-files).

### Copying and importing the value

When a user [replicates a record](../actions/built-in-actions.md), the copy doesn't have the value by default. To copy it, :rust[implement `replicate`]:go[implement `form.RelatedReplicator`]:php[write a `replicate` method]:

::include[../../rust/examples/shop/docs/extending/src/custom_components.rs#extending/custom-components/related-replicate]{meta='title="src/admin/tag_slugs.rs"'}

::include[../../go/examples/shop/docs/extending/custom-components/admin/tag_slugs.go#extending/custom-components/related-replicate]{meta='title="admin/tag_slugs.go"'}

::include[../../php/examples/shop/docs/app/RelatedValues/TagSlugs.php#extending/custom-components/related-replicate]{meta='title="app/Admin/TagSlugs.php"'}

Halogen doesn't call this method if the user may not see or change the field, or if the action leaves the value out with :rust[`excluded_attributes`]:go[`ExcludedAttributes`]:php[`excludedAttributes`].

An [import](../resources/importing.md) reads the value from one cell of a file. To turn the text of the cell into a value, :rust[set `IMPORTS` to `true` and implement `import`]:go[implement `form.RelatedImporter`]:php[implement the `ImportsValue` interface]:

::include[../../rust/examples/shop/docs/extending/src/custom_components.rs#extending/custom-components/related-import]{meta='title="src/admin/tag_slugs.rs"'}

::include[../../go/examples/shop/docs/extending/custom-components/admin/tag_slugs.go#extending/custom-components/related-import]{meta='title="admin/tag_slugs.go"'}

::include[../../php/examples/shop/docs/app/RelatedValues/TagSlugs.php#extending/custom-components/related-import]{meta='title="app/Admin/TagSlugs.php"'}

In this example, :rust[`split_list`]:go[`imports.SplitList`]:php[`ListCell::split`] splits the cell at each comma. An item in quotes may contain commas, as in `"Tea, coffee", Milk`.

### Checking your settings at startup

If your type has settings that may be wrong, return a message for each problem from :rust[`problems`]:go[a method named `Problems`]:php[`problems`]. :rust[The application then doesn't start, and prints the messages:]:go[The application then doesn't start, and prints the messages:]:php[The panel then shows the messages as an error while `APP_DEBUG` is on, and `assertPanelBoots` fails:]

::include[../../rust/examples/shop/docs/extending/src/custom_components.rs#extending/custom-components/related-problems]{meta='title="src/admin/tag_slugs.rs"'}

::include[../../go/examples/shop/docs/extending/custom-components/admin/tag_slugs.go#extending/custom-components/related-problems]{meta='title="admin/tag_slugs.go"'}

::include[../../php/examples/shop/docs/app/RelatedValues/TagSlugs.php#extending/custom-components/related-problems]{meta='title="app/Admin/TagSlugs.php"'}

## Testing the component

You may test that the props match the JSON Schema, so that both halves of your component stay the same. Use :rust[`assert_custom_props`, as shown in [Testing plugins](../testing/plugins-and-apis.md).]:go[`halogentest.AssertCustomProps`, as shown in [Testing plugins](../testing/plugins-and-apis.md).]:php[`assertCustomProps` on a page that shows the component, with the component's name and the path of its schema.]

:::php
Install the package that reads the schema:

```sh
composer require opis/json-schema --dev
```
:::

## Available methods

A custom field, column or entry also has the methods of every [field](../forms/fields.md#available-methods), [column](../tables/columns.md#available-methods) or [entry](../infolists/entries.md#available-methods).

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Field | `CustomField` | `form.NewCustomField` | `CustomField::make` | Edit a value with your component. |
| Column | `CustomColumn` | `table.NewCustomColumn` | `CustomColumn::make` | Show a value in a table. |
| Entry | `CustomEntry` | `entries.NewCustomEntry` | `CustomEntry::make` | Show a value on the view page. |
| Filter | `CustomFilter` | `table.NewCustomFilter` | `CustomFilter::make` | Narrow a list with your component. |
| Layout | `CustomLayout`, with `schema` | `form.NewCustomLayout` | `CustomLayout::make`, with `schema` | Draw a frame around fields. |
| Layout's place | `column_span`, `column_span_full`, `column_start`, `column_order` | `ColumnSpan`, `ColumnSpanFull`, `ColumnStart`, `ColumnOrder` | `columnSpan`, `columnSpanFull`, `columnStart`, `columnOrder` | Set its width and position in the grid. |
| Computed value | `CustomColumn::computed`, `CustomEntry::computed` | `table.NewComputedCustomColumn`, `entries.NewComputedCustomEntry` | `CustomColumn::computed`, `CustomEntry::computed` | Show what a function returns for a record. |
| Computed column's list | `sortable_by`, `searchable_by` | `SortableBy`, `SearchableBy` | `sortableBy`, `searchableBy` | Sort and search by database columns. |
| Data | `Props`, set in `new` | `Props` | `props` | Send data to the component. |
| Data for the user | `props_with`, on a field | `PropsFunc` | `props` | Choose the data on each request. |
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
| Field | `CustomField::related` | `form.NewRelatedCustomField` | `CustomField::related` | Edit the value in your component. |
| Panel's own field | `CheckboxList::related`, `TagsInput::related` | `form.NewRelatedCheckboxList`, `form.NewRelatedTagsInput` | `CheckboxList::related`, `TagsInput::related` | Edit the value without JavaScript. |
| Column | `TextColumn::related`, `ImageColumn::related`, `CustomColumn::related` | `table.NewRelatedTextColumn`, `table.NewRelatedImageColumn`, `table.NewRelatedCustomColumn` | `TextColumn::loaded`, `ImageColumn::loaded`, `CustomColumn::loaded` | Show the value in a table. |
| Entry | `TextEntry::related`, `ImageEntry::related`, `CustomEntry::related` | `entries.NewRelatedTextEntry`, `entries.NewRelatedImageEntry`, `entries.NewRelatedCustomEntry` | `TextEntry::loaded`, `ImageEntry::loaded`, `CustomEntry::loaded` | Show the value on the View page. |
| Load and save | `load`, `save` | `Load`, `Save` | `cast`, `load`, `save` | Read and write your table. |
| Validation | `check` | `RelatedChecker` | `check` | Refuse a value. |
| Ability | `RelatedAbility`, `abilities` | `form.NewRelatedAbility`, `RelatedAuthorizer` | `CurrentPanel::allows`, `abilities` | Ask the policy about the record. |
| Version | `version` | `RelatedVersioner` | `version` | Decide when two values are the same. |
| Search | `SEARCHES`, `search`, `labels`, `RelatedOption` | `RelatedSearcher` | `SearchesOptions`, `Option` | Send options to the component, or tags to a tags input. |
| Uploads | `uploads`, with `FileRules` | `Uploads`, with `form.NewFileRules` | `uploads`, with `FileRules::make` | Accept files. |
| Request | `Check`, `Save` and `Read` | `Check` and `Save` | `Check` and `Save` | Read the field, the user and the language. |
| Change | `Change::new` | `form.Change` | `Change` | Report the old and new value to the activity log. |
| File rules | `accepted_file_types`, `max_size`, `min_size`, `image` | `AcceptedFileTypes`, `MaxSize`, `MinSize`, `Image` | `acceptedFileTypes`, `maxSize`, `minSize`, `image` | Limit the type and size of the files. |
| Uploaded file | `Check::upload`, `Save::upload`, with `name` and `read` | `Check.Upload`, `Save.Upload`, with `Name` and `Open` | `Check::upload`, `Save::upload`, with `name` and `file` | Look at a file, or take it. |
| File of an action | `Upload::take` | `form.TakeUpload` | `Upload::take` | Take a file in the handler of an action. |
| Undo | `Save::on_rollback` | `Save.OnRollback` | `Save::onRollback` | Clean up when a save fails. |
| Copy | `replicate` | `RelatedReplicator` | `replicate` | Copy the value with its record. |
| Import | `IMPORTS`, `import` | `RelatedImporter` | `ImportsValue` | Read the value from a file's cell. |
| Description | | | `schema` | Tell scripts and AI clients what the value is. |
| Problems | `problems` | `Problems` | `problems` | Report a setting that is wrong. |
