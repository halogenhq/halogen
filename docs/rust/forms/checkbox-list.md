---
title: CheckboxList
description: CheckboxList presents multiple selections as a visible list of checkboxes.
type: reference
related:
  - forms/form-state
  - forms/field-basics
  - forms/validation
  - testing/forms
prerequisites:
  - forms/form-state
filament: CheckboxList
---

`CheckboxList` lets users select several values without opening a menu.

## Usage

`CustomerResource` offers the newsletter choices in two columns. Import `HasDescription` to show the explanation of each subscription. `bulk_toggleable` lets users change the whole selection.

::include[../../../rust/examples/shop/docs/forms-fields/src/checkbox_list.rs#forms/checkbox-list/1]{meta='title="src/admin/resources/customers.rs" preview="A customer’s form with a checkbox list of newsletters in two columns, two of the three checked, each with its description."'}

**Binds to:** a typed list such as `Option<Json<Vec<Newsletter>>>` or a many-to-many relation.

**Compiles only on:** a `List` column for `CheckboxList::new`. The server checks each choice against the supplied options.

<details>
<summary>Compiler rejection</summary>

```text
error[E0277]: a list modifier can't take a column of type `String`
   --> src/admin/resources/customers.rs:6:9
    |
  6 |         CheckboxList::new(Customer::country),
    |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ this column isn't a list
    |
    = help: the trait `halogen::form::List` is not implemented for `String`
    = note: `Select::multiple`, `CheckboxList::new`, `FileUpload::reorderable`, `TextColumn::list`, `ImageColumn::stacked` and `count_gt` take a list column, such as `Json<Vec<String>>`; drop them to show one value
```

</details>

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Declared choices](#options-1) | `options` | `(value, label)` pairs | Specify the available pairs. |
| [Enum choices](#enum_options) | `enum_options` | None | Read choices from an enum. |
| [Initial value](#default) | `default` | A value compatible with the column | Preselect a list. |
| [Initial value from the user](#default_with) | `default_with` | `Fn(&User) -> V`, with a compatible return type | Compute the starting list. |
| [Option descriptions](#descriptions) | `descriptions` | `(value, text)` pairs | Explain the choices. |
| [Unavailable choices](#disabled_options_with) | `disabled_options_with` | `Fn(&str) -> bool` | Disable matching values. |
| [Minimum count](#min_items) | `min_items` | `u32` | Set the minimum selection. |
| [Maximum count](#max_items) | `max_items` | `u32` | Set the maximum selection. |
| [Processing limit](#max_items_for_processing) | `max_items_for_processing` | `usize` | Bound per-request work. |
| [Unbounded processing](#without_max_items_for_processing) | `without_max_items_for_processing` | None | Remove the processing cap. |
| [Option columns](#columns) | `columns` | a number, or `Responsive` | Set the column count. |
| [Column filling order](#grid_direction) | `grid_direction` | `GridDirection` | Choose the filling direction. |
| [Search input](#searchable) | `searchable` | None | Filter labels. |
| [Selecting all choices](#bulk_toggleable) | `bulk_toggleable` | None | Check or clear enabled choices. |
| [Many-to-many records](#checkboxlistbelongs_to_many) | `CheckboxList::belongs_to_many` | a relation, a title column | Synchronize related keys. |

[Field basics](field-basics.md) covers the field label. See [Validation rules](validation-rules.md) for list errors.

## Options and values

Use one source of values and labels. Each checked box contributes a value to the list.

### Declared choices [#options-1]

Limit the newsletter list to arrivals and offers by supplying two ordered pairs. Repeated sources, duplicate keys and values incompatible with the item type stop boot.

::include[../../../rust/examples/shop/docs/forms-fields/src/checkbox_list.rs#forms/checkbox-list/3]{meta='preview="A Newsletters checkbox list with two boxes, What’s new this week and Sales and coupons, both checked."'}

[`options` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.CheckboxList.html#method.options)

### Enum choices [#enum_options]

`enum_options` includes every `Newsletter` in declaration order. `HasOptions` supplies the choices and `HasLabel` their labels. Stored values use serde names.

::include[../../../rust/examples/shop/docs/forms-fields/src/checkbox_list.rs#forms/checkbox-list/4]{meta='preview="A Newsletters checkbox list of the enum’s three options, with New arrivals and Offers checked and Back in stock unchecked."'}

[`enum_options` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.CheckboxList.html#method.enum_options)

### Initial value [#default]

Start Create with arrivals and stock notifications checked. `default` also supplies the list if the request omits a writable field. Edit uses the stored subscriptions.

::include[../../../rust/examples/shop/docs/forms-fields/src/checkbox_list.rs#forms/checkbox-list/5]{meta='title="src/admin/resources/products.rs"'}

[`default` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.CheckboxList.html#method.default)

### Initial value from the user [#default_with]

`default_with` receives the panel user. Return a list the column can decode. An incompatible result causes a server error.

[`default_with` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.CheckboxList.html#method.default_with)

## Describing and disabling options

Keep explanations and availability rules beside the choices they describe.

### Option descriptions [#descriptions]

Call `descriptions` after `enum_options`. `Newsletter::descriptions` places text under each matching label. An unknown value stops boot.

::include[../../../rust/examples/shop/docs/forms-fields/src/checkbox_list.rs#forms/checkbox-list/6]{meta='preview="A Newsletters checkbox list with a line of description under each of New arrivals, Offers and Back in stock."'}

[`descriptions` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.CheckboxList.html#method.descriptions)

### Unavailable choices [#disabled_options_with]

Keep stock notifications visible but reserve them for the store's wishlist. The predicate checks the serialized name `back_in_stock`. The server rejects that selection too.

::include[../../../rust/examples/shop/docs/forms-fields/src/checkbox_list.rs#forms/checkbox-list/7]{meta='preview="A Newsletters checkbox list with New arrivals and Offers checked and the Back in stock box greyed out and disabled."'}

[`disabled_options_with` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.CheckboxList.html#method.disabled_options_with)

## Counting

Set selection counts for users and a separate processing limit for the server.

### Minimum count [#min_items]

`min_items` checks the length of a supplied list. Add `required` if users must check at least one box.

[`min_items` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.CheckboxList.html#method.min_items)

### Maximum count [#max_items]

This field accepts up to two newsletters. After two selections the control prevents another and the server refuses longer lists.

::include[../../../rust/examples/shop/docs/forms-fields/src/checkbox_list.rs#forms/checkbox-list/8]{meta='preview="A Newsletters checkbox list with New arrivals and Offers checked and Back in stock greyed out, since two is the most it takes."'}

[`max_items` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.CheckboxList.html#method.max_items)

### Processing limit [#max_items_for_processing]

`max_items_for_processing` defaults to 500. A longer submission returns `422` before Halogen processes individual choices.

[`max_items_for_processing` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.CheckboxList.html#method.max_items_for_processing)

### Unbounded processing [#without_max_items_for_processing]

`without_max_items_for_processing` removes that early limit. Keep a finite bound when request size must limit work.

[`without_max_items_for_processing` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.CheckboxList.html#method.without_max_items_for_processing)

## Layout

Choose the space and search controls to match the number of choices.

### Option columns [#columns]

Use `Responsive` to start in one column and switch to three at `ContainerSize::Md`. A numeric count adapts to leave at least 14 rem per column.

::include[../../../rust/examples/shop/docs/forms-fields/src/checkbox_list.rs#forms/checkbox-list/9]{meta='preview="A Newsletters checkbox list laid out in three columns, with New arrivals and Offers checked and Back in stock unchecked."'}

[`columns` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.CheckboxList.html#method.columns)

### Column filling order [#grid_direction]

`GridDirection::Row` fills across first. `GridDirection::Column` fills down first.

[`grid_direction` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.CheckboxList.html#method.grid_direction)

### Search input [#searchable]

`searchable` filters the loaded choices by label. Clearing the search restores the list.

[`searchable` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.CheckboxList.html#method.searchable)

### Selecting all choices [#bulk_toggleable]

`bulk_toggleable` checks or clears enabled options matching the search. Setting a maximum count hides the bulk control.

[`bulk_toggleable` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.CheckboxList.html#method.bulk_toggleable)

## Many-to-many records [#checkboxlistbelongs_to_many]

Use `CheckboxList::belongs_to_many` on the product form for `Product::tags`. The field displays the first 50 scoped tags by name in three searchable columns. Saving synchronizes the checked keys in the transaction.

::include[../../../rust/examples/shop/docs/forms-fields/src/checkbox_list.rs#forms/checkbox-list/10]{meta='preview="A Tags checkbox list in three columns under a search box, with Wireless, Noise cancelling, Bestseller and Travel checked for the headphones."'}

For searches beyond those records, use a [relationship select](relationship-select.md).

[`CheckboxList::belongs_to_many` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.CheckboxList.html#method.belongs_to_many)

## Testing

Register the newsletter field on `CustomerResource`. This [test](../testing/forms.md) creates a customer as staff, finds the record by email and checks that the JSON list contains only `Newsletter::Offers`.

::include[../../../rust/examples/shop/docs/forms-fields/tests/samples/checkbox_list.rs#forms/checkbox-list/11]{meta='title="tests/customers.rs"'}

## See also

- How-to: [Validate input](validation.md)
- Reference: [Field basics](field-basics.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- Testing: [Test forms](../testing/forms.md)
