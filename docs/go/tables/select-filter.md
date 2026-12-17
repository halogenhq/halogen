---
title: SelectFilter
description: Choose values or related records to narrow a table.
type: reference
related:
  - tables/filter-basics
  - tables/ternary-filter
  - forms/relationship-select
  - testing/tables
prerequisites:
  - tables
filament: SelectFilter
---

Use `table.NewSelectFilter` for values in a model column. Use `table.NewRelationshipSelectFilter` when the choice names a related record. The latter looks up options within the related resource’s scope.

## Usage

Offer product statuses and categories as independent restrictions. Several statuses match any of the chosen values.

::include[../../../go/examples/shop/docs/tables/select-filter/admin/products.go#tables/select-filter/1]{meta='title="admin/products.go"'}

**Binds to:** a field of the probe that a form's `Select` writes, and its nullable equivalent, or a pointer to a belongs-to relationship's field and a text column of its related model, named as the table holds it.

**Checked at boot:** a select filter needs its options, and a relationship filter its title among the related model's columns and a belongs-to relationship:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's products resource: its table: models.Category has no email column to show its records by
```

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Choices](#options-1) | `Options` | `...schema.SelectOption` | Sets the choices. |
| [Enum choices](#enum_options) | `EnumOptions` | Values with a `Label` method | Sets an enum's values as the choices. |
| [Choices read on the server](#options_with) | `OptionsFunc` | `func(ctx context.Context, user *U) ([]schema.SelectOption, error)` | Reads the choices for the user on each visit of the list. |
| [Empty value text](#placeholder) | `Placeholder` | `string` or an `i18n.Label` | Names the choice that keeps everything, "All" by default. |
| [Multiple choices](#multiple) | `Multiple` | Nothing | Lets the user pick several choices. |
| [Empty choice](#empty_option) | `EmptyOption` | Nothing | Adds a choice for the records without a value. |
| [Empty choice label](#empty_option_label) | `EmptyOptionLabel` | `string` or an `i18n.Label` | Names that choice, "None" by default. |
| [Search](#searchable) | `Searchable` | Nothing | Adds a search field to the choices. |
| [Default value](#default) | `Default` | A value, or a list of values | Opens the list filtered. |
| [Relationship choices](#selectfilterrelationship) | `table.NewRelationshipSelectFilter` | A relationship field and a title column | Offers the related records. |
| [Initial related choices](#preload) | `Preload` | Nothing | Loads a searchable relationship filter's first records with the page. |
| [Related choice scope](#query_with) | `QueryFunc` | `func(*model.Builder[R], *U) *model.Builder[R]` | Narrows the related records offered. |
| [Related choice labels](#option_label_with) | `OptionLabelFunc` | `func(*R) string` | Labels each related record. |

Also use the shared [filter options](filter-basics.md).

## Choices

### Choices [#options-1]

Set the choices with `form.Option(value, label)`, in display order, each value one of the column's as text. The list ignores any other value in the URL. A select filter without choices stops the boot, which asks for `Options`.

::include[../../../go/examples/shop/docs/tables/select-filter/admin/filters.go#tables/select-filter/3]{meta='title="admin/orders.go"'}

[API reference](https://pkg.go.dev/halogenhq.dev/halogen/table#SelectFilter.Options)

### Enum choices [#enum_options]

Call `EnumOptions` with an enum's values, which supply the choices in that order, each labelled by its `Label` method, as Shop's statuses are. The method returns words, or an `i18n.Label`, which each request reads in its own language.

::include[../../../go/examples/shop/docs/tables/select-filter/admin/filters.go#tables/select-filter/4]{meta='title="admin/products.go"'}

[API reference](https://pkg.go.dev/halogenhq.dev/halogen/table#SelectFilter.EnumOptions)

### Choices read on the server [#options_with]

`OptionsFunc` reads the choices on the server as each visit of the list asks, for choices that only the data knows, such as the distinct values of a plugin's table. Its function takes the request's context and the panel's user and returns `form.Option(value, label)` choices in display order, each value one of the column's as text.

The page loads the choices after the records, as it loads a relationship filter's related records, so the resource's schema, which every user with the same answer shares, holds none. A value outside them filters the list as any value of the column does, within the records that the list shows the user, so keep a record from a user with the resource's scope rather than with the choices. A record store's `Records` receives the chosen value in its `SourceQuery.Filters` as for any select filter.

A filter that also has `Options`, or a relationship, stops the boot, and so does a function over another user type than the panel's:

```text
its table's shipping_country filter's OptionsFunc takes a *Customer, but the panel's user is *User: write it over *User
```

[API reference](https://pkg.go.dev/halogenhq.dev/halogen/table#SelectFilter.OptionsFunc)

### Empty value text [#placeholder]

Name the unrestricted choice with `Placeholder`, in words or with a label of one of your [catalogs](../panels/languages.md#label-your-own-fields-from-a-catalog). The translated default is **All**.

[API reference](https://pkg.go.dev/halogenhq.dev/halogen/table#SelectFilter.Placeholder)

### Multiple choices [#multiple]

Call `Multiple` to match any selected value, encoded with repeated `filter[name][]` keys. An empty-value choice can't combine with it, and the boot refuses the combination with `a multiple select filter can't have an empty option`.

[API reference](https://pkg.go.dev/halogenhq.dev/halogen/table#SelectFilter.Multiple)

### Empty choice [#empty_option]

For a single-choice filter, `EmptyOption()` matches a missing value or relationship. Its URL value is `__empty`. Combining this choice with `Multiple` fails at boot.

::include[../../../go/examples/shop/docs/tables/select-filter/admin/filters.go#tables/select-filter/5]{meta='title="admin/categories.go"'}

[API reference](https://pkg.go.dev/halogenhq.dev/halogen/table#SelectFilter.EmptyOption)

### Empty choice label [#empty_option_label]

Set the label of the empty-value choice with `EmptyOptionLabel`. It defaults to **None**.

[API reference](https://pkg.go.dev/halogenhq.dev/halogen/table#SelectFilter.EmptyOptionLabel)

### Search [#searchable]

Call `Searchable` to search the choices. A relationship filter searches its related records on the server, and loads none with the page unless it preloads them. A control of eight or more choices offers a search too, and past 100 choices it renders the visible ones as the user moves through them.

[API reference](https://pkg.go.dev/halogenhq.dev/halogen/table#SelectFilter.Searchable)

### Default value [#default]

Set an initial option, or a list for a multiple filter. It applies while the URL sets none of the table's filters.

::include[../../../go/examples/shop/docs/tables/select-filter/admin/filters.go#tables/select-filter/6]{meta='title="admin/orders.go"'}

[API reference](https://pkg.go.dev/halogenhq.dev/halogen/table#SelectFilter.Default)

## Relationship choices [#selectfilterrelationship]

Pass a pointer to the probe's field of a belongs-to relationship and the related model's text title column. The filter offers the related records only through the related model's resource in the panel, to the users whom it lets `ViewAny`, and from its query scope, which leaves out the soft-deleted records. The page carries the first 50 records, ordered by title. A filter of more searches them on the server as the user types, and labels the chosen ones in one query. A relationship of another kind stops the boot.

[API reference](https://pkg.go.dev/halogenhq.dev/halogen/table#NewRelationshipSelectFilter)

### Initial related choices [#preload]

Call `Preload` to put the first 50 related records on the page, where a searchable relationship filter loads them as the user types.

::include[../../../go/examples/shop/docs/tables/select-filter/admin/filters.go#tables/select-filter/7]{meta='title="admin/orders.go"'}

[API reference](https://pkg.go.dev/halogenhq.dev/halogen/table#SelectFilter.Preload)

### Related choice scope [#query_with]

Narrow the related records with a function that takes their query and the panel's user. The filter's search, its first records and the labels of the chosen ones all come from the narrowed query. A key of a record that the function leaves out matches no record, so a hand-written URL can't reach past the choices, and a guest, who is offered none, matches no record either.

::include[../../../go/examples/shop/docs/tables/select-filter/admin/filters.go#tables/select-filter/8]{meta='title="admin/products.go"'}

A function over another model than the relationship's stops the boot.

[API reference](https://pkg.go.dev/halogenhq.dev/halogen/table#SelectFilter.QueryFunc)

### Related choice labels [#option_label_with]

Label each related record with a function over it, such as a customer's name and email. The search still looks in the title column, which orders the records too.

::include[../../../go/examples/shop/docs/tables/select-filter/admin/filters.go#tables/select-filter/9]{meta='title="admin/orders.go"'}

[API reference](https://pkg.go.dev/halogenhq.dev/halogen/table#SelectFilter.OptionLabelFunc)

## Testing

Pass choices in the URL, `filter[status]=draft`, and related keys the same way, `filter[category]=3`. Test that a choice the user isn't offered can't widen the resource's scope. [Test tables](../testing/tables.md) covers the response helpers.

::include[../../../go/examples/shop/docs/tables/select-filter/tests/products_test.go#tables/select-filter/10]{meta='title="tests/products_test.go"'}

## See also

- How-to: [Lay out filters](filter-layout.md)
- Reference: [Filter basics](filter-basics.md)
- Explanation: [Tables, queries and filters](index.md)
- Testing: [Test tables](../testing/tables.md)
