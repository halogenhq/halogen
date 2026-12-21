---
title: Integrate custom fields, columns and entries
description: Draw a field, column, entry, filter or layout with your own component, typed in Rust, and keep a field's related value in your own tables.
type: how-to
related:
  - extending/asset-modules
  - extending/custom-elements
  - extending/themes
  - panels/pages
  - testing/extensions
prerequisites:
  - concepts/schema-and-renderers
filament: Custom fields
---

Give Shop a stock stepper on the product form and a stock bar on the list and View pages. The same [schema and renderer](../concepts/schema-and-renderers.md) carry a range filter, a shelf tag around the price inputs, and a field whose value lives in tables of your own. A host declares its components as a plugin does. [Draw custom components](../../shared/custom-components.md) covers the browser code.

## Generate the component

Start with the field that edits `Product::stock`.

```shell
laravel make:halogen-component StockStepper
```

The generator writes the Rust declaration, the frontend component, the JSON Schema and the asset module's registration, from the frontend stubs that the panel's renderer supplies. The first component also sets up the build and its scripts.

`--column` or `--entry` writes a read-only display instead. Those stubs, like the field's, start with a `String` value, so change the Rust type and the schema to match your column. Write the filter's and the layout's declarations by hand, as the sections below show.

## Type the props and the value [#type-the-props]

Implement `CustomField` for `StockStepper`. `COMPONENT` names the browser registration, `StockStepperProps` tells the control how many units one press adds or takes away, and `Value` describes the stock count that it writes.

