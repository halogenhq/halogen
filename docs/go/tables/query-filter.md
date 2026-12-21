---
title: QueryFilter
description: Narrow a table through a function of its query, with an on and off control or a validated typed form.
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

`QueryFilter` narrows a list through a function of its query, while a checkbox or a switch is on, or over the values of a form of its own.

## Usage

Give the products table a **Low stock** switch. `table.NewQueryFilter` names the filter `low_stock`, its key in `?filter[low_stock]=`, and `QueryFunc` gives the function that narrows the list's query while the filter is on. It keeps the products with fewer than ten units:

::include[../../../go/examples/shop/docs/tables/query-filter/admin/products.go#tables/query-filter/1]{meta='title="admin/products.go"'}

The function takes the request's context, the list's `*model.Builder` of the resource's model and the panel's user, and returns the narrowed query. `QueryFunc` is generic over the model and the user, so the resource checks both against its own at boot.

**Binds to:** no column. The function decides which records the filter keeps.

**Checked at boot:** a filter without `QueryFunc`, which would keep every record, and a function over another model or user than the resource's.

<details>
<summary>Boot error</summary>

`laravel.New` returns, for Shop with a low stock filter without `QueryFunc`:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's products resource: its table's low_stock filter applies a query that it has none of: give it one with QueryFunc
```

</details>

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Query](#usage) | `QueryFunc` | `func(ctx context.Context, query *model.Builder[M], user *U) *model.Builder[M]`, or with a form a last `input *I` | Narrows the query while the filter is on. |
| [Switch control](#toggle) | `Toggle` | Nothing | Shows a switch rather than a checkbox. |
| [Default value](#default) | `Default` | Nothing | Turns the filter on while the URL sets no filter. |
| [Filter form](#schema) | `table.NewFormQueryFilter[I]` | `name string, build func(i *I) *form.Form` | Asks for the filter's value with a form over the input `I`. |
| [Filter indicators](#indicators_with) | `IndicatorsFunc` | `func(ctx context.Context, input *I) []*table.Indicator` | The chips that say what a form's input keeps. |

`Label` names either filter, in words or with a catalog's label that reads in the request's locale, and `AlwaysVisible` keeps it shown. [Filter basics](filter-basics.md) covers what every filter shares.

## On or off

### Switch control [#toggle]

A `QueryFilter` draws a checkbox, and its function runs while `filter[low_stock]` is `1` or `true`. The list ignores any other value. `Toggle` draws the **Low stock** switch instead.

[`QueryFilter.Toggle` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#QueryFilter.Toggle)

### Default value [#default]

`Default` turns the filter on while the URL sets none of the table's filters, as when the list first opens. The orders' **To ship** switch keeps the pending and processing orders from the start:

::include[../../../go/examples/shop/docs/tables/query-filter/admin/orders.go#tables/query-filter/4]{meta='title="admin/orders.go"'}

[`QueryFilter.Default` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#QueryFilter.Default)

## A form of its own

### Filter form [#schema]

A price range is a form of two optional decimals. `table.NewFormQueryFilter` takes the filter's name and a function that builds its form over a probe of the input struct `PriceRange`, whose fields its fields point to, as a resource's form does over its model. Its `QueryFunc` receives the `*PriceRange` that the fields' rules validated, after the query and the user, and applies each bound that the user gave:

::include[../../../go/examples/shop/docs/tables/query-filter/price/products.go#tables/query-filter/5]{meta='title="admin/products.go"'}

The URL carries `?filter[price][min]=` and `?filter[price][max]=`. Empty input, or input that the rules refuse, leaves the list unfiltered by the price.

A form filter is neither a checkbox nor on by default, so `NewFormQueryFilter` offers neither `Toggle` nor `Default`. Its `QueryFunc` and `IndicatorsFunc` take its own input type, so a function over another input doesn't compile. Its fields collect values and nothing else, so a form action that runs on the server fails the boot, which names the filter's form and the action.

[`table.NewFormQueryFilter` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#NewFormQueryFilter)

### Filter indicators [#indicators_with]

`IndicatorsFunc` takes a function over the request's context and the filter's input, and returns the chips above the list. `table.NewIndicator(label)` makes a chip that the user can't remove on its own. `Removing(&input.Min)` lets the user clear that field alone and keeps the others, so the **From** chip clears the lower bound and the upper chip its own. `Removable` clears the whole filter. Without indicators, the filter's chip says its label.

[`FormQueryFilter.IndicatorsFunc` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#FormQueryFilter.IndicatorsFunc)

## Testing

Shop's product resource declares the same `low_stock` filter. Visit the list with the filter on, `?filter[low_stock]=1`, and assert the records that it shows and hides with `halogentest`'s [table assertions](https://pkg.go.dev/halogenhq.dev/halogen/halogentest). The admin's list keeps the lamp with three units and leaves out the lantern with forty:

::include[../../../go/examples/shop/docs/tables/query-filter/tests/products_test.go#tables/query-filter/6]{meta='title="tests/products_test.go"'}

For the price form, send `?filter[price][min]=` or `?filter[price][max]=` and check each bound, then send input that the rules refuse and check that the list is unfiltered. [Test tables](../testing/tables.md) has the assertions.

## See also

- How-to: [Lay out filters](filter-layout.md)
- Reference: [Filter basics](filter-basics.md)
- Reference: [TernaryFilter](ternary-filter.md)
- Reference: [Query strings and saved-view state](../../shared/records.md#query)
- Testing: [Test tables](../testing/tables.md)
