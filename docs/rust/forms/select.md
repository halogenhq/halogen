---
title: Select
description: Show labelled choices for one or several values.
type: reference
related:
  - forms/relationship-select
  - forms/field-basics
  - forms/validation
  - testing/forms
prerequisites:
  - forms/form-state
filament: Select
---

`Select` shows labels and writes the chosen values to a model column: a scalar for one choice, a list for several.

## Usage

`CustomerResource::form` has two selects. Country searches the five names in `COUNTRIES` and requires one. Newsletters takes several values. Import `HasOptions` and `HasDescription` for the enum's labels and descriptions.

::include[../../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/1]{meta='title="src/admin/resources/customers.rs" preview="A customer’s form with a searchable country select on United States and a multiple select of newsletters with two chosen."'}

**Binds to:** a scalar such as a string, a number or an enum, or a list such as `Json<Vec<String>>`. Either can be nullable.

**Compiles only on:** a list column for `multiple`, the count rules and `reorderable`, and a `HasOptions` type for `enum_options`. A single country takes no list modifier:

<details>
<summary>Compiler rejection</summary>

```text
error[E0277]: a list modifier can't take a column of type `String`
   --> src/admin/resources/customers.rs:6:40
    |
  6 |         Select::new(Customer::country).multiple(),
    |                                        ^^^^^^^^ this column isn't a list
    |
    = help: the trait `halogen::form::List` is not implemented for `String`
    = note: `Select::multiple`, `CheckboxList::new`, `FileUpload::reorderable`, `TextColumn::list`, `ImageColumn::stacked` and `count_gt` take a list column, such as `Json<Vec<String>>`; drop them to show one value
```

</details>