::include[../../../rust/examples/shop/src/admin/components/stock_stepper.rs#extending/custom-components/2]{meta='title="src/admin/components/stock_stepper.rs"'}

Serialize your own props in camel case: Halogen supplies the standard field props beside them. `Value` is the column's inner type, even on a nullable column. A field needs [`FormValue`](https://docs.rs/halogen/latest/halogen/form/trait.FormValue.html) to decode what the control submits, while a display column or entry only reads the value.

Describe `StockStepperProps` at the root of the schema and `StockStepperValue` under `$defs`. Both `step` and the stock value are integers.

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

Generate the TypeScript declarations after each change of the schema. `--unreachableDefinitions` includes the value's type, which the props don't reference.

```shell
npx json2ts -i 'resources/js/halogen/*.schema.json' -o resources/js/halogen --unreachableDefinitions
```

## Give the component words

The panel draws a field's label, helper text and error. Words that the component shows itself, such as a button's caption, belong in its props as a [`Label`](https://docs.rs/halogen/latest/halogen/i18n/struct.Label.html): a variant of your [`#[derive(halogen::Catalog)]`](../../panels/languages.md#label-your-own-fields-from-a-catalog) enum, or words, which read the same in every locale. The panel serializes the props each time it builds a request's schema, and a label serializes as its text in that request's locale. The component's schema describes it as a `string`.

A message keeps its `:name` placeholders, such as `:count of :max units`, for the component to fill from what it shows. Register the catalog with `Panel::catalog` on each panel that shows the component: its boot check refuses a locale of the panel that lacks one of the catalog's keys. A plugin registers its own from `register`, and needs `en` alone, as [Build a plugin](../plugins/build.md#give-the-elements-words-in-each-locale) shows.

`Props` is `Serialize + Send + Sync + 'static`, since the panel keeps the value for every request. The constructor serializes it once too, so props that don't serialize keep the panel from booting.

## Bind the field to a column

Import `StockStepper` and `StockStepperProps` from `crate::admin::components`, and bring `CustomField` into scope for its constructor. This `ProductResource` makes the name searchable and adds a required stepper that moves in tens.

::include[../../../rust/examples/shop/docs/extending/src/custom_components.rs#extending/custom-components/5]{meta='title="src/admin/resources/products.rs"'}

The control sends its changes through `onChange`, and the resource authorizes and saves the stock with the other fields. Input that doesn't decode as an `i32` fails validation with “The stock field is invalid.”

`live_on_blur` sends the value when focus leaves the stepper. `live`, `live_debounced` and `after_state_updated` are among the other [field options](../forms/field-basics.md).

An `i32` stepper binds to an `i32` column, or to an `Option<i32>` one, which allows an empty value. This `Form<Product>` tries to bind the stepper to the SKU.

::include[../../../rust/examples/shop/tests/compile_fail/extending/custom_components/bind_field_column_2.rs#extending/custom-components/6]{lang="rust,compile_fail" meta='title="src/admin/resources/products.rs"'}

`Product::sku` holds a `String`, so Rust rejects the binding. Bind `Product::stock`, or define a component with a string value. Columns and entries follow the same rule of types.

## Register the asset module

List each component that your entry registers, on every panel that uses it. This `panel` function chooses `React` and registers one React entry for all five components.

::include[../../../rust/examples/shop/docs/extending/src/custom_components.rs#extending/custom-components/7]{meta='title="src/admin/mod.rs"'}

The list matches each `COMPONENT` constant. The boot check verifies the renderer and the names, and a browser test checks that each loader resolves.

Run `npm run build:halogen` and deploy the entry with every chunk that it emits. Keep the [import map's dependencies](../../shared/asset-module-contract.md) external.

## Add a column

Define both displays in `stock_level.rs`: `StockLevel` implements `CustomColumn` and `StockLevelEntry` implements `CustomEntry`. They share an `i32` value and the `LEVELS` thresholds, so the bar warns below 10 units and looks full at 100.

::include[../../../rust/examples/shop/src/admin/components/stock_level.rs#extending/custom-components/8]{meta='title="src/admin/components/stock_level.rs"'}

This version of `ProductResource::table` imports `LEVELS` and `StockLevel` from `crate::admin::components`. The sortable bar aligns at the end of its cell, shows the SKU below it and computes its tooltip from `&Product`.

::include[../../../rust/examples/shop/docs/extending/src/custom_components.rs#extending/custom-components/9]{meta='title="src/admin/resources/products.rs"'}

`tooltip_with` computes text for each record on the server, and `tooltip` takes fixed text. `description` reads a column and `description_with` computes text, both shown in smaller, muted type.

Keep search on the product name: `searchable`, `searchable_individually`, `without_global_search` and `without_search_folding` require a text column.

The component gets the projected record values and your props, and an empty nullable value as `null`. Send only data that the user may read, the props that the component leaves off screen included.

## Add an entry

For the View page, bring `CustomEntry` into scope and import `StockLevelEntry` with `LEVELS`. The resource's `infolist` places the stock bar after the product's name.

::include[../../../rust/examples/shop/docs/extending/src/custom_components.rs#extending/custom-components/10]{meta='title="src/admin/resources/products.rs"'}

List both display names in the module, so that the renderer resolves the cell and the entry apart.

## Add a filter

A [custom filter](../../tables/filters.md) keeps the products between two stock levels. The slider receives `StockSliderProps` with an upper limit of 100. Its `Value` is a `StockBounds` input with both thumbs' positions, and `query_with` keeps the products whose stock lies between them.

::include[../../../rust/examples/shop/docs/extending/src/custom_components.rs#extending/custom-components/11]{meta='title="src/admin/resources/products.rs"'}

The browser sends a range such as `filter[stock][min]=10&filter[stock][max]=40`. The closure takes a `Builder<Product>`, the user and the decoded `&StockBounds`, and counts both ends. `indicators_with` gives the user a removable indicator of the range, and without it the indicator shows the filter's label.

Input that doesn't decode, such as `filter[stock][min]=ten`, drops the stock condition and its indicator from the list. As with a [QueryFilter](../../tables/filters.md#schema), a custom filter without `query_with` would keep every record, so the panel refuses to boot:

```text
ProductResource's `stock` filter keeps every record: give it its query with `query_with`
```

## Add a layout

Implement `CustomLayout` to frame the price and the sale price as a shelf tag, with the currency from `ShelfTagProps`. The renderer places each child in a slot, and the form keeps both values.

::include[../../../rust/examples/shop/docs/extending/src/custom_components.rs#extending/custom-components/13]{meta='title="src/admin/resources/products.rs"'}

The tag takes one grid column and hides on View, and `column_start` and `column_order` place it. Its fields inherit `hidden_on`, `visible_when`, `hidden_when` and `visible_for`, and the resource skips a denied field in validation and writes. A layout holds entries in an infolist too.

## Keep a related value in your own tables

A field can keep its value in rows outside the record's own, with no column on the model, as a plugin's media collection, type of tags or reorder point does, or the abilities of a role that a checkbox list grants. [Keep a product's reorder point](../plugins/build.md#keep-a-products-reorder-point) builds one for Shop's Stock alerts plugin.

Implement [`RelatedValue<M>`](https://docs.rs/halogen/latest/halogen/form/trait.RelatedValue.html) over the resource's model. Only `Value`, `load` and `save` have no default.

| Item | Signature | Does |
|---|---|---|
| `Value` | `Serialize + DeserializeOwned + JsonSchema` | The value's type. The form's state, the input and the record's attributes hold its JSON under the field's name, and the HTTP API and the MCP server describe it with its JSON Schema. |
| `load` | `async fn(&self, &[&M], &Read) -> laravel::Result<Vec<Self::Value>>` | Returns the value of each record, in their order. |
| `save` | `async fn(&self, &M, Self::Value, &Save<'_>) -> laravel::Result<Option<Change>>` | Writes the value beside the record, and returns its change for the activity log when it changed. |
| `check` | `async fn(&self, Option<&M>, &Self::Value, &Check<'_>) -> laravel::Result<()>` | Checks the whole value beside the record that an edit changes, `None` on create, before the save writes anything and on a precognitive request, which gets the errors of the fields that it asks about alone. Every value passes by default. |
| `version` | `fn(&self, &Self::Value) -> Value` | Says what of the value versions the record's edit page, which a save compares with what it reads. The value's JSON by default. |
| `problems` | `fn(&self) -> Vec<String>` | Says what the value can't work with, such as a model whose key isn't an integer. None by default. |
| `SEARCHES` | `bool`, `false` by default | Whether the field offers options that `search` and `labels` answer. |
| `search` | `async fn(&self, &str, &Read) -> laravel::Result<Vec<(String, String)>>` | Returns the `(key, label)` pairs whose labels match the typed text, a page at a time. |
| `labels` | `async fn(&self, &[String], &Read) -> laravel::Result<Vec<(String, String)>>` | Returns the labels of the keys that the form holds outside the page that it searched. |
| `OPTIONS` | `bool`, `false` by default | Whether the value gives the options of a [`CheckboxList::related`](../forms/checkbox-list.md#checkboxlistrelated) for each record and request, which `options` answers. |
| `options` | `async fn(&self, Option<&M>, &Offer<'_>) -> laravel::Result<RelatedOptions>` | Returns the options for the record that the page shows, `None` on create, to the user and in the locale of the `Offer`: without a heading or under one, each disabled or not. |
| `replicate` | `async fn(&self, &M, &M, &Save<'_>) -> laravel::Result<()>` | Gives the copy that a `ReplicateAction` made the source's value, in the copy's save, unless the action's `excluded_attributes` names the field. The copy goes without it by default. |
| `IMPORTS` | `bool`, `false` by default | Whether an import's column may write the value, which `import` reads. |
| `import` | `async fn(&self, &str, &Check<'_>) -> laravel::Result<Self::Value>` | Returns the value that an import's cell writes, which the save then checks and writes as any other. |

Each call takes what it needs of the request. `Read::locale` gives the locale, in which names show. `Offer` gives the field's name with `field()`, the user whom the field shows its options to with `user::<User>()`, and the locale. `Check` and `Save` give the field's name with `field()`, the user who saves with `user::<User>()`, whether the save creates the record with `creates()` or `created()`, and the locale. `Save::on_rollback(future)` runs the future once the save's transaction has rolled back, as after a later field's error, so that the value removes what it wrote outside the database, such as a file on its disk. A save without a transaction never runs it. `Change::new(old, new)` takes what the activity log shows before and after the save, in what a reader recognizes, such as tags' names rather than their keys.

An edit's `check` gets the record that the save writes. A save that checks a version or a form lock reads the record again with its row locked, and any other save, a precognitive one included, checks it as it first read it. A value that names its rows by their keys can be sent another record's, so `check` refuses an item that the record doesn't hold, such as another product's photo. A checkbox list's save first refuses what its options don't allow, before `check`.

The edit page's version covers the value, so that a save from a page that another save overtook merges in the form. The version holds what `version` gives of the value. A value whose `load` gives what changes on each read, such as a signed URL that expires, versions what changes with its rows alone, such as their keys and their order. Otherwise each read would give another version, and a save a few seconds later would pass for one that another save overtook.

### Give a field, a column and an entry the value

| Constructor | Takes | Gives |
|---|---|---|
| `CustomField::related` | The field's name, the component's props and the related value | A field of the component that loads, checks and saves through the value. `RelatedValue::Value` is the component's `Value` or an `Option` of it. |
| `CheckboxList::related` | The field's name and a related value whose `OPTIONS` is `true` | A [checkbox list](../forms/checkbox-list.md#checkboxlistrelated) of the options that `options` gives for each record and user, which loads, checks and saves through the value. `RelatedValue::Value` is a list, such as `Vec<String>`. |
| `TextColumn::related` | The column's name and the related value | A [lazy](../../tables/relationship-columns.md#lazy) column that fills a page's cells with one `load` |
| `CustomColumn::related` | The column's name, the component's props and the related value | A lazy column of the component, as a media collection's thumbnails, that fills a page's cells with one `load`. `RelatedValue::Value` is the component's `Value` or an `Option` of it. |
| `TextEntry::related::<R>` | The form field's name | An entry of the value that the View page loads through the field, for a user who sees the field |
| `CustomEntry::related::<R, _>` | The form field's name and the component's props | An entry of the component, as a media collection's thumbnails, that shows the value that the View page loads through the field, for a user who sees the field. `RelatedValue::Value` is the component's `Value` or an `Option` of it. |

The field's rules, visibility and conditions decide what reaches `check` and `save`, and the form and the View page never `load` the value for a user who doesn't see the field. A column loads the values itself, so give it the field's `visible_for`. Its cells show a placeholder until the page holds their values, and the list can't sort or search it, since a column of type `TextColumn<M, V, Loaded>` or `HostColumn<M, V, Loaded>` has no `sortable` or `searchable`. A custom column's component gets each value as [Draw a column or entry](../../shared/custom-components.md#draw-a-column-or-entry) describes.

### Offer options to search

Set `SEARCHES` to `true` for a value that the user picks, such as a type of tags. The field's component or custom element finds the options through `options`, core's `FieldOptions`, which the [element contract](../../shared/element-contract.md#properties) describes. Both of its calls ask the field's options route, `GET {resource}/fields/{path}/options`, where `path` is the field's path in the form:

- `options.search(text)` sends the text as `search`, and `search` answers with a page of the options whose labels match. `search` takes `%` and `_` as letters.
- `options.labels(values)` sends each value as `values[]`, and `labels` answers with the options of the values that the field holds outside the page that it searched. The route reads at most 50 values and ignores the rest.

The route keeps the gates of a select's options. A user whom the field isn't shown to, or who sees it but may not change it, gets a `403`, and so does a user whom the resource's policy allows neither `view_any` nor `create`.

The value may hold an item that the save creates, such as a tag, so the search's results can't bound it. `check` refuses a key that the field doesn't keep, with an [`InvalidInput`](https://laravel.com/rust/docs/0.x/validation#adding-errors-after-validation) that names the item by its place, such as `tags.2`, as a repeater's errors do.

### Take files

`HostField::uploads` lets the field upload files through the panel's upload route, each checked against its [`FileRules`](https://docs.rs/halogen/latest/halogen/form/struct.FileRules.html), as a `FileUpload`'s are: `FileRules::new().image().accepted_file_types(["image/jpeg", "image/png"]).max_size(10_240)`. The field's schema carries the rules as `upload`, and its component or custom element gets `upload`, core's `FieldUpload`. `upload(file)` sends the file and resolves to its token, which the value holds in the file's place. A save waits for the uploads on their way.

The value's code takes the file at the save:

- `Check::upload(token)` finds the file that the token names, when the user uploaded it for this field of this form, in this session, and it still waits within the field's rules, which the save checks again in case they changed since the upload. A token that names none is the field's error, which `check` adds at the item's place, such as `photos.1`.
- `Save::upload(token)` takes it. `Upload::name()` is the file's name on the user's device, and `Upload::read()` opens it as a stream, with its size and MIME type, never read into memory whole.

The panel deletes a taken upload once the save commits, and keeps it when the save rolls back, for the user to save again. `Save::on_rollback` removes what the value wrote from it outside the database. An import, a replicate and a write of the HTTP API or the MCP server have no session, so they take no upload.

### Copy and import the value

A [`ReplicateAction`](../actions/built-in-actions.md#copy-a-record)'s copy goes without the value, unless `replicate` writes it, as tags copy their assignments and a media collection copies its files. `replicate` runs in the copy's save, after the copy's row and its related values.

Set `IMPORTS` to `true` for a value that an [import](../../resources/exports.md#imports)'s cell can give, such as tags by their names, and name its field in the import with `ImportColumn::related_value("topics")`. `import` reads the cell, blank ones aside when the column ignores them, and the save checks and writes the value as any other. An `InvalidInput` that names the field fails the row with its message.

### Checks at boot

The boot refuses a field named like a column or a relation of the model:

```text
ProductResource's field `stock` keeps a related value in rows of its own under the name of a column or a relation of Product: name the field apart from them
```

It also reports each string that `problems` returns, as ``ProductResource's field `reorder_below`: <problem>``, and `CheckboxList::related` panics over a value whose `OPTIONS` is `false`, which gives the list no options. An [import](../../resources/exports.md#imports) can't write a value whose `IMPORTS` is `false`:

```text
the import writes `reorder_below`, a related value that a plugin keeps in rows of its own and reads from no file's text: leave the column out of the import
```

A field that a column holds takes no uploads, since the column would keep their tokens:

```text
ProductResource's field `manual` takes uploads, whose tokens a column would keep in the files' place: give the uploads to a field over a related value, with `CustomField::related`
```

A resource over a [record store](../../resources/record-stores.md) can't hold the field, since its store writes the record alone:

```text
ProductResource's store writes the record alone, not the related value of its `reorder_below` field, which a plugin keeps in rows of its own: keep the value in the record that the store saves
```

## Check props and registration

`assert_custom_props(&panel, "StockStepper", schema)` checks the props that each field, column or entry of the panel gives the component against its schema, and `assert_panel_boots` boots the panel to check the module's lists. [Test server extensions](../testing/extensions.md) covers both checks, and [Frontend conformance](../../shared/frontend-conformance.md) checks the control, the filter and the layout in the browser.

## See also

- How-to: [Draw custom components](../../shared/custom-components.md)
- How-to: [Integrate custom elements](custom-elements.md)
- Reference: [Asset modules](asset-modules.md)
- Reference: [QueryFilter](../../tables/filters.md#query-filter)
- Explanation: [Types, boot checks and request checks](../concepts/type-safety.md)
