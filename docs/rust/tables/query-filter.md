---
title: QueryFilter
description: Narrow a table through a query closure of its own, behind a checkbox, a switch or a validated typed form.
type: reference
related:
  - tables/filter-basics
  - tables/ternary-filter
  - forms/field-basics
  - testing/tables
prerequisites:
  - tables
filament: Filter
---

`QueryFilter` narrows a list through a closure of its query, while a checkbox or a switch is on, or over the values of a form of its own.

## Usage

Give the products table a **Low stock** switch. `QueryFilter::new` names the filter `low_stock`, its key in `?filter[low_stock]=`, and `query_with` gives the closure that narrows the list's query while the filter is on. It keeps the products with fewer than ten units:

::include[../../../rust/examples/shop/docs/tables-filters/src/query_filter.rs#tables/query-filter/1]{meta='title="src/admin/resources/products.rs"'}

The closure takes the model's query, `Builder<Product>`, and the panel's user, `&User`, and returns the narrowed query. Annotate the query's type, since the filter learns its model from the table only after the closure is written. The [API reference](https://docs.rs/halogen/latest/halogen/table/struct.QueryFilter.html#method.query_with) lists the bounds.

**Binds to:** no column. The closure decides which records the filter keeps.

**Checked at boot:** a filter without `query_with`, which would keep every record, and a closure over another user type than the panel's.

<details>
<summary>Boot error</summary>

For Shop's products with a low stock filter without `query_with`:

```text
ProductResource's `low_stock` filter keeps every record: give it its query with `query_with`
```

</details>

A guest's list runs no filter closure, so while the filter is on, a guest's list shows no record.

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Query](#usage) | `query_with` | `Fn(M::Query, &U) -> M::Query`, or with a form `Fn(M::Query, &U, &I) -> M::Query` | Narrows the query while the filter is on. |
| [Switch control](#toggle) | `toggle` | Nothing | Shows a switch rather than a checkbox. |
| [Default value](#default) | `default` | Nothing | Turns the filter on while the URL sets no filter. |
| [Filter form](#schema) | `schema` | `FnOnce(Form<I>) -> Form<I>` | Asks for the filter's value with a form over the input `I`. |
| [Filter indicators](#indicators_with) | `indicators_with` | `Fn(&I) -> Vec<Indicator>` | The chips that say what a form's input keeps. |

`label` names the filter, in words or with a catalog key that reads in the request's locale, and `always_visible` keeps it shown. [Filter basics](filter-basics.md) covers what every filter shares.

## On or off

### Switch control [#toggle]

A filter without a form draws a checkbox, and its closure runs while `filter[low_stock]` is `1` or `true`. The list ignores any other value. `QueryFilter::toggle` draws the **Low stock** switch instead.

[`toggle` on docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.QueryFilter.html#method.toggle)

### Default value [#default]

`QueryFilter::default` turns the filter on while the URL sets none of the table's filters, as when the list first opens. The orders' **To ship** switch keeps the pending and processing orders from the start:

::include[../../../rust/examples/shop/docs/tables-filters/src/query_filter.rs#tables/query-filter/4]{meta='title="src/admin/resources/orders.rs" preview="Orders 10264 and 10265 under a Filters button that counts one active filter, and a To ship chip beside Reset."'}

[`default` on docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.QueryFilter.html#method.default)

## A form of its own

### Schema

A price range is a form of two optional decimals. `PriceRange` derives `halogen::Input`, `Serialize` and `Deserialize`, and `QueryFilter::schema` builds a two-column `Form<PriceRange>` with a minimum of zero on each field. Its `query_with` comes after `schema` and takes a third argument, the `&PriceRange` that the fields' rules validated. It applies each bound that the user gave:

::include[../../../rust/examples/shop/docs/tables-filters/src/query_filter.rs#tables/query-filter/5]{meta='title="src/admin/resources/products.rs"'}

The URL carries `?filter[price][min]=` and `?filter[price][max]=`. Empty input, or input that the rules refuse, leaves the list unfiltered by the price.

A form filter is neither a checkbox nor on by default. `schema` drops the `toggle`, the `default` and a `query_with` without input given before it, and the filter over `PriceRange` offers none of them. Its `query_with` and `indicators_with` take its own input type, so a closure over another input doesn't compile.

[`schema` on docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.QueryFilter.html#method.schema)

### Filter indicators [#indicators_with]

`indicators_with` takes a closure over the filter's input and returns the chips above the list. `Indicator::new(label)` makes a chip that the user can't remove on its own. `removing(PriceRange::min)` lets the user clear that field alone and keeps the others, so the **From** chip clears the lower bound and the upper chip its own. `removable()` clears the whole filter. Without indicators, the filter's chip says its label.

[`indicators_with` on docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.QueryFilter.html#method.indicators_with)

## Testing

Shop's `ProductResource` declares the same `low_stock` filter. Turn it on with `filter_named("low_stock", true)`, and assert the records that the list shows and hides. The admin's list keeps the lamp with three units and leaves out the lantern with forty:

::include[../../../rust/examples/shop/docs/tables-filters/tests/samples/query_filter.rs#tables/query-filter/6]{meta='title="tests/products.rs"'}

For the price form, send `min` or `max` and check each bound, then send input that the rules refuse and check that the list is unfiltered. [Test tables](../testing/tables.md) has the assertions.

## See also

- How-to: [Lay out filters](filter-layout.md)
- Reference: [Filter basics](filter-basics.md)
- Reference: [TernaryFilter](ternary-filter.md)
- Explanation: [Tables, queries and filters](index.md)
- Testing: [Test tables](../testing/tables.md)