Halogen checks the options' values as the panel boots. A string among the options of a numeric discount stops it with “the option `ten` of the `discount` select isn't a value of its column”.

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Declared choices](#options-1) | `options` | `(value, label)` pairs | Supplies ordered choices. |
| [Enum choices](#enum_options) | `enum_options` | | Reads the choices from an enum. |
| [Grouped choices](#option_groups) | `option_groups` | `(heading, options)` pairs | Sorts the choices under headings. |
| [Boolean choices](#boolean) | `boolean` | | Chooses yes or no. |
| [Dependent choices](#options_with) | `options_with` | Other fields, `Fn(values) -> Future` | Loads the options for the parents' values. |
| [Remote search](#search_results_with) | `search_results_with` | `Fn(String) -> Future` | Searches on the server. |
| [Selected labels](#option_label_with) | `option_label_with` | `Fn(value) -> Future` | Labels the chosen values. |
| [Initial value](#default) | `default` | A value of the column | Starts with a choice. |
| [Initial value from the user](#default_with) | `default_with` | `Fn(&User) -> V` | Starts with the user's choice. |
| [Multiple selection](#multiple) | `multiple` | | Allows several choices. |
| [Minimum count](#min_items) | `min_items` | `u32` | Requires a minimum count. |
| [Maximum count](#max_items) | `max_items` | `u32` | Limits the count. |
| [Stored order](#reorderable) | `reorderable` | | Lets the user order the choices. |
| [Processing limit](#max_items_for_processing) | `max_items_for_processing` | `usize` | Caps the work of one request. |
| [Unbounded processing](#without_max_items_for_processing) | `without_max_items_for_processing` | | Removes the processing limit. |
| [Choices used by siblings](#distinct_sibling_options) | `distinct_sibling_options` | | Refuses a duplicate across items. |
| [Search input](#searchable) | `searchable` | | Filters by label. |
| [Search delay](#search_debounce) | `search_debounce` | `impl Into<ZonedDateTimeArithmetic>` | Delays the server's search. |
| [Option descriptions](#descriptions) | `descriptions` | `(value, text)` pairs | Explains options. |
| [Option icons](#icons) | `icons` | `(value, Icon)` pairs | Shows an icon for each choice. |
| [Unavailable choices](#disabled_options_with) | `disabled_options_with` | `Fn(&str) -> bool` | Blocks matching options. |
| [Initial loading text](#loading_message) | `loading_message` | `impl Into<Label>` | Describes the first load. |
| [Search progress text](#searching_message) | `searching_message` | `impl Into<Label>` | Shows that a search runs. |
| [No matching choices](#no_search_results_message) | `no_search_results_message` | `impl Into<Label>` | Explains an empty search. |
| [Empty choice list](#no_options_message) | `no_options_message` | `impl Into<Label>` | Explains an empty list. |
| [Search invitation](#search_prompt) | `search_prompt` | `impl Into<Label>` | Invites a search. |
| [Clearing a choice](#without_selectable_placeholder) | `without_selectable_placeholder` | | Removes the clearing controls. |
| [Opening side](#position) | `position` | `SelectPosition` | Chooses the side the menu opens on. |
| [Single-line labels](#without_option_label_wrapping) | `without_option_label_wrapping` | | Keeps labels to one line. |
| [Leading text](#prefix) | `prefix` | `impl Into<Label>` | Adds text before the control. |
| [Trailing text](#suffix) | `suffix` | `impl Into<Label>` | Adds text after the control. |
| [Leading icon](#prefix_icon) | `prefix_icon` | `Icon` | Shows an icon before the control. |
| [Trailing icon](#suffix_icon) | `suffix_icon` | `Icon` | Shows an icon after the control. |

A `Label` is words or a [catalog key](../panels/languages.md#label-your-own-fields-from-a-catalog). [Field basics](field-basics.md) covers the options that every field shares, and [Relationship selects](relationship-select.md) the choices of related records.

## Options and values

A select has one source of options. Each value decodes as the column's type, or as its items' type on a list column. A second source or a repeated value stops the boot.

### Declared choices [#options-1]

`Select::options` takes ordered value and label pairs. The order form offers three statuses, each labelled with what happens next.

::include[../../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/3]{meta='preview="A Status select showing With the carrier for the shipped order."'}

[`options` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.options)

### Enum choices [#enum_options]

`enum_options` offers every status. The enum's declaration order and its `HasLabel` make the menu, and the form writes each value's serde name.

::include[../../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/4]{meta='preview="A Status select showing Shipped, the label the order status enum gives order 10263."'}

[`enum_options` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.enum_options)

### Grouped choices [#option_groups]

The customer's countries sit under **North America** and **Europe**. A heading, like an option's label, is words or a [catalog's key](../panels/languages.md#label-your-own-fields-from-a-catalog), which reads in the request's locale. A value is one option across the groups, and options without a group come first.

::include[../../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/5]{meta='title="src/admin/resources/customers.rs"'}

[`option_groups` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.option_groups)

### Boolean choices [#boolean]

`boolean` offers **Yes** and **No** for `Product::featured`, from the catalog's `values.true` and `values.false` in the request's locale.

::include[../../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/6]{meta='preview="A Featured select showing Yes for the Aria Wireless Headphones."'}

[`boolean` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.boolean)

### Dependent choices [#options_with]

`options_with` runs an async callback when its parent, or one of a tuple of up to four parents, changes. An empty parent gives no options, and a save checks the choice against the parents it submits. [Dependent options](dependent-options.md) covers the pattern.

[`options_with` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.options_with)

### Remote search [#search_results_with]

`search_results_with` sends the typed text to an async function on the server. Here `countries_matching` searches eight names whatever their case and returns at most 50 pairs, and `shipping_country` labels one chosen value.

::include[../../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/7]{meta='title="src/admin/resources/orders.rs"'}

A remote search needs `option_label_with`. Without it, beside static options, or with disabled options, the boot stops.

[`search_results_with` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.search_results_with)

### Selected labels [#option_label_with]

The Edit page labels the stored value before the user searches. A save runs the same callback, and a value that it answers with `None` fails validation. This order form keeps the country's value and shows its label in capitals.

::include[../../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/8]{meta='title="src/admin/resources/orders.rs"'}

A relationship's [label callback](relationship-select.md#option_label_with) takes the related record.

[`option_label_with` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.option_label_with)

### Initial value [#default]

The customer form starts with `Newsletter::NewArrivals` chosen. A create that leaves the field out writes that value, and the Edit page reads the stored list.

::include[../../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/9]{meta='title="src/admin/resources/customers.rs"'}

[`default` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.default)

### Initial value from the user [#default_with]

Import `User` beside `OrderStatus`. The callback starts an admin at Processing and the staff at Pending. A value that the column can't take is a server error when the page opens.

::include[../../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/10]{meta='title="src/admin/resources/orders.rs"'}

[`default_with` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.default_with)

## Several values

A list column takes several choices. A submission of more than 500 items answers `422` before any item is checked.

### Multiple selection [#multiple]

`multiple` states on the customer form that the subscriptions are a list. The type of `Customer::newsletters` already allows several values.

::include[../../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/11]{meta='preview="A Newsletters select holding New arrivals and Offers."'}

[`multiple` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.multiple)

### Minimum count [#min_items]

`min_items` checks a list that isn't empty. Add `required` to refuse an empty one.

[`min_items` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.min_items)

### Maximum count [#max_items]

This newsletter field takes one or two choices when filled. The control offers no third, and the server refuses a longer list.

::include[../../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/12]{meta='title="src/admin/resources/customers.rs"'}

[`max_items` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.max_items)

### Stored order [#reorderable]

`reorderable` lists the chosen newsletters below the input with buttons that move them, and a save keeps that order. A many-to-many join table holds no order.

::include[../../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/13]{meta='preview="A Newsletters select holding New arrivals and Offers, listed again below in order with move up and move down buttons."'}

[`reorderable` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.reorderable)

### Processing limit [#max_items_for_processing]

`max_items_for_processing` bounds the work before the values are checked one by one. `max_items` is the count that the user sees.

[`max_items_for_processing` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.max_items_for_processing)

### Unbounded processing [#without_max_items_for_processing]

`without_max_items_for_processing` removes the early cap. Keep a limit where a request must bound the work of each item.

[`without_max_items_for_processing` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.without_max_items_for_processing)

### Choices used by siblings [#distinct_sibling_options]

`distinct_sibling_options`, inside a [repeater](repeater.md), disables the choices that the other items hold. It adds the `distinct` rule, so the server reports the later duplicate on save.

[`distinct_sibling_options` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.distinct_sibling_options)

## Searching

The browser filters static options. A relationship and a remote callback search on the server.

### Search input [#searchable]

`searchable` lets the user filter the form's `COUNTRIES` by label.

::include[../../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/14]{meta='title="src/admin/resources/customers.rs"'}

[`searchable` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.searchable)

### Search delay [#search_debounce]

`search_debounce` waits for a pause in the typing before the server searches. It takes a length of time, such as a `std::time::Duration`, or `500.milliseconds()` with `laravel::time::ToSpan` imported. The order form waits half a second before it looks up customers.

::include[../../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/15]{meta='title="src/admin/resources/orders.rs"'}

[`search_debounce` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.search_debounce)

## Describing options

`descriptions` and `icons` name options by value, before or after the options themselves. A value that no option holds stops the boot:

```text
CustomerResource: `newsletters` gives a description to `weekly`, which none of its options holds: add the option, or drop the value
```

### Option descriptions [#descriptions]

`Newsletter::descriptions` adds text below the label of each subscription it describes.

::include[../../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/16]{meta='title="src/admin/resources/customers.rs"'}

[`descriptions` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.descriptions)

### Option icons [#icons]

Import `HasIcon` to show `OrderStatus::icons` before the status labels.

::include[../../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/17]{meta='title="src/admin/resources/orders.rs"'}

[`icons` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.icons)

### Unavailable choices [#disabled_options_with]

Delivery confirmation belongs to the carrier. `disabled_options_with` checks each status's value as a `&str`, and a match shows the choice but refuses it, in the browser and on save.

::include[../../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/18]{meta='title="src/admin/resources/orders.rs"'}

[`disabled_options_with` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.disabled_options_with)

## Messages

A select's own messages replace the catalog's wording, to tell the user what to do next. Each is a `Label`, so a key of your own catalog reads in the request's locale.

### Initial loading text [#loading_message]

`loading_message` shows while the first options load.

[`loading_message` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.loading_message)

### Search progress text [#searching_message]

`searching_message` shows while the server searches.

[`searching_message` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.searching_message)

### No matching choices [#no_search_results_message]

When a lookup finds no customer, `no_search_results_message` sends the team to **Customers**.

::include[../../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/19]{meta='title="src/admin/resources/orders.rs"'}

[`no_search_results_message` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.no_search_results_message)

### Empty choice list [#no_options_message]

`no_options_message` explains why the list is empty before any search.

[`no_options_message` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.no_options_message)

### Search invitation [#search_prompt]

`search_prompt` tells the user what to type while the search box is blank.

[`search_prompt` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.search_prompt)

## Look

These options change what the user sees, and the stored values stay the same.

### Clearing a choice [#without_selectable_placeholder]

`without_selectable_placeholder` hides the empty option and the clear button. Add `required` for the server to insist on a choice.

[`without_selectable_placeholder` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.without_selectable_placeholder)

### Opening side [#position]

The menu opens below the control, and above when there is no room. `SelectPosition::Top` opens the country menu above, and `Bottom` below.

::include[../../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/20]{meta='title="src/admin/resources/customers.rs"'}

[`position` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.position)

### Single-line labels [#without_option_label_wrapping]

A long label wraps. `without_option_label_wrapping` cuts it to one line.

[`without_option_label_wrapping` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.without_option_label_wrapping)

### Leading text [#prefix]

The customer form puts **Discount** before the numeric choices, and writes the chosen number.

::include[../../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/21]{meta='preview="A Discount select showing 10 with Discount text before the control."'}

[`prefix` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.prefix)

### Trailing text [#suffix]

**% off** after the same choices shows the unit.

::include[../../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/22]{meta='preview="A Discount select on 10 with a % off add-on after it."'}

[`suffix` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.suffix)

### Leading icon [#prefix_icon]

`prefix_icon` draws `halogen::Icon::Truck` before the order's status, after any leading text.

::include[../../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/23]{meta='preview="A Status select showing Shipped with a truck icon before the control."'}

[`prefix_icon` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.prefix_icon)

### Trailing icon [#suffix_icon]

`suffix_icon` puts the truck after the status, before any trailing text.

::include[../../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/24]{meta='preview="A Status select showing Shipped with a truck icon after the control."'}

[`suffix_icon` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.suffix_icon)

## Testing

With the five-country select on the registered resource, this [test](../testing/forms.md) submits **Atlantis** as the staff. It checks the `country` error, and that no customer with that email exists.

::include[../../../rust/examples/shop/docs/forms-fields/tests/samples/select.rs#forms/select/25]{meta='title="tests/customers.rs"'}

## See also

- Reference: [Relationship selects](relationship-select.md)
- How-to: [Validate input](validation.md)
- Reference: [Field basics](field-basics.md)
- Testing: [Test forms](../testing/forms.md)
