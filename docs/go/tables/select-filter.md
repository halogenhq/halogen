---
title: SelectFilter
description: Choose values, related records, or choices that a query of your own keeps, to narrow a table.
type: reference
related:
  - tables/filter-basics
  - tables/ternary-filter
  - tables/query-filter
  - forms/relationship-select
  - testing/tables
prerequisites:
  - tables
filament: SelectFilter
---

`table.NewSelectFilter` narrows a list to the records whose column holds the chosen value. `table.NewRelationshipSelectFilter` offers the records of a related resource and matches their keys. When no column holds the choice, `table.NewQuerySelectFilter` keeps the records that your own query keeps for it.

## Usage

Offer the product statuses and the categories as two restrictions. The list keeps a product with any of the chosen statuses, in the chosen category.

::include[../../../go/examples/shop/docs/tables/select-filter/admin/products.go#tables/select-filter/1]{meta='title="admin/products.go"'}

**Binds to:** a field of the probe that a form's `Select` writes, or its pointer for a nullable column; a pointer to a belongs-to relationship's field and a text column of its related model, named as the table holds it; or no field, for a filter of a query.

**Checked at boot:** a select filter needs its options, and a relationship filter a belongs-to relationship and a title among the related model's columns:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's products resource: its table: models.Category has no email column to show its records by
```

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Choices](#options-1) | `Options` | `...form.SelectOption` | Sets the choices. |
| [Enum choices](#enum_options) | `EnumOptions` | Values with a `Label` method | Sets an enum's values as the choices. |
| [Choices read on the server](#options_with) | `OptionsFunc` | `func(ctx context.Context, user *U) ([]schema.SelectOption, error)` | Reads the choices for the user on each visit of the list. |
| [Empty value text](#placeholder) | `Placeholder` | Words or an `i18n.Label` | Names the choice that keeps every record, **All** by default. |
| [Multiple choices](#multiple) | `Multiple` | Nothing | Matches any of the chosen values. |
| [Empty choice](#empty_option) | `EmptyOption` | Nothing | Finds the records without a value or a relation. |
| [Empty choice label](#empty_option_label) | `EmptyOptionLabel` | Words or an `i18n.Label` | Names the empty choice, **None** by default. |
| [Search](#searchable) | `Searchable` | Nothing | Adds a search field to the choices. |
| [Default value](#default) | `Default` | A value, or a slice of values | Opens the list filtered. |
| [Relationship choices](#selectfilterrelationship) | `table.NewRelationshipSelectFilter` | A relationship field and a title column | Offers the related records by title. |
| [Initial related choices](#preload) | `Preload` | Nothing | Loads a searchable relationship filter's first records with the page. |
| [Related choice scope](#query_with) | `QueryFunc` | `func(context.Context, *model.Builder[R], *U) *model.Builder[R]` | Narrows the related records offered. |
| [Related choice labels](#option_label_with) | `OptionLabelFunc` | `func(context.Context, *R) string` | Labels each related record. |
| [Choices of a query](#selectfilterquery) | `table.NewQuerySelectFilter`, `QueryFunc` | A name, then `func(context.Context, *model.Builder[M], *U, []string) *model.Builder[M]` | Keeps the records that the query keeps for the chosen values. |
| [Choices found on the server](#search_results_with) | `SearchResultsFunc` | `func(context.Context, string) ([]schema.SelectOption, error)` | Finds the choices as the user types. |
| [Labels of found choices](#option_labels_with) | `OptionLabelsFunc` | `func(context.Context, []string) ([]schema.SelectOption, error)` | Labels the chosen values, and keeps those it offers. |

[Filter basics](filter-basics.md) covers the name, the label and the visibility that every filter shares.

## Choices

### Choices [#options-1]

`Options` takes `form.Option(value, label)` choices in display order, each value one of the column's as text, and a later call replaces them. A label is words or a label of one of your [catalogs](../../panels/languages.md#label-your-own-fields-from-a-catalog). This order filter offers two statuses, and labels pending orders **Waiting for payment** and processing orders **Packing**.

::include[../../../go/examples/shop/docs/tables/select-filter/admin/filters.go#tables/select-filter/3]{meta='title="admin/orders.go"'}

The list ignores a value in the URL outside the choices, and one that doesn't decode as the column's type. A select filter without choices stops the boot with `the status select filter offers no option: call Options or OptionsFunc`.

[API reference](https://pkg.go.dev/halogenhq.dev/halogen/table#SelectFilter.Options)

### Enum choices [#enum_options]

`EnumOptions` takes an enum's values, which supply the choices in that order, each labelled by its `Label` method, as Shop's statuses are. The method returns words, or an `i18n.Label`, which each request reads in its own language. This one offers every product status, any of several.

::include[../../../go/examples/shop/docs/tables/select-filter/admin/filters.go#tables/select-filter/4]{meta='title="admin/products.go"'}

[API reference](https://pkg.go.dev/halogenhq.dev/halogen/table#SelectFilter.EnumOptions)

### Choices read on the server [#options_with]

`OptionsFunc` reads the choices on the server as each visit of the list asks, for choices that only the data knows, such as the distinct values of a plugin's table. Its function takes the request's context and the panel's user, and returns `schema.SelectOption` choices in display order, worded in the request's locale, each value one of the column's as text.

The page loads the choices after the records, as it loads a relationship filter's related records, so the resource's schema, which every user with the same answer shares, holds none. A value outside them filters the list as any value of the column does, within the records that the list shows the user. Keep a record from a user with the resource's scope, not with the choices. A [record store's](../../resources/record-stores.md) `Records` receives the chosen value in its `SourceQuery.Filters`, as it does for any select filter.

A filter that also has `Options`, or a relationship, stops the boot with `a select filter's OptionsFunc gives its options, which Options or a relationship gives too: keep one`. So does a function over another user type than the panel's:

```text
its table's shipping_country filter's OptionsFunc takes a *Customer, but the panel's user is *User: write it over *User
```

[API reference](https://pkg.go.dev/halogenhq.dev/halogen/table#SelectFilter.OptionsFunc)

### Empty value text [#placeholder]

`Placeholder` names the choice that keeps every record, in words or with a catalog's label. The product example says **Any status** in place of the translated **All**.

[API reference](https://pkg.go.dev/halogenhq.dev/halogen/table#SelectFilter.Placeholder)

### Multiple choices [#multiple]

`Multiple` sends the choices as repeated `filter[name][]` keys, and keeps the records that hold any of them. It can't combine with an empty choice, and the boot refuses the two with `a multiple select filter can't have an empty option`.

[API reference](https://pkg.go.dev/halogenhq.dev/halogen/table#SelectFilter.Multiple)

### Empty choice [#empty_option]

`EmptyOption` adds a choice that keeps the records without a value, or without a related record, such as the categories without a parent. The URL names it `__empty`. A filter of a query has no `EmptyOption`, since its query decides what each value keeps.

::include[../../../go/examples/shop/docs/tables/select-filter/admin/filters.go#tables/select-filter/5]{meta='title="admin/categories.go"'}

[API reference](https://pkg.go.dev/halogenhq.dev/halogen/table#SelectFilter.EmptyOption)

### Empty choice label [#empty_option_label]

`EmptyOptionLabel` names the empty choice, **None** by default. The parent filter calls it **Top level**, which lists the root categories.

[API reference](https://pkg.go.dev/halogenhq.dev/halogen/table#SelectFilter.EmptyOptionLabel)

### Search [#searchable]

`Searchable` adds a search field above the choices. A relationship filter searches its related records on the server as the user types, and loads none with the page unless it preloads them. A control of eight or more choices offers a search field too, and past 100 choices it draws only the ones in view as the user scrolls.

[API reference](https://pkg.go.dev/halogenhq.dev/halogen/table#SelectFilter.Searchable)

### Default value [#default]

`Default` filters the list while its URL sets none of the table's filters, as when it first opens. It takes a value, or a slice for a `Multiple` filter, each written as `fmt.Sprint` writes it. These orders open on the pending and the processing ones.

::include[../../../go/examples/shop/docs/tables/select-filter/admin/filters.go#tables/select-filter/6]{meta='title="admin/orders.go"'}

[API reference](https://pkg.go.dev/halogenhq.dev/halogen/table#SelectFilter.Default)

## Relationship choices [#selectfilterrelationship]

`table.NewRelationshipSelectFilter` takes a pointer to the probe's field of a belongs-to relationship and the related model's text title column, such as `&p.Category` and `"name"`. The filter is named after the relationship, as `filter[category]=3`, and keeps the records that relate the chosen record. A relationship of another kind stops the boot.

The filter offers the related records through the related model's resource in the panel, to the users whom it lets `ViewAny`, from that resource's query scope, which leaves out soft-deleted records. Without such a resource, or to any other user, it offers none.

The page carries the first 50 records, ordered by title. A filter of more searches them on the server as the user types, and labels the chosen ones in one query.

[API reference](https://pkg.go.dev/halogenhq.dev/halogen/table#NewRelationshipSelectFilter)

### Initial related choices [#preload]

`Preload` puts a searchable relationship filter's first 50 records on the page, before the user types, as a filter that isn't searchable does. This one preloads the first customers on the orders page.

::include[../../../go/examples/shop/docs/tables/select-filter/admin/filters.go#tables/select-filter/7]{meta='title="admin/orders.go"'}

[API reference](https://pkg.go.dev/halogenhq.dev/halogen/table#SelectFilter.Preload)

### Related choice scope [#query_with]

`QueryFunc` narrows the related records with a function over the request's context, their query and the panel's user. In the products table, **Shelf** offers only the categories with a parent.

::include[../../../go/examples/shop/docs/tables/select-filter/admin/filters.go#tables/select-filter/8]{meta='title="admin/products.go"'}

The first records, the search and the labels of the chosen ones all come from the narrowed query. A key of a record outside it matches no record, so a hand-written URL can't reach past the choices, and a guest, who is offered none, matches no record either. A function over another model than the relationship's stops the boot.

[API reference](https://pkg.go.dev/halogenhq.dev/halogen/table#SelectFilter.QueryFunc)

### Related choice labels [#option_label_with]

`OptionLabelFunc` labels each related record with a function over it, here a customer's name with the email beside it, which tells apart customers of one name. The search still looks in the title column, which orders the records too. A function over another model than the relationship's stops the boot.

::include[../../../go/examples/shop/docs/tables/select-filter/admin/filters.go#tables/select-filter/9]{meta='title="admin/orders.go"'}

[API reference](https://pkg.go.dev/halogenhq.dev/halogen/table#SelectFilter.OptionLabelFunc)

## Choices of a query [#selectfilterquery]

`table.NewQuerySelectFilter` returns a `*table.QuerySelectFilter` that reads `filter[name]` and constrains no column. Its `QueryFunc` receives the request's context, the list's query, the panel's user and the chosen values, and returns the narrowed query. On orders, **Customer’s country** keeps the orders of the customers who live in one of the chosen countries, which no column of an order holds:

::include[../../../go/examples/shop/docs/tables/select-filter/admin/filters.go#tables/select-filter/customer-country]{meta='title="admin/orders.go"'}

The values arrive as text, in the order the user chose them, one of them for a filter that isn't `Multiple`. Only the values that the filter offers reach `QueryFunc`: those of `Options`, or those that `OptionLabelsFunc` labels. A list whose chosen values are all outside them ignores the filter, so a hand-written URL can't reach past the choices. The resource checks the function's model and user against its own when the panel registers.

The choices come from `Options` or `EnumOptions`, or from a search on the server, and the filter has no `EmptyOption` or `Preload`. The boot refuses one that misses its query or its choices:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's orders resource: its table's customer_country filter applies a query that it has none of: give it one with QueryFunc
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's orders resource: its table: the customer_country filter offers no option: give it its Options, or find them with SearchResultsFunc
```

A guest's list runs no query of a filter, so it reaches no record while the filter is on.

[API reference](https://pkg.go.dev/halogenhq.dev/halogen/table#NewQuerySelectFilter)

### Choices found on the server [#search_results_with]

`SearchResultsFunc` takes the request's context and the search text, and returns the matching choices, such as the first 50 countries that customers live in. Before the user types, the text is empty, so the function gives the first choices. The page asks `{list}/filters/{name}/options?search=` for them, which answers only a user who may list the records.

::include[../../../go/examples/shop/docs/tables/select-filter/admin/filters.go#tables/select-filter/countries]{meta='title="admin/orders.go"'}

A filter whose choices the server finds holds no `Options`, and the boot refuses both on one filter with `the customer_country filter finds its options with SearchResultsFunc and has Options too: keep one`.

[API reference](https://pkg.go.dev/halogenhq.dev/halogen/table#QuerySelectFilter.SearchResultsFunc)

### Labels of found choices [#option_labels_with]

`OptionLabelsFunc` takes the request's context and the chosen values, and returns the option of each one that the filter offers, leaving the others out. The list labels its chips with it, through `{list}/filters/{name}/options?values[]=`, and filters by the values that it labels alone. The boot refuses a filter that has one of the two functions without the other:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's orders resource: its table: the customer_country filter finds its options with SearchResultsFunc and labels none of the chosen ones: add OptionLabelsFunc
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's orders resource: its table: the customer_country filter labels with OptionLabelsFunc the options that it finds as the user types: add SearchResultsFunc, or drop OptionLabelsFunc and give it its Options
```

[API reference](https://pkg.go.dev/halogenhq.dev/halogen/table#QuerySelectFilter.OptionLabelsFunc)

## Testing

The [table test](../testing/tables.md) creates a draft and an active product in one category. As staff, it filters the list by status and by category in the URL, `filter[status]=draft` and `filter[category]=3`, and checks the count and both slugs.

::include[../../../go/examples/shop/docs/tables/select-filter/tests/products_test.go#tables/select-filter/10]{meta='title="tests/products_test.go"'}

Check a key outside the offered choices too, to see that the filter keeps to the user's scope. A filter of a query takes its values by name, as `filter[customer_country][]=Vietnam` does in the URL.

## See also

- How-to: [Lay out filters](filter-layout.md)
- Reference: [Filter basics](filter-basics.md)
- Reference: [QueryFilter](query-filter.md)
- Explanation: [Tables, queries and filters](index.md)
- Testing: [Test tables](../testing/tables.md)
