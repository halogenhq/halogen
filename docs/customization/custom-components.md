---
title: Custom Components
description: Bind a stock stepper to a field, draw record values, filter a list and store related data in your own tables.
type: how-to
api:
  rust: halogen::custom::CustomField
  go: halogenhq.dev/halogen/form.CustomField
related:
  - extending/custom-elements
  - extending/asset-modules
  - extending/build-a-plugin
  - shared/javascript-core
---

A custom component draws a control or a value while Halogen handles the surrounding form, table or infolist.

::include[../../rust/examples/shop/src/admin/components/stock_stepper.rs#extending/custom-components/2]{meta='title="src/admin/components/stock_stepper.rs"'}

::include[../../go/examples/shop/docs/extending/custom-components/admin/stock_stepper.go#extending/custom-components/2]{meta='title="admin/stock_stepper.go"'}

## Options

| Option | Rust | Go | Does |
|---|---|---|---|
| Field | `CustomField` | `form.NewCustomField` | Binds a control to a column. |
| Field rules | `label`, `required`, `disabled_when`, `editable_for` | `Label`, `Required`, `DisabledWhen`, `EditableFor` | Names the control, requires a value or limits writes. |
| Initial value | `default` | `Default` | Starts a Create form with a value. |
| Live updates | `live`, `live_on_blur`, `live_debounced`, `after_state_updated` | `Live`, `LiveOnBlur`, `LiveDebounced`, `AfterStateUpdated` | Updates on input, blur or a delay. |
| Displays | `CustomColumn`, `CustomEntry` | `table.NewCustomColumn`, `entries.NewCustomEntry` | Reads a cell or an infolist value. |
| Cell details | `tooltip`, `tooltip_with`, `description`, `description_with` | `Tooltip`, `TooltipFunc`, `Description`, `DescriptionFunc` | Adds a tooltip or description, optionally per record. |
| Grid position | `column_start`, `column_order` | `ColumnStart`, `ColumnOrder` | Places a layout in its grid. |
| Visibility | `hidden_when`, `visible_when`, `visible_for` | `HiddenWhen`, `VisibleWhen`, `VisibleFor` | Applies a condition or ability to the group and its children. |
| Ordering | `sortable`, `alignment` | `Sortable`, `Alignment` | Allows sorting or aligns the cell. |
| Text search | `searchable`, `searchable_individually`, `without_global_search`, `without_search_folding` | `Searchable`, `SearchableIndividually`, `WithoutGlobalSearch`, `WithoutSearchFolding` | Controls column search, global search and folding. |
| Filter | `CustomFilter`, `query_with`, `indicators_with`, `always_visible` | `table.NewCustomFilter`, `QueryFunc`, `IndicatorsFunc`, `AlwaysVisible` | Narrows the list, supplies indicators or keeps the control visible. |
| Layout | `CustomLayout`, `schema`, `column_span`, `hidden_on` | `form.NewCustomLayout`, `ColumnSpan`, `HiddenOn` | Groups children, sets width or hides the group by operation. |

## Bind the field to a column [#type-the-props]

Run `laravel make:halogen-component StockStepper`. Use `--column` or `--entry` for a display. :rust[`COMPONENT` names the loader. `Props` must serialize and the field's `Value` must implement `FormValue`.]:go[`Props` supplies the JSON object. Use `json` tags for camelCase names.]

::include[../../rust/examples/shop/docs/extending/src/custom_components.rs#extending/custom-components/5]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/extending/custom-components/admin/products.go#extending/custom-components/5]{meta='title="admin/products.go"'}

:::rust
The column must hold `Value` or `Option<Value>`. Binding this stepper to the SKU fails at compile time.
:::

::include[../../rust/examples/shop/tests/compile_fail/extending/custom_components/bind_field_column_2.rs#extending/custom-components/6]{lang="rust,compile_fail" meta='title="src/admin/resources/products.rs"'}

:::go
The constructor's `*int` parameter rejects the SKU's `*string`. For a nullable integer field, accept `**int`.
:::

## Give the component words

Register a [catalog](../panels/languages.md) with :rust[`Panel::catalog`]:go[`Panel.Catalog`]. Pass :rust[`Label`]:go[`i18n.Label`] values in the props for captions. Fill placeholders such as `:count` in the component.

## Draw the component [#draw]

Describe the serialized props and value in the generated schema. Include unreferenced definitions when generating TypeScript.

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

```shell
npx json2ts -i 'resources/js/halogen/*.schema.json' -o resources/js/halogen --unreachableDefinitions
```

The panel supplies the label and error. Forward their identifiers to the input. Send changes to form state, including `null` when the user clears the field.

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

List only `StockStepper` at first. Add names as you implement them. Register each default export once. Match the name in the [asset module](asset-modules.md) and run `npm run build:halogen`.

```ts {title="resources/js/halogen-extensions.ts"}
import { registerHalogenComponent } from '@halogenhq/core/registry';

registerHalogenComponent('StockStepper', () => import('./halogen/components/stock-stepper'));
```

::include[../../rust/examples/shop/docs/extending/src/custom_components.rs#extending/custom-components/7]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/extending/custom-components/admin/panel.go#extending/custom-components/7]{meta='title="admin/panel.go"'}

## Draw a column or entry

Share the threshold between the list and View page. Read `value` from `CustomColumnProps` or `CustomEntryProps`. Either can receive `null`. Read the thresholds from `column.props` or `component.props`. The column also receives the projected `record`.

::include[../../rust/examples/shop/src/admin/components/stock_level.rs#extending/custom-components/8]{meta='title="src/admin/components/stock_level.rs"'}

::include[../../go/examples/shop/docs/extending/custom-components/admin/stock_level.go#extending/custom-components/8]{meta='title="admin/stock_level.go"'}

::include[../../rust/examples/shop/docs/extending/src/custom_components.rs#extending/custom-components/9]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/extending/custom-components/admin/stock_table.go#extending/custom-components/9]{meta='title="admin/products.go"'}

::include[../../rust/examples/shop/docs/extending/src/custom_components.rs#extending/custom-components/10]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/extending/custom-components/admin/stock_table.go#extending/custom-components/10]{meta='title="admin/products.go"'}

## Add a filter

Give the control `aria-labelledby={labelId}`. Call `onChange` with string bounds or `undefined` to clear both. The server drops input it can't decode.

::include[../../rust/examples/shop/docs/extending/src/custom_components.rs#extending/custom-components/11]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/extending/custom-components/admin/stock_slider.go#extending/custom-components/11]{meta='title="admin/products.go"'}

## Add a layout

Render `CustomLayoutProps.slots` in order. Write layout and filter declarations by hand. Each child keeps its own field name.

::include[../../rust/examples/shop/docs/extending/src/custom_components.rs#extending/custom-components/13]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/extending/custom-components/admin/shelf_tag.go#extending/custom-components/13]{meta='title="admin/products.go"'}

## Keep a related value in your own tables

Use :rust[`RelatedValue`]:go[`form.RelatedValue`] for [reorder points](build-a-plugin.md#keep-a-products-reorder-point). Return one value per record in order. Save inside the record's transaction and return any activity log change. A record store writes only the record.

:::rust
A related value must serialize, deserialize and implement `JsonSchema`. `check` also runs during Precognition. `version` defaults to the value's JSON.
:::

:::go
Implement `RelatedChecker` for validation, including Precognition, and `RelatedVersioner` to customize stale edit checks. A lazy column needs only `RelatedLoader`.
:::

### Give a field, a column and an entry the value

| Option | Rust | Go | Does |
|---|---|---|---|
| Storage | `load`, `save`, `check`, `version`, `problems` | `Load`, `Save`, `Check`, `Version`, `Problems` | Reads, writes, validates, detects stale edits or reports boot errors. |
| Field | `CustomField::related` | `NewRelatedCustomField` | Uses :rust[a name distinct from columns and relations]:go[a probe field tagged `db:"-"`]. |
| Choices | `CheckboxList::related`, `OPTIONS`, `options` | `NewRelatedCheckboxList`, `RelatedOptioner.Options` | Offers record-specific choices. |
| Lazy cells | `TextColumn::related`, `CustomColumn::related` | `NewRelatedTextColumn`, `NewRelatedCustomColumn` | Loads a page together. |
| Entries | `TextEntry::related`, `CustomEntry::related` | `NewRelatedTextEntry`, `NewRelatedCustomEntry` | Reads the form field's value. |

### Offer options to search

Implement :rust[`search` and `labels` with `SEARCHES` enabled]:go[`form.RelatedSearcher` with `Search` and `Labels`]. Use `options.search(text)` for matches and `options.labels(values)` for up to 50 saved keys.

### Take files

Set :rust[`uploads` with `FileRules` (`image`, `accepted_file_types`, `min_size`, `max_size`)]:go[`Uploads` with `form.NewFileRules` (`Image`, `AcceptedFileTypes`, `MinSize`, `MaxSize`)] on a related field. Sizes use kilobytes. Store the token from `upload(file, { signal, onProgress })` in the submitted value. Inspect it with :rust[`Check::upload`]:go[`Check.Upload`] and claim it with :rust[`Save::upload`]:go[`Save.Upload`]. Read the filename and contents with :rust[`name` and `read`]:go[`Name` and `Open`]. Use :rust[`on_rollback`]:go[`OnRollback`] to undo external writes.

### Copy and import the value

Implement :rust[`replicate`]:go[`RelatedReplicator.Replicate`] to copy the value unless :rust[`excluded_attributes`]:go[`ExcludedAttributes`] omits the field. To read import cells, :rust[enable `IMPORTS` and implement `import`]:go[implement `RelatedImporter.Import`].
