---
title: QueryFilter
description: Narrow a table through a function of its query, using a boolean control or a validated typed form.
type: reference
related:
  - tables/filter-basics
  - tables/ternary-filter
  - forms/extra-inputs
  - testing/tables
prerequisites:
  - tables
filament: Filter
---

`QueryFilter` narrows a table with a named function of the list's query.

## Usage

Use a checkbox for a fixed condition, or a typed form for values that the query needs. `table.NewQueryFilter` names the filter, its key in `?filter[name]=`, and `QueryFunc` gives the function that narrows the list's query while the filter is on:

::include[../../../go/examples/shop/docs/tables/query-filter/admin/products.go#tables/query-filter/1]{meta='title="admin/products.go"'}

**Binds to:** the function that `QueryFunc` gives, over the resource's model and the panel's user; a filter with a form takes its function with `QueryWithFunc`, over the form's input struct as well.

**Checked at boot:** a filter without its function, and a function over another model, user or input than the resource's and the form's.

<details>
<summary>Boot error</summary>

`laravel.New` returns, for Shop with a low stock filter without `QueryFunc`:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's products resource: its table's low_stock filter applies a query that it has none of: give it one with QueryFunc
```

</details>

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's products resource: its table: the price filter has a form, which is neither a toggle nor on by default
```

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Switch control](#toggle) | `Toggle` | — | Shows a switch rather than a checkbox. |
| [Default value](#default) | `Default` | — | Turns the filter on while the URL sets no filter. |
| [Filter form](#schema) | `Schema` | `func(i *I) *form.Form` | Asks for the filter's value with a form. |
| [Filter indicators](#indicators_with) | `IndicatorsFunc` | `func(input *I) []*table.Indicator` | The chips that say what a form's input keeps. |

`Label` names the filter, in words or with a catalog's label that reads in the request's locale. The setters that every filter shares are in the [table package's documentation](https://pkg.go.dev/halogenhq.dev/halogen/table).

## On or off

### Switch control [#toggle]

`Toggle` draws an on and off query filter as a switch instead of a checkbox. A filter with a form can't use this mode.

[`QueryFilter.Toggle` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#QueryFilter.Toggle)

### Default value [#default]

`Default` turns the on and off filter on while the URL sets none of the table's filters, as when the list first opens. A filter with a form can't use this option.

::include[../../../go/examples/shop/docs/tables/query-filter/admin/orders.go#tables/query-filter/4]{meta='title="admin/orders.go"'}

[`QueryFilter.Default` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#QueryFilter.Default)

## A form of its own

### Schema

`Schema` builds the filter's form over a probe of an input struct `I`, whose fields its fields point to, as a resource's form does over its model. `QueryWithFunc` then receives the input under `?filter[name][field]=`, once the fields' rules have validated it. Invalid or empty input leaves the query unchanged. A filter with a form can't combine with `Toggle` or `Default`.

::include[../../../go/examples/shop/docs/tables/query-filter/price/products.go#tables/query-filter/5]{meta='title="admin/products.go"'}

[`QueryFilter.Schema` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#QueryFilter.Schema)

### Filter indicators [#indicators_with]

`IndicatorsFunc` takes a function over the same input type and returns the chips above the list. `table.NewIndicator(label)` makes one; `Removable` lets the user clear the whole filter from it, and `Removing(&input.Field)` clears one field of the input and keeps the others. Without indicators, the filter's chip says its label.

[`QueryFilter.IndicatorsFunc` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#QueryFilter.IndicatorsFunc)

## Testing

Visit the list with the filter on, `?filter[low_stock]=1`, or with a form's fields, `?filter[price][min]=100`, and assert the records it shows and hides with `halogentest`'s [table assertions](https://pkg.go.dev/halogenhq.dev/halogen/halogentest). Check that invalid input leaves the query unchanged:

::include[../../../go/examples/shop/docs/tables/query-filter/tests/products_test.go#tables/query-filter/6]{meta='title="tests/products_test.go"'}

## See also

- Reference: [TernaryFilter](ternary-filter.md)
- Reference: [Query strings and saved-view state](../../shared/query.md)
- Explanation: [Types, boot checks and request checks](../concepts/type-safety.md)
- Explanation: [How a panel handles a request](../concepts/request-lifecycle.md)
