---
title: QueryFilter
description: Narrow a table through a query closure of its own, behind a checkbox, a switch or a validated typed form.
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

`QueryFilter` narrows a list through a closure that receives the model's query, the panel's user and, with a form, the form's typed input.

## Usage

Give the products table a **Low stock** switch. `QueryFilter::new` names the filter `low_stock`, and `query_with` keeps the products with fewer than ten units.

::include[../../../rust/examples/shop/docs/tables-filters/src/query_filter.rs#tables/query-filter/1]{meta='title="src/admin/resources/products.rs"'}

The closure takes the query, `Builder<Product>`, and the user, `&User`, and returns the narrowed query. Annotate the query's type: the filter learns its model from the table only after the closure is written. The [API reference](https://docs.rs/halogen/latest/halogen/table/struct.QueryFilter.html#method.query_with) lists its bounds.

**Binds to:** no column. The closure decides which records the filter keeps.

**Checked at boot:** a `QueryFilter` without `query_with` would keep every record, so the panel refuses to boot.

```text
ProductResource's `low_stock` filter keeps every record: give it its query with `query_with`
```

The panel also refuses a closure whose user isn't the panel's user type, naming the filter and both types.

A guest's list runs no filter closure. While the filter is on, a guest's list shows no record.

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Query](#usage) | `query_with` | `Fn(M::Query, &U) -> M::Query`, or with a form, `Fn(M::Query, &U, &I) -> M::Query` | Narrows the query while the filter is on. |
| [Switch control](#toggle) | `toggle` | None | Displays a switch for a fixed condition. |
| [Default value](#default) | `default` | None | Starts with the condition active. |
| [Filter form](#schema) | `schema` | `FnOnce(Form<I>) -> Form<I>` | Collects typed values for the query. |
| [Filter indicators](#indicators_with) | `indicators_with` | `Fn(&I) -> Vec<Indicator>` | Describes the active inputs above the list. |

For labels and visibility, see [Filter basics](filter-basics.md).

## On or off

### Switch control [#toggle]

A filter without a form is a checkbox, whose `query_with` closure runs while `filter[low_stock]` is `1` or `true`. The list ignores any other value. `QueryFilter::toggle` draws the **Low stock** switch in place of the checkbox.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.QueryFilter.html#method.toggle)

### Default value [#default]

`QueryFilter::default` turns the filter on when the URL sets no filters. In `OrderResource` the **To ship** switch keeps the pending and processing orders until the user turns it off.

::include[../../../rust/examples/shop/docs/tables-filters/src/query_filter.rs#tables/query-filter/4]{meta='title="src/admin/resources/orders.rs" preview="Orders 10264 and 10265 under a Filters button that counts one active filter, and a To ship chip beside Reset."'}

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.QueryFilter.html#method.default)

## A form of its own

### Schema

For a price range, derive `halogen::Input`, `Serialize` and `Deserialize` on `PriceRange`. Both bounds are optional `Decimal` values. `QueryFilter::schema` builds a two-column `Form<PriceRange>` and sets a minimum of zero on each field.

::include[../../../rust/examples/shop/docs/tables-filters/src/query_filter.rs#tables/query-filter/5]{meta='title="src/admin/resources/products.rs"'}

`schema` turns the filter into one over `PriceRange`, so `query_with` comes after it and takes a third argument, the validated `&PriceRange`. The URL carries `filter[price][min]` and `filter[price][max]`, and the closure applies each supplied bound inclusively. Empty or invalid input leaves the query unchanged.

A form filter has no checkbox, so `toggle` and `default` exist only before `schema`. A `query_with` given before `schema` takes no input, and `schema` drops it.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.QueryFilter.html#method.schema)

### Filter indicators [#indicators_with]

`indicators_with` takes the same input type as the form. Each supplied price produces an `Indicator`. The **From** chip clears only `PriceRange::min` because it calls `removing` with that field. The upper chip works independently.

Use `removable()` to clear the whole filter. Without a callback, the indicator uses the filter label.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.QueryFilter.html#method.indicators_with)

## Testing

On a `ProductResource` that declares `low_stock`, send `filter_named("low_stock", true)`. This admin request should include the product with three units and exclude the one with forty.

::include[../../../rust/examples/shop/docs/tables-filters/tests/samples/query_filter.rs#tables/query-filter/6]{meta='title="tests/products.rs"'}

For the price form, send an object with `min` or `max` and check the results at each boundary. Include invalid input in your [table tests](../testing/tables.md).

## See also

- How-to: [Lay out filters](filter-layout.md)
- Reference: [Filter basics](filter-basics.md)
- Explanation: [Tables, queries and filters](index.md)
- Testing: [Test tables](../testing/tables.md)
