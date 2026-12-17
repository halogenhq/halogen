---
title: SelectFilter
description: Filter rows by a set of values or a related record.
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

Use `SelectFilter` to restrict a list by a model column. For a belongs-to relation, offer records from the related resource and match their keys.

## Usage

In `ProductResource`, let staff pick several statuses and one category. Import `HasOptions` to read `ProductStatus::options()`. The list accepts any selected status and requires the chosen category too.

::include[../../../rust/examples/shop/docs/tables-filters/src/select_filter.rs#tables/select-filter/1]{meta='title="src/admin/resources/products.rs"'}

**Binds to:** a model column with a serializable form input, or a relation with a searchable text title.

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

Call `empty_option()` to let users find categories without a parent. The filter sends `__empty` in the URL and matches records missing the value or relation.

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

## Testing

The [table test](../testing/tables.md) creates a draft and an active product in one category. As staff, it combines `filter` on the typed status with `filter_relationship` on the category ID. It checks the count and both slugs.

::include[../../../rust/examples/shop/docs/tables-filters/tests/samples/select_filter.rs#tables/select-filter/10]{meta='title="tests/products.rs"'}

Also check a key outside the allowed choices to verify that the filter respects the user's scope.

## See also

- How-to: [Lay out filters](filter-layout.md)
- Reference: [Filter basics](filter-basics.md)
- Explanation: [Tables, queries and filters](index.md)
- Testing: [Test tables](../testing/tables.md)
