---
title: TernaryFilter
description: Filter boolean values, nullable columns or query conditions with yes, no and unrestricted choices.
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

`TernaryFilter` lets users choose yes, no or either for a boolean, a nullable value or a condition on related records.

## Usage

In `OrderResource`, use `Order::shipped_at` to tell whether an order has shipped. Give each choice a label that describes the orders it keeps.

::include[../../../rust/examples/shop/docs/tables-filters/src/ternary_filter.rs#tables/ternary-filter/1]{meta='title="src/admin/resources/orders.rs"'}

**Binds to:** `bool` and `Option<bool>` compare the stored boolean. Other `Option<T>` columns test whether a value exists.

**Compiles only on:** a column that satisfies `Ternary`. A required SKU has neither a boolean value nor a null state.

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

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Empty value text](#placeholder) | `placeholder` | `impl Into<String>` | Names the unrestricted choice. |
| [Yes label](#true_label) | `true_label` | `impl Into<String>` | Names the positive answer. |
| [No label](#false_label) | `false_label` | `impl Into<String>` | Names the negative answer. |
| [Default value](#default) | `default` | `bool` | Selects an initial answer. |
| [Query condition](#ternaryfilterquery) | `TernaryFilter::query` | a name | Calls a resource method for each answer. |

See [Filter basics](filter-basics.md) for query names and visibility.

## Choices

### Empty value text [#placeholder]

`TernaryFilter::placeholder` changes **All** to **Shipped or not**. Both orders with a shipment time and orders without one can match.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TernaryFilter.html#method.placeholder)

### Yes label [#true_label]

`true_label` changes **Yes** to **Shipped** for orders with a shipment time.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TernaryFilter.html#method.true_label)

### No label [#false_label]

`false_label` changes **No** to **Not shipped yet** for orders whose shipment time is null.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TernaryFilter.html#method.false_label)

### Default value [#default]

Use `TernaryFilter::default` with a boolean when the URL sets no table filters. In the products filter tuple, `true` starts the list on products featured on the home page.

::include[../../../rust/examples/shop/docs/tables-filters/src/ternary_filter.rs#tables/ternary-filter/3]

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TernaryFilter.html#method.default)

## Query condition [#ternaryfilterquery]

For a question that spans records, pair `TernaryFilter::query("has_orders")` with `#[ternary("has_orders")]`. The customer resource receives the scoped `Builder<Customer>`, a `&User` and an `Option<bool>`.

::include[../../../rust/examples/shop/docs/tables-filters/src/ternary_filter.rs#tables/ternary-filter/4]{meta='title="src/admin/resources/customers.rs"'}

`Some(true)` requires at least one order. `Some(false)` requires none. For an unrestricted or invalid choice, `None` returns the original query. Boot checks both sides of the pairing.

```text
CustomerResource can't apply `TernaryFilter::query("has_orders")`: add a `#[ternary("has_orders")]` method
CustomerResource's `#[ternary("has_orders")]` method applies nothing: add `TernaryFilter::query("has_orders")` to `table()`
```

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TernaryFilter.html#method.query)

## Testing

With `has_orders` on the registered `CustomerResource`, use `filter_named` for **Never ordered**. This staff request should include the customer without orders and exclude the buyer.

::include[../../../rust/examples/shop/docs/tables-filters/tests/samples/ternary_filter.rs#tables/ternary-filter/6]{meta='title="tests/customers.rs"'}

Use `filter` for column questions. Check both answers and the unrestricted list, including a null value for an optional boolean. [Test tables](../testing/tables.md) covers the helpers.

## See also

- How-to: [Lay out filters](filter-layout.md)
- Reference: [Filter basics](filter-basics.md)
- Explanation: [Tables, queries and filters](index.md)
- Testing: [Test tables](../testing/tables.md)
