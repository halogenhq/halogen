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

Use `SelectFilter` to restrict a list by a model column. For a belongs-to relation, offer records from the related resource and match their keys. When no column holds the choice, a filter of a query keeps the records that your own query keeps for it.

## Usage

In `ProductResource`, let staff pick several statuses and one category. Import `HasOptions` to read `ProductStatus::options()`. The list accepts any selected status and requires the chosen category too.

::include[../../../rust/examples/shop/docs/tables-filters/src/select_filter.rs#tables/select-filter/1]{meta='title="src/admin/resources/products.rs"'}

**Binds to:** a model column with a serializable form input, a relation with a searchable text title, or no column for a filter of a query.

**Compiles only on:** the table model's columns and relations. `enum_options` requires `HasOptions`. A relationship title must belong to its target model.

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
| [Enum choices](#enum_options) | `enum_options` | None | Reads the choices from the column type. |
| [Choices read on the server](#options_with) | `options_with` | `Fn(User) -> impl Future<Output = laravel::Result<impl IntoIterator<Item = (value, label)>>>` | Reads the choices for the user on each visit of the list. |
| [Empty value text](#placeholder) | `placeholder` | `impl Into<Label>` | Names the unrestricted choice. |
| [Multiple choices](#multiple) | `multiple` | None | Matches any selected value. |
| [Empty choice](#empty_option) | `empty_option` | None | Finds missing values or relations. |
| [Empty choice label](#empty_option_label) | `empty_option_label` | `impl Into<Label>` | Names the missing-value choice. |
| [Search](#searchable) | `searchable` | None | Lets users search the options. |
| [Default value](#default) | `default` | a value, or a list of values | Applies an initial selection. |
| [Relationship choices](#selectfilterrelationship) | `SelectFilter::relationship` | a relation and a title column | Lists related records by title. |
| [Initial related choices](#preload) | `preload` | None | Includes the first choices with the page. |
| [Related choice scope](#query_with) | `query_with` | `Fn(Builder<R>, &User) -> Builder<R>` | Restricts which records can match. |
| [Related choice labels](#option_label_with) | `option_label_with` | `Fn(&R) -> impl Into<String>` | Builds display text for each record. |
| [Choices of a query](#selectfilterquery) | `SelectFilter::query`, `query_with` | a name, then `Fn(Builder<M>, &User, &[String]) -> Builder<M>` | Keeps the records that the query keeps for the chosen values. |
| [Choices found on the server](#search_results_with) | `search_results_with` | `async Fn(String) -> Result<pairs>` | Finds the choices as the user types. |
| [Labels of found choices](#option_labels_with) | `option_labels_with` | `async Fn(Vec<String>) -> Result<pairs>` | Labels the chosen values, and keeps those it offers. |

For names, labels and visibility, see [Filter basics](filter-basics.md).

## Choices

### Choices [#options-1]

Pass `SelectFilter::options` pairs in display order. This order filter offers two statuses. It labels pending orders **Waiting for payment** and processing orders **Packing**.

::include[../../../rust/examples/shop/docs/tables-filters/src/select_filter.rs#tables/select-filter/3]

The list ignores URL values outside the declared set. Without an explicit set, it accepts values that decode as the column's type. Use serializable scalar keys. An incompatible choice fails boot with ``the option `{value}` of the `{name}` filter isn't a value of its column``.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.SelectFilter.html#method.options)

### Enum choices [#enum_options]

Use `enum_options()` in the products filter tuple to offer every status in declaration order. `HasOptions` supplies the pairs using each variant's `HasLabel`. An optional enum can supply choices too.

::include[../../../rust/examples/shop/docs/tables-filters/src/select_filter.rs#tables/select-filter/4]

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.SelectFilter.html#method.enum_options)

### Choices read on the server [#options_with]

`options_with` reads the choices on the server as each visit of the list asks, for choices that only the data knows, such as the distinct values of a plugin's table. Its async closure takes the panel's user and returns `(value, label)` pairs, as `options` takes them, each value one of the column's: `options_with(|user: User| async move { shipping_countries(&user).await })`.

The page loads the choices after the records, as it loads a relationship filter's related records, so the resource's schema, which every user with the same answer shares, holds none. A value outside them filters the list as any value of the column does, within the records that the list shows the user, so keep a record from a user with the resource's scope rather than with the choices. A record store's list receives the chosen value as for any select filter.

A filter with `options`, or over a relationship, panics on `options_with`, so that the panel fails to boot. A closure over another user type than the panel's fails the boot too, with a problem that names the filter and both types.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.SelectFilter.html#method.options_with)

### Empty value text [#placeholder]

`placeholder` names the choice that drops the status restriction, in words or by a [catalog key](../panels/languages.md#label-your-own-fields-from-a-catalog). The product example uses **Any status** in place of the translated **All**.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.SelectFilter.html#method.placeholder)

### Multiple choices [#multiple]

`multiple()` accepts repeated `filter[name][]` keys. Any selection can match. Combining it with a missing-value choice fails with ``a select filter with an empty option can't be `multiple``` or ``a `multiple` select filter can't have an empty option``, depending on call order.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.SelectFilter.html#method.multiple)

### Empty choice [#empty_option]

Call `empty_option()` to let users find categories without a parent. The filter sends `__empty` in the URL and matches records missing the value or relation. A filter of a query has none, since its query decides what each value keeps, and the call panics with ``the `{name}` select filter of a query has no empty option``.

::include[../../../rust/examples/shop/docs/tables-filters/src/select_filter.rs#tables/select-filter/5]

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.SelectFilter.html#method.empty_option)

### Empty choice label [#empty_option_label]

`empty_option_label` changes **None** to **Top level** for the parent filter. Choosing **Top level** limits results to root categories. Clearing the filter restores all levels.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.SelectFilter.html#method.empty_option_label)

### Search [#searchable]

`searchable()` adds a search box. For a relationship, the server looks up matches as the user types. The page omits initial records unless you preload them. A control with eight or more choices also offers search. Above 100 choices it renders the visible portion as the user scrolls.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.SelectFilter.html#method.searchable)

### Default value [#default]

For orders, supply pending and processing as the initial selection. The default applies when the URL sets no filters. A single choice serializes as text, a number or a boolean. A multiple default takes a list.

::include[../../../rust/examples/shop/docs/tables-filters/src/select_filter.rs#tables/select-filter/6]

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.SelectFilter.html#method.default)

## Relationship choices [#selectfilterrelationship]

Write `SelectFilter::relationship` with both paths in the resource's `table` method. For `Product::category`, `Category::name` supplies the title. The filter key follows the relation name.

The panel needs a resource for that related model. The user needs its `view_any` ability. Otherwise the control offers no records. The related resource's scope excludes trashed records.

By default the page includes up to 50 records ordered by title. Larger sets use server search. Halogen resolves selected labels together in one query.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.SelectFilter.html#method.relationship)

### Initial related choices [#preload]

Add `preload()` to a searchable customer filter to include the first 50 customers on the orders page before the user types.

::include[../../../rust/examples/shop/docs/tables-filters/src/select_filter.rs#tables/select-filter/7]

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.SelectFilter.html#method.preload)

### Related choice scope [#query_with]

`query_with` receives the scoped query and the panel user. In the products table, **Shelf** offers only categories with a parent.

::include[../../../rust/examples/shop/docs/tables-filters/src/select_filter.rs#tables/select-filter/8]

The restriction applies to initial choices, searches and selected labels. A key outside it matches nothing even in a hand-written URL. A user type different from the panel's returns `500`.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.SelectFilter.html#method.query_with)

### Related choice labels [#option_label_with]

On orders, `option_label_with` receives a `&Customer`. Append the email to distinguish customers with the same name. Search and ordering still use `Customer::name`.

::include[../../../rust/examples/shop/docs/tables-filters/src/select_filter.rs#tables/select-filter/9]

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.SelectFilter.html#method.option_label_with)

## Choices of a query [#selectfilterquery]

`SelectFilter::query` names a filter that reads `filter[name]` and constrains no column. Its `query_with` receives the list's query, the panel's user and the chosen values, and returns the narrowed query. On orders, **Customer’s country** keeps the orders of customers who live in one of the chosen countries, which no column of an order holds:

::include[../../../rust/examples/shop/docs/tables-filters/src/select_filter.rs#tables/select-filter/customer-country]{meta='title="src/admin/resources/orders.rs"'}

The values arrive as text, in the order the user chose them, one of them for a filter that isn't `multiple`. Only the values that the filter offers reach `query_with`: those of `options`, or those that `option_labels_with` labels. A list whose chosen values are all outside them ignores the filter, so a hand-written URL can't reach past the choices.

The choices come from `options`, or from a search on the server. `empty_option` panics on a filter of a query, and `enum_options` isn't available on one. The panel refuses to boot one that misses its query or its choices:

```text
OrderResource's `customer_country` filter keeps every record: give it its query with `query_with`
OrderResource's `customer_country` filter offers no option: give it its `options`, or find them with `search_results_with`
```

A guest's list runs no query of a filter, so it reaches no record while the filter is on.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.SelectFilter.html#method.query)

### Choices found on the server [#search_results_with]

`search_results_with` takes the search text and returns the matching choices as `(value, label)` pairs, such as the first 50 countries that customers live in. Before the user types, the text is empty, so the function gives the first choices. The page asks `{list}/filters/{name}/options?search=` for them, which answers only a user who may list the records.

::include[../../../rust/examples/shop/docs/tables-filters/src/select_filter.rs#tables/select-filter/countries]{meta='title="src/admin/resources/orders.rs"'}

A filter whose choices the server finds holds no `options`, and a call of `options` after `search_results_with` panics with ``the `{name}` filter finds its options with `search_results_with` ``, as the reverse order does with ``the options of the `{name}` filter are already set``.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.SelectFilter.html#method.search_results_with)

### Labels of found choices [#option_labels_with]

`option_labels_with` takes the chosen values and returns the pair of each one that the filter offers, leaving the others out. The list labels its chips with it, through `{list}/filters/{name}/options?values[]=`, and filters by the values that it labels alone. Without it the panel refuses to boot:

```text
OrderResource's `customer_country` filter finds its options with `search_results_with` and labels none of the chosen ones: add `option_labels_with`
```

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.SelectFilter.html#method.option_labels_with)

## Testing

The [table test](../testing/tables.md) creates a draft and an active product in one category. As staff, it combines `filter` on the typed status with `filter_relationship` on the category ID. It checks the count and both slugs.

::include[../../../rust/examples/shop/docs/tables-filters/tests/samples/select_filter.rs#tables/select-filter/10]{meta='title="tests/products.rs"'}

Also check a key outside the allowed choices to verify that the filter respects the user's scope. A filter of a query takes its values by name, as `filter[customer_country][]=Vietnam` does in the URL.

## See also

- How-to: [Lay out filters](filter-layout.md)
- Reference: [Filter basics](filter-basics.md)
- Reference: [QueryFilter](query-filter.md)
- Explanation: [Tables, queries and filters](index.md)
- Testing: [Test tables](../testing/tables.md)
