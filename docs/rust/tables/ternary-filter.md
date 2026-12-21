---
title: TernaryFilter
description: Filter a boolean column, a nullable column or a closure's condition with yes, no and unrestricted choices.
type: reference
related:
  - tables/filter-basics
  - tables/query-filter
  - tables/select-filter
  - testing/tables
prerequisites:
  - tables
filament: TernaryFilter
---

`TernaryFilter` offers three choices: the records for which a condition holds, those for which it doesn't, and every record.

## Usage

In `OrderResource`, `TernaryFilter::new(Order::shipped_at)` tells the shipped orders from those still waiting. Each choice gets a label that describes the orders it keeps.

::include[../../../rust/examples/shop/docs/tables-filters/src/ternary_filter.rs#tables/ternary-filter/1]{meta='title="src/admin/resources/orders.rs"'}

**Binds to:** a `bool` or `Option<bool>` column, which the filter compares with `true` or `false`, or any other `Option<T>` column, whose yes keeps the records with a value and no those with `NULL`.

**Compiles only on:** a column whose type implements `Ternary`. A required SKU is a `String`, which has neither a boolean value nor a null state.

<details>
<summary>A <code>TernaryFilter</code> on a text column</summary>

```text
error[E0277]: a ternary filter can't split a column of type `std::string::String`
  --> src/admin/resources/products.rs:18:42
   |
18 |             .filters((TernaryFilter::new(Product::sku),))
   |                       ------------------ ^^^^^^^^^^^^ this column is neither `bool` nor an `Option`
   |                       |
   |                       required by a bound introduced by this call
   |
   = help: the trait `Ternary` is not implemented for `std::string::String`
   = note: `TernaryFilter` takes a `bool` column, or an `Option<_>` column to filter on null
```

</details>

The query string carries the choice: `filter[shipped_at]=1` or `true` for yes, and `0` or `false` for no. Any other value leaves the filter blank. The label, `name` and `always_visible` work as on every filter, which [Filter basics](filter-basics.md) covers.

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Empty value text](#placeholder) | `placeholder` | `impl Into<Label>` | Names the choice that keeps every record, **All** by default. |
| [Yes label](#true_label) | `true_label` | `impl Into<Label>` | Names the yes choice, **Yes** by default. |
| [No label](#false_label) | `false_label` | `impl Into<Label>` | Names the no choice, **No** by default. |
| [Default value](#default) | `default` | `bool` | Opens the list on one answer. |
| [Query condition](#ternaryfilterquery) | `TernaryFilter::query`, then `query_with` | A name, then `Fn(M::Query, &U, bool) -> M::Query` | Decides each answer in a closure. |

A label is words or a [catalog key](../../panels/languages.md#label-your-own-fields-from-a-catalog), read in the request's locale.

## Choices

### Empty value text [#placeholder]

`TernaryFilter::placeholder` renames the choice that keeps every record. In the usage sample, **All** becomes **Shipped or not**, which keeps the orders with a shipment time and those without one.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TernaryFilter.html#method.placeholder)

### Yes label [#true_label]

`true_label` renames **Yes**. Here **Shipped** keeps the orders whose `shipped_at` holds a time.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TernaryFilter.html#method.true_label)

### No label [#false_label]

`false_label` renames **No**. Here **Not shipped yet** keeps the orders whose `shipped_at` is null.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TernaryFilter.html#method.false_label)

### Default value [#default]

`default(true)` selects yes, and `default(false)` selects no, while the query string sets none of the table's filters, as when the list first opens. Once the URL sets a filter, the URL decides. In the products' filter tuple, this filter opens the list on the products that the home page features.

::include[../../../rust/examples/shop/docs/tables-filters/src/ternary_filter.rs#tables/ternary-filter/3]

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TernaryFilter.html#method.default)

## Query condition [#ternaryfilterquery]

No column says whether a customer has ordered. `TernaryFilter::query("has_orders")` names a filter of no column, whose key is `filter[has_orders]`, and `query_with` gives its condition. The closure receives the customer resource's scoped `Builder<Customer>`, the panel's `&User` and the choice.

::include[../../../rust/examples/shop/docs/tables-filters/src/ternary_filter.rs#tables/ternary-filter/4]{meta='title="src/admin/resources/customers.rs"'}

The choice is `true` for yes and `false` for no. While the filter is blank, or the URL holds a value that is neither, the list keeps its query and doesn't call the closure.

The panel checks the pairing when it boots. A `TernaryFilter::query` without `query_with` would keep every record, and a filter of a column keeps its column's values, which a closure would leave unused:

```text
CustomerResource's `has_orders` filter keeps every record: give it its query with `query_with`
OrderResource's `shipped_at` filter is a filter of the `shipped_at` column, which keeps its values: drop its `query_with`, or name a filter of a query with `TernaryFilter::query`
```

The boot also refuses a closure whose user type isn't the panel's.

:::warning
A guest's list runs no filter closure, so a `query_with` filter that a guest turns on keeps no record for them. At rest, the filter keeps every record.
:::

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TernaryFilter.html#method.query_with)

## Testing

`filter_named("has_orders", false)` chooses **Never ordered** on the registered `CustomerResource`. The staff request should list the customer without orders and leave out the buyer.

::include[../../../rust/examples/shop/docs/tables-filters/tests/samples/ternary_filter.rs#tables/ternary-filter/6]{meta='title="tests/customers.rs"'}

A filter of a column takes `filter`, as `filter(Order::shipped_at, true)`. Test both answers and the unrestricted list. For an `Option<bool>` column, add a record whose value is `NULL`, which neither answer keeps. [Test tables](../testing/tables.md) covers the helpers.

## See also

- How-to: [Lay out filters](filter-layout.md)
- Reference: [QueryFilter](query-filter.md)
- Explanation: [Tables, queries and filters](index.md)
- Testing: [Test tables](../testing/tables.md)
