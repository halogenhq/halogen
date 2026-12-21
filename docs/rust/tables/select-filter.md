---
title: SelectFilter
description: Filter rows by a set of values, a related record, or choices that a query of your own keeps.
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

`SelectFilter` narrows a list to the records whose column holds the chosen value. `SelectFilter::relationship` offers the records of a related resource and matches their keys. When no column holds the choice, `SelectFilter::query` keeps the records that your own query keeps for it.

## Usage

In `ProductResource`, let staff pick several statuses and one category. Import `HasOptions` to read `ProductStatus::options()`. The list keeps a product with any of the chosen statuses, in the chosen category.

::include[../../../rust/examples/shop/docs/tables-filters/src/select_filter.rs#tables/select-filter/1]{meta='title="src/admin/resources/products.rs"'}

**Binds to:** a model column with a serializable form input, a relation with a searchable text title, or no column for a filter of a query.

**Compiles only on:** the table model's columns and relations. `enum_options` requires `HasOptions`. A relationship's title must be a column of its related model.

<details>
<summary>A relationship filter titled by another model's column</summary>

```text
error[E0277]: `laravel::model::Column<Customer, std::string::String>` isn't a column of `app::models::Category`
  --> src/admin/resources/products.rs:18:69
   |
18 |             .filters((SelectFilter::relationship(Product::category, Customer::name),))
   |                       --------------------------                    ^^^^^^^^^^^^^^ expected a column of `app::models::Category`
   |                       |
   |                       required by a bound introduced by this call
   |
   = help: the trait `ModelColumn<app::models::Category>` is not implemented for `laravel::model::Column<Customer, std::string::String>`
   = note: a relationship's column is a column of its related model, as in `TextColumn::relationship(Post::user, User::name)`
```

</details>

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Choices](#options-1) | `options` | `(value, label)` pairs | Pairs stored values with labels. |
| [Enum choices](#enum_options) | `enum_options` | Nothing | Reads the choices from the column's type. |
| [Choices read on the server](#options_with) | `options_with` | `Fn(User) -> impl Future<Output = laravel::Result<impl IntoIterator<Item = (value, label)>>>` | Reads the choices for the user on each visit of the list. |
| [Empty value text](#placeholder) | `placeholder` | `impl Into<Label>` | Names the choice that keeps every record. |
| [Multiple choices](#multiple) | `multiple` | Nothing | Matches any of the chosen values. |
| [Empty choice](#empty_option) | `empty_option` | Nothing | Finds the records without a value or a relation. |
| [Empty choice label](#empty_option_label) | `empty_option_label` | `impl Into<Label>` | Names the empty choice. |
| [Search](#searchable) | `searchable` | Nothing | Adds a search field to the choices. |
| [Default value](#default) | `default` | A value, or a list of values | Opens the list filtered. |
| [Relationship choices](#selectfilterrelationship) | `SelectFilter::relationship` | A relation and a title column | Offers the related records by title. |
| [Initial related choices](#preload) | `preload` | Nothing | Loads a searchable relationship filter's first records with the page. |
| [Related choice scope](#query_with) | `query_with` | `Fn(Builder<R>, &User) -> Builder<R>` | Narrows the related records offered. |
| [Related choice labels](#option_label_with) | `option_label_with` | `Fn(&R) -> impl Into<String>` | Labels each related record. |
| [Choices of a query](#selectfilterquery) | `SelectFilter::query`, `query_with` | A name, then `Fn(Builder<M>, &User, &[String]) -> Builder<M>` | Keeps the records that the query keeps for the chosen values. |
| [Choices found on the server](#search_results_with) | `search_results_with` | `async Fn(String) -> laravel::Result<pairs>` | Finds the choices as the user types. |
| [Labels of found choices](#option_labels_with) | `option_labels_with` | `async Fn(Vec<String>) -> laravel::Result<pairs>` | Labels the chosen values, and keeps those it offers. |

[Filter basics](filter-basics.md) covers the name, the label and the visibility that every filter shares.

## Choices

### Choices [#options-1]

`SelectFilter::options` takes `(value, label)` pairs in display order, and a later call replaces them. A label is words or a [catalog key](../../panels/languages.md#label-your-own-fields-from-a-catalog). This order filter offers two statuses, and labels pending orders **Waiting for payment** and processing orders **Packing**.

::include[../../../rust/examples/shop/docs/tables-filters/src/select_filter.rs#tables/select-filter/3]

The list ignores a value in the URL outside the declared set. A filter without one accepts any value that decodes as the column's type. Each value serializes to text, a number or a boolean, and one that the column can't take panics with ``the option `{value}` of the `{name}` filter isn't a value of its column``, so that the panel fails to boot.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.SelectFilter.html#method.options)

### Enum choices [#enum_options]

`enum_options()` offers each value of a column whose type implements `HasOptions`, in declaration order, labelled by its `HasLabel`. An `Option` of such an enum offers them too. This one offers every product status, any of several.

::include[../../../rust/examples/shop/docs/tables-filters/src/select_filter.rs#tables/select-filter/4]

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.SelectFilter.html#method.enum_options)

### Choices read on the server [#options_with]

`options_with` reads the choices on the server as each visit of the list asks, for choices that only the data knows, such as the distinct values of a plugin's table. Its async closure takes the panel's user and returns `(value, label)` pairs, as `options` takes them, each value one of the column's: `options_with(|user: User| async move { shipping_countries(&user).await })`.

The page loads the choices after the records, as it loads a relationship filter's related records, so the resource's schema, which every user with the same answer shares, holds none. A value outside them filters the list as any value of the column does, within the records that the list shows the user. Keep a record from a user with the resource's scope, not with the choices. A [record store's](../../resources/record-stores.md) list receives the chosen value as it does for any select filter.

`options_with` panics on a filter that has its `options` or offers related records, and `options` panics after `options_with`, so that the panel fails to boot. A closure over another user type than the panel's fails the boot too, with a problem that names the filter and both types.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.SelectFilter.html#method.options_with)

### Empty value text [#placeholder]

`placeholder` names the choice that keeps every record, in words or by a catalog key. The product example says **Any status** in place of the translated **All**.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.SelectFilter.html#method.placeholder)

### Multiple choices [#multiple]

`multiple()` sends the choices as repeated `filter[name][]` keys, and keeps the records that hold any of them. It can't combine with an empty choice: the second call panics with `` a select filter with an empty option can't be `multiple` `` or ``a `multiple` select filter can't have an empty option``, depending on the order.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.SelectFilter.html#method.multiple)

### Empty choice [#empty_option]

`empty_option()` adds a choice that keeps the records without a value, or without a related record, such as the categories without a parent. The URL names it `__empty`. A filter of a query has none, since its query decides what each value keeps, and the call panics with ``the `{name}` select filter of a query has no empty option``.

::include[../../../rust/examples/shop/docs/tables-filters/src/select_filter.rs#tables/select-filter/5]

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.SelectFilter.html#method.empty_option)

### Empty choice label [#empty_option_label]

`empty_option_label` names the empty choice, **None** by default. The parent filter calls it **Top level**, which lists the root categories.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.SelectFilter.html#method.empty_option_label)

### Search [#searchable]

`searchable()` adds a search field above the choices. A relationship filter searches its related records on the server as the user types, and loads none with the page unless it preloads them. A control of eight or more choices offers a search field too, and past 100 choices it draws only the ones in view as the user scrolls.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.SelectFilter.html#method.searchable)

### Default value [#default]

`default` filters the list while its URL sets none of the table's filters, as when it first opens. A single value serializes as text, a number or a boolean, and a `multiple` filter takes a list. Anything else panics. These orders open on the pending and the processing ones.

::include[../../../rust/examples/shop/docs/tables-filters/src/select_filter.rs#tables/select-filter/6]

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.SelectFilter.html#method.default)

## Relationship choices [#selectfilterrelationship]

`SelectFilter::relationship` takes the relation and the related model's title column as paths, such as `Product::category` and `Category::name`. The filter is named after the relation, as `filter[category]=3`, and keeps the records that relate the chosen record.

The filter offers the related records through the related model's resource in the panel, to the users whom it lets `view_any`, from that resource's query scope, which leaves out trashed records. Without such a resource, or to any other user, it offers none.

The page carries the first 50 records, ordered by title. A filter of more searches them on the server as the user types, and labels the chosen ones in one query.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.SelectFilter.html#method.relationship)

### Initial related choices [#preload]

`preload()` puts a searchable relationship filter's first 50 records on the page, before the user types, as a filter that isn't searchable does. This one preloads the first customers on the orders page.

::include[../../../rust/examples/shop/docs/tables-filters/src/select_filter.rs#tables/select-filter/7]

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.SelectFilter.html#method.preload)

### Related choice scope [#query_with]

`query_with` narrows the related records with a closure over their scoped query and the panel's user. In the products table, **Shelf** offers only the categories with a parent.

::include[../../../rust/examples/shop/docs/tables-filters/src/select_filter.rs#tables/select-filter/8]

The first records, the search and the labels of the chosen ones all come from the narrowed query. A key of a record outside it matches no record, so a hand-written URL can't reach past the choices, and a guest, who is offered none, matches no record either. A closure over another user type than the panel's answers `500`.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.SelectFilter.html#method.query_with)

### Related choice labels [#option_label_with]

`option_label_with` labels each related record with a closure over it, here a `&Customer` with the email beside the name, which tells apart customers of one name. The search still looks in `Customer::name`, which orders the records too.

::include[../../../rust/examples/shop/docs/tables-filters/src/select_filter.rs#tables/select-filter/9]

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.SelectFilter.html#method.option_label_with)

## Choices of a query [#selectfilterquery]

`SelectFilter::query` names a filter that reads `filter[name]` and constrains no column. Its `query_with` receives the list's query, the panel's user and the chosen values, and returns the narrowed query. On orders, **Customer’s country** keeps the orders of the customers who live in one of the chosen countries, which no column of an order holds:

::include[../../../rust/examples/shop/docs/tables-filters/src/select_filter.rs#tables/select-filter/customer-country]{meta='title="src/admin/resources/orders.rs"'}

The values arrive as text, in the order the user chose them, one of them for a filter that isn't `multiple`. Only the values that the filter offers reach `query_with`: those of `options`, or those that `option_labels_with` labels. A list whose chosen values are all outside them ignores the filter, so a hand-written URL can't reach past the choices.

The choices come from `options`, or from a search on the server. `enum_options` isn't available on a filter of a query, and `empty_option` panics. The panel refuses to boot one that misses its query or its choices:

```text
OrderResource's `customer_country` filter keeps every record: give it its query with `query_with`
OrderResource's `customer_country` filter offers no option: give it its `options`, or find them with `search_results_with`
```

A guest's list runs no query of a filter, so it reaches no record while the filter is on.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.SelectFilter.html#method.query)

### Choices found on the server [#search_results_with]

`search_results_with` takes the search text and returns the matching choices as `(value, label)` pairs, such as the first 50 countries that customers live in. Before the user types, the text is empty, so the function gives the first choices. The page asks `{list}/filters/{name}/options?search=` for them, which answers only a user who may list the records.

::include[../../../rust/examples/shop/docs/tables-filters/src/select_filter.rs#tables/select-filter/countries]{meta='title="src/admin/resources/orders.rs"'}

A filter whose choices the server finds holds no `options`. A call of `options` after `search_results_with` panics with `` the `{name}` filter finds its options with `search_results_with` ``, and the reverse order with ``the options of the `{name}` filter are already set``.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.SelectFilter.html#method.search_results_with)

### Labels of found choices [#option_labels_with]

`option_labels_with` takes the chosen values and returns the pair of each one that the filter offers, leaving the others out. The list labels its chips with it, through `{list}/filters/{name}/options?values[]=`, and filters by the values that it labels alone. The panel refuses to boot a filter that has one of the two functions without the other:

```text
OrderResource's `customer_country` filter finds its options with `search_results_with` and labels none of the chosen ones: add `option_labels_with`
OrderResource's `customer_country` filter labels with `option_labels_with` the options that it finds as the user types: add `search_results_with`, or drop `option_labels_with` and give it its `options`
```

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.SelectFilter.html#method.option_labels_with)

## Testing

The [table test](../testing/tables.md) creates a draft and an active product in one category. As staff, it combines `filter` on the typed status with `filter_relationship` on the category's ID, and checks the count and both slugs.

::include[../../../rust/examples/shop/docs/tables-filters/tests/samples/select_filter.rs#tables/select-filter/10]{meta='title="tests/products.rs"'}

Check a key outside the offered choices too, to see that the filter keeps to the user's scope. A filter of a query takes its values by name, as `filter[customer_country][]=Vietnam` does in the URL.

## See also

- How-to: [Lay out filters](filter-layout.md)
- Reference: [Filter basics](filter-basics.md)
- Reference: [QueryFilter](query-filter.md)
- Explanation: [Tables, queries and filters](index.md)
- Testing: [Test tables](../testing/tables.md)
