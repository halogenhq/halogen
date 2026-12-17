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

`CheckboxList` lets the user choose several values without opening a menu.

## Usage

`CustomerResource` offers the newsletters in two columns. Import `HasDescription` to show each subscription's description. `bulk_toggleable` lets the user check or clear them all.

::include[../../../rust/examples/shop/docs/forms-fields/src/checkbox_list.rs#forms/checkbox-list/1]{meta='title="src/admin/resources/customers.rs" preview="A customer’s form with a checkbox list of newsletters in two columns, two of the three checked, each with its description."'}

**Binds to:** a typed list such as `Option<Json<Vec<Newsletter>>>`, or a many-to-many relation.

**Compiles only on:** a `List` column for `CheckboxList::new`. The server checks each choice against the options.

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
| [Declared choices](#options-1) | `options` | `(value, label)` pairs | Lists the choices. |
| [Enum choices](#enum_options) | `enum_options` | Nothing | Lists an enum's values. |
| [Initial value](#default) | `default` | A value of the column | Starts with a list. |
| [Initial value from the user](#default_with) | `default_with` | `Fn(&User) -> V` | Starts with the user's list. |
| [Option descriptions](#descriptions) | `descriptions` | `(value, text)` pairs | Explains the choices. |
| [Unavailable choices](#disabled_options_with) | `disabled_options_with` | `Fn(&str) -> bool` | Refuses some choices. |
| [Minimum count](#min_items) | `min_items` | `u32` | Sets the fewest choices. |
| [Maximum count](#max_items) | `max_items` | `u32` | Sets the most choices. |
| [Processing limit](#max_items_for_processing) | `max_items_for_processing` | `usize` | Bounds the work of one request. |
| [Unbounded processing](#without_max_items_for_processing) | `without_max_items_for_processing` | Nothing | Removes the processing limit. |
| [Option columns](#columns) | `columns` | A number or `Responsive` | Sets the grid's columns. |
| [Column filling order](#grid_direction) | `grid_direction` | `GridDirection` | Fills across or down. |
| [Search input](#searchable) | `searchable` | Nothing | Filters the labels. |
| [Selecting all choices](#bulk_toggleable) | `bulk_toggleable` | Nothing | Checks or clears every enabled choice. |
| [Many-to-many records](#checkboxlistbelongs_to_many) | `CheckboxList::belongs_to_many` | A relation and a title column | Syncs the related keys. |

[Field basics](field-basics.md) covers the field's label, and [Validation rules](validation-rules.md) the errors of a list.

## Options and values

A checkbox list has one source of values and labels, and each checked box adds its value to the list.

### Declared choices [#options-1]

Two ordered pairs limit the newsletters to arrivals and offers. A second source, a repeated value and a value that the items' type can't take stop the boot.

::include[../../../rust/examples/shop/docs/forms-fields/src/checkbox_list.rs#forms/checkbox-list/3]{meta='preview="A Newsletters checkbox list with two boxes, What’s new this week and Sales and coupons, both checked."'}

[`options` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.CheckboxList.html#method.options)

### Enum choices [#enum_options]

`enum_options` lists every `Newsletter` in declaration order, its choices from `HasOptions` and their labels from `HasLabel`. The form writes each value's serde name.

::include[../../../rust/examples/shop/docs/forms-fields/src/checkbox_list.rs#forms/checkbox-list/4]{meta='preview="A Newsletters checkbox list of the enum’s three options, with New arrivals and Offers checked and Back in stock unchecked."'}

[`enum_options` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.CheckboxList.html#method.enum_options)

### Initial value [#default]

The Create page starts with arrivals and stock alerts checked, and a create that leaves the field out writes that list. The Edit page shows the stored subscriptions.

::include[../../../rust/examples/shop/docs/forms-fields/src/checkbox_list.rs#forms/checkbox-list/5]{meta='title="src/admin/resources/products.rs"'}

[`default` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.CheckboxList.html#method.default)

### Initial value from the user [#default_with]

`default_with` receives the panel's user and returns a list of the column. A value that the column can't take is a server error when the page opens.

[`default_with` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.CheckboxList.html#method.default_with)

## Describing and disabling options

A choice's description and its availability sit beside it.

### Option descriptions [#descriptions]

`Newsletter::descriptions` puts text under each label it names, before or after the options. A value that no option holds stops the boot:

```text
CustomerResource: `newsletters` gives a description to `weekly`, which none of its options holds: add the option, or drop the value
```

::include[../../../rust/examples/shop/docs/forms-fields/src/checkbox_list.rs#forms/checkbox-list/6]{meta='preview="A Newsletters checkbox list with a line of description under each of New arrivals, Offers and Back in stock."'}

[`descriptions` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.CheckboxList.html#method.descriptions)

### Unavailable choices [#disabled_options_with]

Stock alerts stay in sight, kept for the store's wishlist. The predicate checks the serde name `back_in_stock`, and the server refuses that choice too.

::include[../../../rust/examples/shop/docs/forms-fields/src/checkbox_list.rs#forms/checkbox-list/7]{meta='preview="A Newsletters checkbox list with New arrivals and Offers checked and the Back in stock box greyed out and disabled."'}

[`disabled_options_with` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.CheckboxList.html#method.disabled_options_with)

## Counting

The counts bound what the user chooses, and the processing limit what the server reads.

### Minimum count [#min_items]

`min_items` checks the length of a list that the request sends. Add `required` when the user must check at least one box.

[`min_items` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.CheckboxList.html#method.min_items)

### Maximum count [#max_items]

This field takes up to two newsletters. After two, the control refuses another, and the server refuses a longer list.

::include[../../../rust/examples/shop/docs/forms-fields/src/checkbox_list.rs#forms/checkbox-list/8]{meta='preview="A Newsletters checkbox list with New arrivals and Offers checked and Back in stock greyed out, since two is the most it takes."'}

[`max_items` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.CheckboxList.html#method.max_items)

### Processing limit [#max_items_for_processing]

`max_items_for_processing` is 500 by default. A longer submission answers `422` before Halogen reads any choice.

[`max_items_for_processing` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.CheckboxList.html#method.max_items_for_processing)

### Unbounded processing [#without_max_items_for_processing]

`without_max_items_for_processing` removes that early limit. Keep a bound where the request's size must limit its work.

[`without_max_items_for_processing` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.CheckboxList.html#method.without_max_items_for_processing)

## Layout

The space and the search fit the number of choices.

### Option columns [#columns]

`Responsive` starts in one column and switches to three at `ContainerSize::Md`. A number fits as many columns as keep at least 14rem each.

::include[../../../rust/examples/shop/docs/forms-fields/src/checkbox_list.rs#forms/checkbox-list/9]{meta='preview="A Newsletters checkbox list laid out in three columns, with New arrivals and Offers checked and Back in stock unchecked."'}

[`columns` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.CheckboxList.html#method.columns)

### Column filling order [#grid_direction]

`GridDirection::Row` fills across first, and `GridDirection::Column` down first.

[`grid_direction` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.CheckboxList.html#method.grid_direction)

### Search input [#searchable]

`searchable` filters the choices by label, and clearing the search shows them all again.

[`searchable` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.CheckboxList.html#method.searchable)

### Selecting all choices [#bulk_toggleable]

`bulk_toggleable` checks or clears the enabled options that match the search. A maximum count hides the control.

[`bulk_toggleable` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.CheckboxList.html#method.bulk_toggleable)

## Many-to-many records [#checkboxlistbelongs_to_many]

`CheckboxList::belongs_to_many` on the product form writes `Product::tags`. The field shows the first 50 scoped tags by name, in three searchable columns, and a save syncs the checked keys in its transaction.

::include[../../../rust/examples/shop/docs/forms-fields/src/checkbox_list.rs#forms/checkbox-list/10]{meta='preview="A Tags checkbox list in three columns under a search box, with Wireless, Noise cancelling, Bestseller and Travel checked for the headphones."'}

A [relationship select](relationship-select.md) searches past those records.

[`CheckboxList::belongs_to_many` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.CheckboxList.html#method.belongs_to_many)

## Testing

With the newsletter field on `CustomerResource`, this [test](../testing/forms.md) creates a customer as the staff, finds the record by email and checks that the JSON list holds `Newsletter::Offers` alone.

::include[../../../rust/examples/shop/docs/forms-fields/tests/samples/checkbox_list.rs#forms/checkbox-list/11]{meta='title="tests/customers.rs"'}

## See also

- How-to: [Validate input](validation.md)
- Reference: [Field basics](field-basics.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- Testing: [Test forms](../testing/forms.md)
