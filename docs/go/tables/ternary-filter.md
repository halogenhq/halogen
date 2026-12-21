---
title: TernaryFilter
description: Filter a bool field, a nullable field or a query function's condition with yes, no and unrestricted choices.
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

The orders' table tells the shipped orders from those still waiting. `table.NewTernaryFilter` takes a pointer to a field of the probe that the table function receives, and each choice gets a label that describes the orders it keeps.

::include[../../../go/examples/shop/docs/tables/ternary-filter/admin/orders.go#tables/ternary-filter/1]{meta='title="admin/orders.go"'}

**Binds to:** a `bool` or `*bool` field, which the filter compares with `true` or `false`, or any other pointer field, whose yes keeps the records with a value and no those with `NULL`.

**Checked at boot:** the field's type. A text or number field that isn't a pointer has neither a boolean value nor a null state.

<details>
<summary>Boot error</summary>

`laravel.New` returns, for Shop with a ternary filter over a product's SKU:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's products resource: its table: the sku ternary filter keeps a column whose type string is neither a bool nor nullable
```

</details>

The query string carries the choice: `filter[shipped_at]=1` or `true` for yes, and `0` or `false` for no. Any other value leaves the filter blank. `Label`, `Name` and `AlwaysVisible` work as on every filter, which [Filter basics](filter-basics.md) covers.

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Empty value text](#placeholder) | `Placeholder` | Words or a catalog's label | Names the choice that keeps every record, **All** by default. |
| [Yes label](#true_label) | `TrueLabel` | Words or a catalog's label | Names the yes choice, **Yes** by default. |
| [No label](#false_label) | `FalseLabel` | Words or a catalog's label | Names the no choice, **No** by default. |
| [Default value](#default) | `Default` | `bool` | Opens the list on one answer. |
| [Query condition](#ternaryfilterquery) | `table.NewQueryTernaryFilter`, then `QueryFunc` | A name, then `func(ctx context.Context, query *model.Builder[M], user *U, value bool) *model.Builder[M]` | Decides each answer in a function. |

A label is a `string` or an `i18n.Label` of one of your [catalogs](../../panels/languages.md#label-your-own-fields-from-a-catalog), read in the request's locale.

## Choices

### Empty value text [#placeholder]

`Placeholder` renames the choice that keeps every record. In the usage sample, **All** becomes **Shipped or not**, which keeps the orders with a shipment time and those without one.

[`TernaryFilter.Placeholder` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#TernaryFilter.Placeholder)

### Yes label [#true_label]

`TrueLabel` renames **Yes**. Here **Shipped** keeps the orders whose `ShippedAt` holds a time.

[`TernaryFilter.TrueLabel` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#TernaryFilter.TrueLabel)

### No label [#false_label]

`FalseLabel` renames **No**. Here **Not shipped yet** keeps the orders whose `shipped_at` is null.

[`TernaryFilter.FalseLabel` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#TernaryFilter.FalseLabel)

### Default value [#default]

`Default(true)` selects yes, and `Default(false)` selects no, while the query string sets none of the table's filters, as when the list first opens. Once the URL sets a filter, the URL decides. This filter of the products' table opens the list on the products that the home page features.

::include[../../../go/examples/shop/docs/tables/ternary-filter/admin/products.go#tables/ternary-filter/3]{meta='title="admin/products.go"'}

[`TernaryFilter.Default` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#TernaryFilter.Default)

## Query condition [#ternaryfilterquery]

No column says whether a customer has ordered. `table.NewQueryTernaryFilter("has_orders")` names a filter of no column, whose key is `filter[has_orders]`, and `QueryFunc` gives its condition. The function receives the request's context, the customer resource's scoped query, the user and the choice, and returns the narrowed query.

::include[../../../go/examples/shop/docs/tables/ternary-filter/admin/customers.go#tables/ternary-filter/4]{meta='title="admin/customers.go"'}

The choice is `true` for yes and `false` for no. While the filter is blank, or the URL holds a value that is neither, the list keeps its query and doesn't call the function.

The panel checks the pairing when it registers. A query filter without `QueryFunc` has no condition, a filter of a column with `QueryFunc` would have two, and a function over another model or user than the resource's could never run:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's customers resource: its table's has_orders filter applies a query that it has none of: give it one with QueryFunc
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's customers resource: its table: a ternary filter of a column keeps its values: drop QueryFunc, or name a filter of a query with NewQueryTernaryFilter
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's customers resource: its table's has_orders filter's function narrows a *model.Builder[Order] for the user type *User, but the resource lists Customer for *User: write it over *model.Builder[Customer] and *User
```

An empty name fails the boot too, since the name is the filter's key in the URL.

[`NewQueryTernaryFilter` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#NewQueryTernaryFilter)

## Testing

Visit the list with the choice in its query string, `?filter[has_orders]=false`, and read it with [`halogentest.ReadList`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#ReadList), whose assertions name the records by route key. The staff request should list the customer without orders and leave out the buyer.

::include[../../../go/examples/shop/docs/tables/ternary-filter/tests/customers_test.go#tables/ternary-filter/6]{meta='title="tests/customers_test.go"'}

Test both answers and the unrestricted list. For a `*bool` field, add a record whose value is `NULL`, which neither answer keeps. [Test tables](../testing/tables.md) covers the helpers.

## See also

- How-to: [Lay out filters](filter-layout.md)
- Reference: [QueryFilter](query-filter.md)
- Explanation: [Tables, queries and filters](index.md)
- Testing: [Test tables](../testing/tables.md)
