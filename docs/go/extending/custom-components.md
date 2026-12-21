---
title: Integrate custom fields, columns and entries
description: Draw a field, column, entry, filter or layout with your own component, typed in Go, and keep a field's related value in your own tables.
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

Start with the field that edits a product's `Stock`.

```shell
laravel make:halogen-component StockStepper
```

The generator writes the Go constructor with its props, the frontend component, the JSON Schema and the asset module's registration, from the frontend stubs that the panel's renderer supplies. The first component also sets up the build and its scripts.

`--column` or `--entry` writes a read-only display instead. The generated constructor takes a pointer to a field of any type, and the schema starts with a string value, so change both to match your column. Write the filter's and the layout's constructors by hand, as the sections below show.

## Type the props and the value [#type-the-props]

`StockStepper` returns a `*form.CustomField`. Its second argument to `form.NewCustomField` names the browser registration, `StockStepperProps` tells the control how many units one press adds or takes away, and the `*int` parameter is the type of the stock count that it writes.

::include[../../../go/examples/shop/docs/extending/custom-components/admin/stock_stepper.go#extending/custom-components/2]{meta='title="admin/stock_stepper.go"'}

Name your own props in camel case with `json` tags: Halogen supplies the standard field props beside them. A field's column decodes what the component submits, while a display column or entry only reads the value.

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

The panel draws a field's label, helper text and error. Words that the component shows itself, such as a button's caption, belong in its props as an [`i18n.Label`](https://pkg.go.dev/halogenhq.dev/halogen/i18n#Label) of your [catalog](../../panels/languages.md#label-your-own-fields-from-a-catalog). The panel encodes the props with `encoding/json/v2` each time it builds a request's schema, and a label encodes as its message in that request's locale, in a struct's field, behind a pointer or in a map alike. The component's schema describes it as a `string`. Props that hold no label encode once, as the panel binds the component.

A message keeps its `:name` placeholders, such as `:count of :max units`, for the component to fill from what it shows. Register the catalog with `Panel.Catalog` on each panel that shows the component: its boot check refuses a locale of the panel that lacks one of the catalog's keys. A plugin registers its own from `Register`, and needs `en` alone, as [Build a plugin](../plugins/build.md#give-the-elements-words-in-each-locale) shows.

The panel also encodes the props once as it binds the component, so props that don't encode keep it from booting, as `the stock field's props: ...`.

## Bind the field to a column

Call the constructor with a pointer to the probe's field. This products resource makes the name searchable and adds a required stepper that moves in tens.

::include[../../../go/examples/shop/docs/extending/custom-components/admin/products.go#extending/custom-components/5]{meta='title="admin/products.go"'}

The control sends its changes through `onChange`, and the resource authorizes and saves the stock with the other fields. Input that doesn't decode as an `int` fails validation with an error on `stock`.

`LiveOnBlur` sends the value when focus leaves the stepper. `Live`, `LiveDebounced` and `AfterStateUpdated` are among the other [field options](../forms/field-basics.md).

The constructor's parameter decides which columns the stepper takes, so `StockStepper(&p.SKU, StockStepperProps{Step: 10})` doesn't compile:

```text
cannot use &p.SKU (value of type *string) as *int value in argument to StockStepper
```

`SKU` is a `string`. Bind `&p.Stock`, or write a component with a string value. Columns and entries follow the same rule. To take a nullable column too, give the constructor a type parameter, `StockStepper[V int | *int](field *V, props StockStepperProps)`, and the component receives `null` for an empty value.

## Register the asset module

List each component that your entry registers, on every panel that uses it. This `Panel` function chooses React and registers one React entry for all five components.

::include[../../../go/examples/shop/docs/extending/custom-components/admin/panel.go#extending/custom-components/7]{meta='title="admin/panel.go"'}

The list matches the name that each constructor passes. The boot check verifies the renderer and the names, and a browser test checks that each loader resolves.

Run `npm run build:halogen` and deploy the entry with every chunk that it emits. Keep the [import map's dependencies](../../shared/element-contract.md#asset-module-contract) external.

## Add a column

Define both displays in `stock_level.go`: `StockLevel` returns a `table.CustomColumn` and `StockLevelEntry` an `entries.CustomEntry`. They share an `int` value and the thresholds in `levels`, so the bar warns below 10 units and looks full at 100.

::include[../../../go/examples/shop/docs/extending/custom-components/admin/stock_level.go#extending/custom-components/8]{meta='title="admin/stock_level.go"'}

Give the products resource this table. The sortable bar aligns at the end of its cell, shows the SKU below it and computes its tooltip from the product.

::include[../../../go/examples/shop/docs/extending/custom-components/admin/stock_table.go#extending/custom-components/9]{meta='title="admin/products.go"'}

`TooltipFunc` computes text for each record on the server, and `Tooltip` takes fixed text. `Description` reads a column and `DescriptionFunc` computes text, both shown in smaller, muted type. A custom column takes the [settings that every column shares](https://pkg.go.dev/halogenhq.dev/halogen/table#CustomColumn) too.

Keep search on the product name: `SearchableIndividually`, `WithoutGlobalSearch` and `WithoutSearchFolding` suit a custom column over text.

The component gets the projected record values and your props, and an empty nullable value as `null`. Send only data that the user may read, the props that the component leaves off screen included.

## Add an entry

For the View page, pass `StockInfolist` to the resource's `Infolist`. It places the stock bar after the product's name.

::include[../../../go/examples/shop/docs/extending/custom-components/admin/stock_table.go#extending/custom-components/10]{meta='title="admin/products.go"'}

List both display names in the module, so that the renderer resolves the cell and the entry apart.

## Add a filter

A [custom filter](../tables/filter-basics.md) keeps the products between two stock levels. The slider receives `StockSliderProps` with an upper limit of 100. Its value decodes as a `StockBounds` with both thumbs' positions, and `QueryFunc` keeps the products whose stock lies between them.

::include[../../../go/examples/shop/docs/extending/custom-components/admin/stock_slider.go#extending/custom-components/11]{meta='title="admin/products.go"'}

The browser sends a range such as `filter[stock][min]=10&filter[stock][max]=40`. The function takes the request's context, a `*model.Builder[models.Product]`, the user and the decoded `*StockBounds`, and counts both ends. `IndicatorsFunc` gives the user a removable indicator of the range, and without it the indicator shows the filter's label.

Input that doesn't decode, such as `filter[stock][min]=ten`, drops the stock condition and its indicator from the list. As with a [QueryFilter](../tables/query-filter.md#schema), a custom filter without `QueryFunc` would keep every record, so the panel refuses to boot:

```text
the stock filter has no query: give it one with QueryFunc
```

## Add a layout

Return a `form.CustomLayout` to frame the price and the sale price as a shelf tag, with the currency from `ShelfTagProps`. The renderer places each child in a slot, and the form keeps both values.

::include[../../../go/examples/shop/docs/extending/custom-components/admin/shelf_tag.go#extending/custom-components/13]{meta='title="admin/products.go"'}

The tag takes one grid column and hides on View, and `ColumnStart` and `ColumnOrder` place it. Its fields inherit `HiddenOn`, `VisibleWhen`, `HiddenWhen` and `VisibleFor`, and the resource skips a denied field in validation and writes. A layout holds entries in an infolist too.

## Keep a related value in your own tables

A field can keep its value in rows outside the record's own, with no column on the model, as a plugin's media collection, type of tags or reorder point does, or the abilities of a role that a checkbox list grants. [Keep a product's reorder point](../plugins/build.md#keep-a-products-reorder-point) builds one for Shop's Stock alerts plugin.

The model carries the value in a field that no column holds, tagged `db:"-"`, with a json name, as Shop's ``ReorderBelow *int `json:"reorder_below" db:"-"` `` and ``TagSlugs []string `json:"tag_slugs,omitzero" db:"-"` ``. The json name is the value's key in the form's state, the input and the record's attributes. Implement [`form.RelatedValue[M, V]`](https://pkg.go.dev/halogenhq.dev/halogen/form#RelatedValue) over the resource's model `M` and the field's type `V`, and any of the interfaces beside it:

| Method | Of | Signature and role |
|---|---|---|
| `Load` | `form.RelatedValue[M, V]` | `func(ctx context.Context, records []*M) ([]V, error)`, the value of each record, in their order |
| `Save` | `form.RelatedValue[M, V]` | `func(ctx context.Context, record *M, value V, save *form.Save) (*form.Change, error)`, which writes the value beside the record and returns its change for the activity log, nil when it didn't change |
| `Check` | `form.RelatedChecker[M, V]` | `func(ctx context.Context, record *M, value V, check *form.Check) error`, which checks the whole value beside the field's rules and the record that an edit changes, nil on create, before the save writes anything and on a precognitive request too |
| `Version` | `form.RelatedVersioner[V]` | `func(value V) any`, what of the value versions the record's edit page, which a save compares with what it reads, as it encodes to JSON. A value without it versions the whole value |
| `Search` | `form.RelatedSearcher` | `func(ctx context.Context, search string) ([]schema.SelectOption, error)`, the options whose labels match the typed text, a page at a time |
| `Labels` | `form.RelatedSearcher` | `func(ctx context.Context, keys []string) ([]schema.SelectOption, error)`, the options of the keys that the form holds outside the page that it searched |
| `Options` | `form.RelatedOptioner[M]` | `func(ctx context.Context, record *M) (schema.CheckboxListOptions, error)`, the options of a [`form.NewRelatedCheckboxList`](../forms/checkbox-list.md#checkboxlistrelated) for the record that the page shows, nil on create, to the user and in the locale of `ctx`: without a heading or under one, with those that the user can't change |
| `Problems` | The value, optionally | `func() []string`, what the value can't work with, such as a model whose key isn't an integer |
| `Replicate` | `form.RelatedReplicator[M]` | `func(ctx context.Context, source, replica *M, save *form.Save) error`, which gives the copy that a `ReplicateAction` made the source's value, in the copy's save, unless the action's `ExcludedAttributes` names the field |
| `Import` | `form.RelatedImporter[V]` | `func(ctx context.Context, cell string) (V, error)`, the value that an import's cell writes |

The context carries the request to each method: its user and its locale, which `Options` reads, and the user who saves, which `Check` and `Save` read. `form.Check` holds `Field`, the field's name, and `Creates`, whether the save creates the record. `form.Save` holds `Field` and `Created`, whether the save created the record.

An edit's `Check` gets the record that the save writes. The save opens a transaction for the related value and reads the record again there with its row locked, while a precognitive request and an import's row check the record as they first read it. A value that names its rows by their keys can be sent another record's, so `Check` refuses an item that the record doesn't hold, such as another product's photo. A `*web.InputError` from `Check` names an item by its place, such as `photos.1`, as a repeater's errors do, and a precognitive request gets the errors of the fields that it asks about alone. A checkbox list's save first refuses what its options don't allow, before `Check`.

The edit page's version covers the value, so that a save from a page that another save overtook merges in the form. A save of the value moves the record's version column or `updated_at`, and a model without either versions by a hash of the record's values, which holds what `Version` gives of the value. A value whose `Load` gives what changes on each read, such as a signed URL that expires, versions what changes with its rows alone, such as their keys and their order. Otherwise each read would give another version, and a save a few seconds later would pass for one that another save overtook.

`save.OnRollback(func(ctx context.Context))` runs once the save's transaction has rolled back, as after a later field's error, so that the value removes what it wrote outside the database, such as a file on its disk. A save without a transaction never runs it. `form.Change` holds `Old` and `New`, what the activity log shows before and after the save, in what a reader recognizes, such as tags' names rather than their keys. An error from `Save` rolls the whole save back, and a `*web.InputError` shows as the field's errors.

### Give a field, a column and an entry the value

| Constructor | Takes | Gives |
|---|---|---|
| `form.NewRelatedCustomField[M]` | A pointer to the probe's field, the component's name and the related value | A field of the component that loads, checks and saves through the value |
| `form.NewRelatedCheckboxList[M]` | A pointer to the probe's field, a list, and a related value that is a `form.RelatedOptioner[M]` | A [checkbox list](../forms/checkbox-list.md#checkboxlistrelated) of the options that `Options` gives for each record and user, which loads, checks and saves through the value |
| `table.NewRelatedTextColumn[M, V]` | The column's name and the related value, or any `table.RelatedLoader[M, V]` | A [lazy](../tables/relationship-columns.md#lazy) column that fills a page's cells with one `Load` |
| `table.NewRelatedCustomColumn[M, V]` | The column's name, the component's name and the related value, or any `table.RelatedLoader[M, V]` | A lazy column of the component, as a media collection's thumbnails, that fills a page's cells with one `Load`. `Props` sets its props. |
| `entries.NewRelatedTextEntry` | A pointer to the probe's field that the form's field takes | An entry of the value that the View page loads through the field, for a user who sees the field |
| `entries.NewRelatedCustomEntry` | A pointer to the probe's field that the form's field takes, and the component's name | An entry of the component, as a media collection's thumbnails, that shows the value that the View page loads through the field, for a user who sees the field. `Props` sets its props. |

The field's rules, visibility and conditions decide what reaches `Check` and `Save`, and a user who doesn't see the field reads no value on the form or the View page. A column loads the values itself, so give it the field's `VisibleFor`. Its cells show a placeholder until the page holds their values, and `Sortable` or `Searchable` on it fails the boot. Its type arguments are written out, since Go infers none from a value's methods. A custom column's component gets each value as [Draw a column or entry](../../shared/custom-components.md#draw-a-column-or-entry) describes.

### Offer options to search

Implement `form.RelatedSearcher` too for a value that the user picks, such as a type of tags. The field's component or custom element finds the options through `options`, core's `FieldOptions`, which the [element contract](../../shared/element-contract.md#properties) describes. Both of its calls ask the field's options route, `GET {resource}/fields/{path}/options`, where `path` is the field's path in the form:

- `options.search(text)` sends the text as `search`, and `Search` answers with a page of the options whose labels match. `Search` takes `%` and `_` as letters.
- `options.labels(values)` sends each value as `values[]`, and `Labels` answers with the options of the values that the field holds outside the page that it searched. The route reads at most 50 values and ignores the rest.

The route keeps the gates of a select's options. A user whom the field isn't shown to, or who sees it but may not change it, gets a `403`, and so does a user whom the resource's policy allows neither `ViewAny` nor `Create`.

The value may hold an item that the save creates, such as a tag, so the search's results can't bound it. `Check` refuses a key that the field doesn't keep, with a `*web.InputError` that names the item by its place, such as `tags.2`, as a repeater's errors do.

### Take files

`Uploads` on the field lets it upload files through the panel's upload route, each checked against its [`form.FileRules`](https://pkg.go.dev/halogenhq.dev/halogen/form#FileRules), as a `FileUpload`'s are: `form.NewRelatedCustomField[models.Meetup](&m.Photos, "MediaUpload", photos).Uploads(form.NewFileRules().Image().MaxSize(10240))`. The field's schema carries the rules as `upload`, and its component or custom element gets `upload`, core's `FieldUpload`. `upload(file)` sends the file and resolves to its token, which the value holds in the file's place. A save waits for the uploads on their way.

The value's code takes the file at the save:

- `check.Upload(ctx, token)` finds the file that the token names, when the user uploaded it for this field of this form, in this session, and it still waits within the field's rules, which the save checks again in case they changed since the upload. It returns nil for a token that names none, which `Check` refuses at the item's place.
- `save.Upload(ctx, token)` takes it, and refuses a token that names none with a `*web.InputError` on the field. `Upload.Name()` is the file's name on the user's device, and `Upload.Open(ctx)` opens it as a stream with its size and content type, never read into memory whole.

The panel deletes a taken upload once the save commits, and keeps it when the save rolls back, for the user to save again. `OnRollback` removes what the value wrote from it outside the database. An import, a replicate and a write of the HTTP API or the MCP server have no session, so they take no upload.

### Copy and import the value

A [`ReplicateAction`](../actions/built-in-actions.md#copy-a-record)'s copy goes without the value, unless the value implements `form.RelatedReplicator`, as tags copy their assignments and a media collection copies its files. `Replicate` runs in the copy's save, after the copy's row and its related values.

Implement `form.RelatedImporter` for a value that an [import](../resources/imports.md)'s cell can give, such as tags by their names. `Import` reads the cell, blank ones aside when the column ignores them, and the save checks and writes the value as any other. A `*web.InputError` fails the row with its messages.

### Checks at boot

`Register` refuses a field that a column holds:

```text
a related value's field of Product is a column: give it a field of its own that no column holds, tagged db:"-"
```

It refuses a field that the model's JSON leaves out with `json:"-"` too, returns each string that a `Problems` method reports, as `the reorder_below field: <problem>`, and refuses a `form.NewRelatedCheckboxList` over a value that isn't a `form.RelatedOptioner`, which gives the list no options. An [import](../resources/imports.md) can't write a value that doesn't implement `form.RelatedImporter`:

```text
its import writes reorder_below, a related value that a plugin keeps in rows of its own and reads from no file's text: leave the column out of the import
```

A field that a column holds takes no uploads, since the column would keep their tokens:

```text
the manual field takes uploads, which only a related value keeps, as the column would hold their tokens: declare it with form.NewRelatedCustomField
```

A resource over a [record store](../resources/record-stores.md) can't hold the field, since its store writes the record alone:

```text
its store writes the record alone, not the related value of its reorder_below field, which a plugin keeps in rows of its own: keep the value in the record that the store saves
```

## Check props and registration

`halogentest.AssertCustomProps(t, "StockStepper", schema, page.Prop[any]("resource"))` checks the props that each field, column or entry of a page gives the component against its schema, and `halogentest.AssertPanelBoots` boots the panel to check the module's lists. [Test server extensions](../testing/extensions.md) covers both checks, and [Frontend conformance](../../shared/write-a-renderer.md#frontend-conformance) checks the control, the filter and the layout in the browser.

## See also

- How-to: [Draw custom components](../../shared/custom-components.md)
- How-to: [Integrate custom elements](custom-elements.md)
- Reference: [Asset modules](asset-modules.md)
- Reference: [QueryFilter](../tables/query-filter.md)
- Explanation: [Types, boot checks and request checks](../concepts/type-safety.md)
