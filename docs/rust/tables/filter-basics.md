---
title: Filter basics
description: Configure shared filter labels, URL names, visibility in the filter form and default values.
type: reference
related:
  - tables
  - tables/filter-layout
  - tables/select-filter
  - testing/tables
prerequisites:
  - tables
filament: BaseFilter
---

A filter narrows a [resource list](index.md) by a stored value, a related record or a condition you write on the resource.

## Usage

Open the orders list on pending and processing orders. In `OrderResource::table`, `SelectFilter` uses `OrderStatus::options()` from `HasOptions` and starts with both statuses selected. Staff can also filter by shipment and placement date.

::include[../../../rust/examples/shop/docs/tables-filters/src/filter_basics.rs#tables/filter-basics/1]{meta='title="src/admin/resources/orders.rs" preview="Orders 10264 and 10265 under a Filters button that counts one active filter, and a Status: Pending, Processing chip beside Reset."'}

**Binds to:** the table's model. Each filter names a column, a relation or a query method on its resource.

**Compiles only on:** a table with the same model as the filter. Each column filter also checks its own value type.

### Filter declarations [#tablefilters]

`Table::filters` accepts a tuple of up to 32 mixed filters. Arrays and vectors hold filters of one type. Further calls append filters.

For example, `Customer::phone` gives a `TernaryFilter<Customer>`. Passing it to the orders table fails at compile time.

```text
error[E0277]: `TernaryFilter<Customer>` isn't a filter of a `Table<app::models::Order>`
  --> src/admin/resources/orders.rs:18:23
   |
18 |             .filters((TernaryFilter::new(Customer::phone),))
   |              -------  ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ this filter isn't bound to a column of `app::models::Order`
   |              |
   |              required by a bound introduced by this call
   |
   = note: a table's filters take its own model's columns, as in `TernaryFilter::new(Post::published)` in a `Table<Post>`
```

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Label](#label) | `label` | words or a catalog key | Names the control. |
| [Query name](#name) | `name` | `&'static str` | Sets the key inside `filter[…]`. |
| [Persistent control](#always_visible) | `always_visible` | None | Keeps the control available when inactive. |
| [Default value](#default) | `default` | the filter's value | Applies an initial restriction. |

See [Lay out filters](filter-layout.md) for placement and when changes reach the server.

## Every filter's options

### Label

The column name supplies a sentence-case label. Pass text or a catalog key to `label`. Here `DateFilter::label` shortens **Placed at** to **Placed**.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TernaryFilter.html#method.label)

### Query name [#name]

The key normally follows the column or relation. `TernaryFilter::name("shipped")` changes the key for `shipped_at` to `filter[shipped]`. `QueryFilter` takes its name in the constructor. Halogen reserves `tab`.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TernaryFilter.html#method.name)

### Persistent control [#always_visible]

`SelectFilter::always_visible` keeps the status control in the filter form. Once you mark a filter this way, other controls appear only when active or when users choose **Add filter**.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TernaryFilter.html#method.always_visible)

### Default value [#default]

When the URL sets no filters, the orders example applies its two default statuses. Removing all indicators explicitly suppresses defaults. **Reset** restores them.

A ternary default takes a boolean. A select accepts one choice or several. An on/off query filter uses `default()`. Date, trash and query builder filters have no default.

## Hidden columns take their filters

Withholding an attribute removes filters and query builder constraints that read it unless another visible column exposes it. Adding the filter key to the URL can't restore a withheld operation.

## Testing

In this [table test](../testing/tables.md), `filter` selects active products and `filter_relationship` restricts them to the chosen category. The staff user sees the active product. The assertions exclude a draft in that category and a product elsewhere.

::include[../../../rust/examples/shop/docs/tables-filters/tests/samples/filter_basics.rs#tables/filter-basics/3]{meta='title="tests/products.rs"'}

Use `filter_named` for renamed filters and custom query methods.

## See also

- How-to: [Lay out filters](filter-layout.md)
- Explanation: [Tables, queries and filters](index.md)
- Testing: [Test tables](../testing/tables.md)
