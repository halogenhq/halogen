---
title: QueryFilter
description: Narrow a table through a resource query method, using a boolean control or a validated typed form.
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

`QueryFilter` runs a named resource method to narrow a list by a condition or by values from a filter form.

## Usage

Give the products table a **Low stock** switch. `QueryFilter` names the condition `low_stock`. The matching method takes a `Builder<Product>`, a `&User` and a `&FilterValue`. It keeps products with fewer than ten units.

::include[../../../rust/examples/shop/docs/tables-filters/src/query_filter.rs#tables/query-filter/1]{meta='title="src/admin/resources/products.rs"'}

**Binds to:** a resource method marked `#[filter]` with the filter's name. A filter form supplies its own input type.

**Compiles only on:** a resource with the method named in the declaration.

<details>
<summary>A <code>QueryFilter</code> without its method</summary>

```text
error: `QueryFilter::new("low_stock")` needs a method that applies it: `#[filter("low_stock")] fn low_stock(query: Builder<Product>, user: &User, value: &FilterValue) -> Builder<Product>`, or with a form, `input: &YourInput` in this `impl`
  --> src/admin/resources/products.rs:18:40
   |
18 |             .filters([QueryFilter::new("low_stock").label("Low stock").toggle()])
   |                                        ^^^^^^^^^^^
```

</details>

A method left without a matching filter fails the boot check.

```text
ProductResource's `#[filter("low_stock")]` method applies no filter: add `QueryFilter::new("low_stock")` to `table()`
```

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Switch control](#toggle) | `toggle` | None | Displays a switch for a fixed condition. |
| [Default value](#default) | `default` | None | Starts with the condition active. |
| [Filter form](#schema) | `schema` | `FnOnce(Form<I>) -> Form<I>` | Collects typed values for the query. |
| [Filter indicators](#indicators_with) | `indicators_with` | `Fn(&I) -> Vec<Indicator>` | Describes the active inputs above the list. |

For labels and visibility, see [Filter basics](filter-basics.md).

## On or off

### Switch control [#toggle]

An on/off filter uses a checkbox by default. `QueryFilter::toggle` draws the **Low stock** switch. Use it only on a filter without a form.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.QueryFilter.html#method.toggle)

### Default value [#default]

`QueryFilter::default` turns the switch on when the URL sets no filters. In `OrderResource` the **To ship** switch calls `open`. It accepts pending and processing orders.

::include[../../../rust/examples/shop/docs/tables-filters/src/query_filter.rs#tables/query-filter/4]{meta='title="src/admin/resources/orders.rs" preview="Orders 10264 and 10265 under a Filters button that counts one active filter, and a To ship chip beside Reset."'}

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.QueryFilter.html#method.default)

## A form of its own

### Schema

For a price range, derive `halogen::Input`, `Serialize` and `Deserialize` on `PriceRange`. Both bounds are optional `Decimal` values. `QueryFilter::schema` builds a two-column `Form<PriceRange>` and sets a minimum of zero on each field.

::include[../../../rust/examples/shop/docs/tables-filters/src/query_filter.rs#tables/query-filter/5]{meta='title="src/admin/resources/products.rs"'}

The URL carries `filter[price][min]` and `filter[price][max]`. The method receives a validated `&PriceRange` and applies each supplied bound inclusively. Empty or invalid input leaves the query unchanged. A form filter can't use `toggle` or `default`.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.QueryFilter.html#method.schema)

### Filter indicators [#indicators_with]

Call `indicators_with` after `schema` with the same input type. Each supplied price produces an `Indicator`. The **From** chip clears only `PriceRange::min` because it calls `removing` with that field. The upper chip works independently.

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
