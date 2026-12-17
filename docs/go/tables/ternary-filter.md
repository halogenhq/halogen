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

`TernaryFilter` narrows records with yes, no or unrestricted answers.

## Usage

Ask whether an order has a shipment time, and label the answers for that workflow. `table.NewTernaryFilter` takes a pointer to a field of the model that the resource's table function receives:

::include[../../../go/examples/shop/docs/tables/ternary-filter/admin/orders.go#tables/ternary-filter/1]{meta='title="admin/orders.go"'}

**Binds to:** a `bool` or `*bool` field, which the filter compares as a boolean, and any other pointer field, whose column the filter compares as present or null.

**Checked at boot:** the field's type. A text or number column that isn't nullable has no yes or no.

<details>
<summary>Boot error</summary>

`laravel.New` returns, for Shop with a ternary filter over a product's SKU:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's products resource: its table: the sku ternary filter keeps a column whose type string is neither a bool nor nullable
```

</details>

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Empty value text](#placeholder) | `Placeholder` | `string` or an `i18n.Label` | Names the choice that keeps everything, "All" by default. |
| [Yes label](#true_label) | `TrueLabel` | `string` or an `i18n.Label` | Names the yes choice, "Yes" by default. |
| [No label](#false_label) | `FalseLabel` | `string` or an `i18n.Label` | Names the no choice, "No" by default. |
| [Default value](#default) | `Default` | `bool` | Opens the list on the yes or the no records. |
| [Query condition](#ternaryfilterquery) | `table.NewQueryTernaryFilter` | a name | Leaves the answer to a function of the list's query. |

`Label` names the filter, in words or with a label of one of your [catalogs](../panels/languages.md#label-your-own-fields-from-a-catalog), as the choices do. The setters that every filter shares are in the [table package's documentation](https://pkg.go.dev/halogenhq.dev/halogen/table).

## Choices

### Empty value text [#placeholder]

`Placeholder` names the unrestricted answer. The translated default is **All**.

[`TernaryFilter.Placeholder` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#TernaryFilter.Placeholder)

### Yes label [#true_label]

`TrueLabel` describes the yes branch in the domain's terms. The default label is **Yes**.

[`TernaryFilter.TrueLabel` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#TernaryFilter.TrueLabel)

### No label [#false_label]

`FalseLabel` describes the no branch, such as **Awaiting shipment**. The default label is **No**.

[`TernaryFilter.FalseLabel` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#TernaryFilter.FalseLabel)

### Default value [#default]

`Default(true)` or `Default(false)` applies that branch while the URL sets none of the table's filters, as when the list first opens. A `bool` or `*bool` column compares the stored value; any other nullable column compares presence.

::include[../../../go/examples/shop/docs/tables/ternary-filter/admin/products.go#tables/ternary-filter/3]{meta='title="admin/products.go"'}

[`TernaryFilter.Default` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#TernaryFilter.Default)

## Query condition [#ternaryfilterquery]

`table.NewQueryTernaryFilter` names a filter, its key in `?filter[name]=`, whose answer `QueryFunc` gives. The function receives the request's context, the list's scoped query, the user and the choice, `true` for yes and `false` for no, and returns the narrowed query. The unrestricted choice and a value that is neither leave the query as it is, without calling the function.

::include[../../../go/examples/shop/docs/tables/ternary-filter/admin/customers.go#tables/ternary-filter/4]{meta='title="admin/customers.go"'}

The panel checks the pairing when it registers. A query filter without `QueryFunc` has no answer, a column filter with one has two, and a function over another model or user than the resource's never runs:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's customers resource: its table's has_orders filter applies a query that it has none of: give it one with QueryFunc
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's customers resource: its table: a ternary filter of a column keeps its values: drop QueryFunc, or name a filter of a query with NewQueryTernaryFilter
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's customers resource: its table's has_orders filter's function narrows a *model.Builder[Order] for the user type *User, but the resource lists Customer for *User: write it over *model.Builder[Customer] and *User
```

[`NewQueryTernaryFilter` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#NewQueryTernaryFilter)

## Testing

Visit the list with the filter's value in the query string, `?filter[has_orders]=false`, and assert the records it shows and hides with [`halogentest.ReadList`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#ReadList), whose assertions name the records by route key. Test both branches and the unrestricted case, and a nullable boolean's null rows, which neither yes nor no keeps:

::include[../../../go/examples/shop/docs/tables/ternary-filter/tests/customers_test.go#tables/ternary-filter/6]{meta='title="tests/customers_test.go"'}

## See also

- Reference: [QueryFilter](query-filter.md)
- Reference: [Query strings and saved-view state](../../shared/query.md)
- Explanation: [Types, boot checks and request checks](../concepts/type-safety.md)
- Explanation: [How a panel handles a request](../concepts/request-lifecycle.md)
