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

Use `Select` to display labels while keeping the corresponding values in a model column. A single choice writes a scalar. Multiple choices write a list.

## Usage

`CustomerResource::form` uses two selects. Country searches the five names in `COUNTRIES` and requires one. Newsletters accepts several values. Import `HasOptions` and `HasDescription` for the enum's labels and explanations.

::include[../../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/1]{meta='title="src/admin/resources/customers.rs" preview="A customer’s form with a searchable country select on United States and a multiple select of newsletters with two chosen."'}

**Binds to:** a scalar such as a string, number or enum, or a list such as `Json<Vec<String>>`. Either can be nullable.

**Compiles only on:** list columns for `multiple`, count rules and `reorderable`. `enum_options` needs `HasOptions`. A single country can't take a list modifier.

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

Halogen checks the option values at boot. For example, a string supplied for a numeric discount can produce “the option `ten` of the `discount` select isn't a value of its column”.

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Declared choices](#options-1) | `options` | `(value, label)` pairs | Supply ordered choices. |
| [Enum choices](#enum_options) | `enum_options` | | Read choices from an enum. |
| [Grouped choices](#option_groups) | `option_groups` | `(heading, options)` pairs | Organize choices under headings. |
| [Boolean choices](#boolean) | `boolean` | | Choose yes or no. |
| [Dependent choices](#options_with) | `options_with` | other fields, `Fn(values) -> Future` | Load options for parent values. |
| [Remote search](#search_results_with) | `search_results_with` | `Fn(String) -> Future` | Search on the server. |
| [Selected labels](#option_label_with) | `option_label_with` | `Fn(value) -> Future` | Resolve selected values. |
| [Initial value](#default) | `default` | a value of the column | Preselect a value. |
| [Initial value from the user](#default_with) | `default_with` | `Fn(&User) -> V` | Compute a starting selection. |
| [Multiple selection](#multiple) | `multiple` | | Allow several selections. |
| [Minimum count](#min_items) | `min_items` | `u32` | Require a minimum count. |
| [Maximum count](#max_items) | `max_items` | `u32` | Limit the selection. |
| [Stored order](#reorderable) | `reorderable` | | Let users order selections. |
| [Processing limit](#max_items_for_processing) | `max_items_for_processing` | `usize` | Cap per-request work. |
| [Unbounded processing](#without_max_items_for_processing) | `without_max_items_for_processing` | | Remove the processing limit. |
| [Choices used by siblings](#distinct_sibling_options) | `distinct_sibling_options` | | Prevent duplicates across items. |
| [Search input](#searchable) | `searchable` | | Filter by label. |
| [Search delay](#search_debounce) | `search_debounce` | `impl Into<ZonedDateTimeArithmetic>` | Delay server requests. |
| [Option descriptions](#descriptions) | `descriptions` | `(value, text)` pairs | Explain options. |
| [Option icons](#icons) | `icons` | `(value, Icon)` pairs | Show an icon per choice. |
| [Unavailable choices](#disabled_options_with) | `disabled_options_with` | `Fn(&str) -> bool` | Block matching options. |
| [Initial loading text](#loading_message) | `loading_message` | `impl Into<Label>` | Describe the first load. |
| [Search progress text](#searching_message) | `searching_message` | `impl Into<Label>` | Indicate search progress. |
| [No matching choices](#no_search_results_message) | `no_search_results_message` | `impl Into<Label>` | Explain an empty search. |
| [Empty choice list](#no_options_message) | `no_options_message` | `impl Into<Label>` | Explain an empty list. |
| [Search invitation](#search_prompt) | `search_prompt` | `impl Into<Label>` | Invite a search. |
| [Clearing a choice](#without_selectable_placeholder) | `without_selectable_placeholder` | | Remove clearing controls. |
| [Opening side](#position) | `position` | `SelectPosition` | Choose the opening side. |
| [Single-line labels](#without_option_label_wrapping) | `without_option_label_wrapping` | | Keep labels to one line. |
| [Leading text](#prefix) | `prefix` | `impl Into<Label>` | Add leading text. |
| [Trailing text](#suffix) | `suffix` | `impl Into<Label>` | Add trailing text. |
| [Leading icon](#prefix_icon) | `prefix_icon` | `Icon` | Show a leading icon. |
| [Trailing icon](#suffix_icon) | `suffix_icon` | `Icon` | Show a trailing icon. |

A `Label` is words or a [catalog key](../panels/languages.md#label-your-own-fields-from-a-catalog). See [Field basics](field-basics.md) for shared options and [Relationship selects](relationship-select.md) for choices backed by records.

## Options and values

Use a single source. Each value must decode as the column type or the type of a list item. A second source or repeated value stops boot.

### Declared choices [#options-1]

Give `Select::options` ordered value and label pairs. The order form can offer three statuses with labels describing what happens next.

::include[../../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/3]{meta='preview="A Status select showing With the carrier for the shipped order."'}

[`options` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.options)

### Enum choices [#enum_options]

To offer every status, use `enum_options`. The enum's declaration order and `HasLabel` determine the menu. The stored value follows its serde name.

::include[../../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/4]{meta='preview="A Status select showing Shipped, the label the order status enum gives order 10263."'}

[`enum_options` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.enum_options)

### Grouped choices [#option_groups]

Group the customer countries under **North America** and **Europe**. A value must be unique across groups. Ungrouped options come first.

::include[../../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/5]{meta='title="src/admin/resources/customers.rs"'}

[`option_groups` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.option_groups)

### Boolean choices [#boolean]

`boolean` offers **Yes** and **No** for `Product::featured`. The catalog supplies `values.true` and `values.false` in the request locale.

::include[../../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/6]{meta='preview="A Featured select showing Yes for the Aria Wireless Headphones."'}

[`boolean` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.boolean)

### Dependent choices [#options_with]

`options_with` runs an async callback when one parent or a tuple of up to four parents changes. An empty parent gives no options. Save checks the choice against the submitted parents. See [Dependent options](dependent-options.md).

[`options_with` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.options_with)

### Remote search [#search_results_with]

`search_results_with` sends the search text to an async function on the server. Here `countries_matching` searches eight names without regard to case and limits results to 50 pairs. `shipping_country` resolves one selected value.

::include[../../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/7]{meta='title="src/admin/resources/orders.rs"'}

A remote search needs `option_label_with`. Omitting it, declaring static options too or disabling individual options stops boot.

[`search_results_with` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.search_results_with)

### Selected labels [#option_label_with]

Edit resolves the stored value before the user searches. On save, the same callback must return `Some(label)` or the field fails validation. This order form keeps the country value and prints its label in capitals.

::include[../../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/8]{meta='title="src/admin/resources/orders.rs"'}

For a relationship, the [label callback](relationship-select.md#option_label_with) takes the related record.

[`option_label_with` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.option_label_with)

### Initial value [#default]

Start the customer form with `Newsletter::NewArrivals` selected. An omitted writable selection gets that default on Create. Edit reads the existing list.

::include[../../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/9]{meta='title="src/admin/resources/customers.rs"'}

[`default` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.default)

### Initial value from the user [#default_with]

Import `User` alongside `OrderStatus`. The callback starts admins at Processing and staff at Pending. An incompatible result causes a server error.

::include[../../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/10]{meta='title="src/admin/resources/orders.rs"'}

[`default_with` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.default_with)

## Several values

A list column accepts several choices. By default, a submission over 500 items returns `422` before individual checks run.

### Multiple selection [#multiple]

This customer form uses `multiple` to make the list of subscriptions explicit. The type of `Customer::newsletters` already permits several values.

::include[../../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/11]{meta='preview="A Newsletters select holding New arrivals and Offers."'}

[`multiple` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.multiple)

### Minimum count [#min_items]

`min_items` checks a nonempty selection. Add `required` to refuse an empty list.

[`min_items` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.min_items)

### Maximum count [#max_items]

This newsletter field accepts one or two choices when filled. The control stops offering additions at two and the server rejects a longer list.

::include[../../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/12]{meta='title="src/admin/resources/customers.rs"'}

[`max_items` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.max_items)

### Stored order [#reorderable]

`reorderable` shows the selected newsletters below the input with movement buttons. Saving keeps the chosen order. A many-to-many join table has no such order.

::include[../../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/13]{meta='preview="A Newsletters select holding New arrivals and Offers, listed again below in order with move up and move down buttons."'}

[`reorderable` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.reorderable)

### Processing limit [#max_items_for_processing]

Set `max_items_for_processing` to bound work before checking individual values. Use `max_items` for the count the user sees.

[`max_items_for_processing` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.max_items_for_processing)

### Unbounded processing [#without_max_items_for_processing]

`without_max_items_for_processing` removes the early cap. Keep a finite limit when a request must bound per-item work.

[`without_max_items_for_processing` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.without_max_items_for_processing)

### Choices used by siblings [#distinct_sibling_options]

Call `distinct_sibling_options` inside a [repeater](repeater.md) to disable choices taken by other items. The field adds the `distinct` rule so the server reports the later duplicate on save.

[`distinct_sibling_options` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.distinct_sibling_options)

## Searching

Static options filter in the browser. Relationships and remote callbacks search on the server.

### Search input [#searchable]

`searchable` lets the user filter the opening form's `COUNTRIES` by label.

::include[../../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/14]{meta='title="src/admin/resources/customers.rs"'}

[`searchable` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.searchable)

### Search delay [#search_debounce]

`search_debounce` waits for a pause in the typing before the server searches. It takes a length of time, such as a `std::time::Duration` or `500.milliseconds()` with `laravel::time::ToSpan` imported. In an order form, wait half a second before looking up customers.

::include[../../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/15]{meta='title="src/admin/resources/orders.rs"'}

[`search_debounce` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.search_debounce)

## Describing options

Declare choices first. An icon or description for an unknown option stops boot.

### Option descriptions [#descriptions]

`Newsletter::descriptions` adds supporting text below each matching subscription label.

::include[../../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/16]{meta='title="src/admin/resources/customers.rs"'}

[`descriptions` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.descriptions)

### Option icons [#icons]

Import `HasIcon` to display `OrderStatus::icons` before the status labels.

::include[../../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/17]{meta='title="src/admin/resources/orders.rs"'}

[`icons` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.icons)

### Unavailable choices [#disabled_options_with]

Reserve delivery confirmation for the carrier. `disabled_options_with` checks each serialized status as `&str`. A match leaves the choice visible but prevents selection and submission.

::include[../../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/18]{meta='title="src/admin/resources/orders.rs"'}

[`disabled_options_with` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.disabled_options_with)

## Messages

Override the catalog wording on a single select to tell the user what to do next. Each message is a `Label`, so a key of your own catalog reads in the request's locale.

### Initial loading text [#loading_message]

`loading_message` covers the wait for the first set of options.

[`loading_message` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.loading_message)

### Search progress text [#searching_message]

`searching_message` appears while the server handles a search.

[`searching_message` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.searching_message)

### No matching choices [#no_search_results_message]

If a lookup finds no customer, use `no_search_results_message` to direct the team to **Customers**.

::include[../../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/19]{meta='title="src/admin/resources/orders.rs"'}

[`no_search_results_message` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.no_search_results_message)

### Empty choice list [#no_options_message]

`no_options_message` explains why the list has no choices even before a search.

[`no_options_message` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.no_options_message)

### Search invitation [#search_prompt]

`search_prompt` tells users what to type while the search box is blank.

[`search_prompt` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.search_prompt)

## Look

Presentation settings leave the stored values intact.

### Clearing a choice [#without_selectable_placeholder]

`without_selectable_placeholder` hides the empty option and clear button. Add `required` to enforce a choice on the server.

[`without_selectable_placeholder` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.without_selectable_placeholder)

### Opening side [#position]

The menu normally opens below and moves above if space runs out. Choose `SelectPosition::Top` for this country menu or `Bottom` for the opposite side.

::include[../../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/20]{meta='title="src/admin/resources/customers.rs"'}

[`position` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.position)

### Single-line labels [#without_option_label_wrapping]

Long labels wrap by default. `without_option_label_wrapping` truncates them to one line.

[`without_option_label_wrapping` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.without_option_label_wrapping)

### Leading text [#prefix]

This customer form labels the numeric choices with a **Discount** prefix. The form writes the selected number.

::include[../../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/21]{meta='preview="A Discount select showing 10 with Discount text before the control."'}

[`prefix` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.prefix)

### Trailing text [#suffix]

Place **% off** after the same choices to show the unit.

::include[../../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/22]{meta='preview="A Discount select on 10 with a % off add-on after it."'}

[`suffix` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.suffix)

### Leading icon [#prefix_icon]

`prefix_icon` draws `halogen::Icon::Truck` before the order status and after any leading text.

::include[../../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/23]{meta='preview="A Status select showing Shipped with a truck icon before the control."'}

[`prefix_icon` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.prefix_icon)

### Trailing icon [#suffix_icon]

`suffix_icon` puts the truck after the status and before any trailing text.

::include[../../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/24]{meta='preview="A Status select showing Shipped with a truck icon after the control."'}

[`suffix_icon` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.suffix_icon)

## Testing

With the five-country select on the registered resource, this [test](../testing/forms.md) submits **Atlantis** as staff. It checks the `country` error and confirms that no customer with that email was created.

::include[../../../rust/examples/shop/docs/forms-fields/tests/samples/select.rs#forms/select/25]{meta='title="tests/customers.rs"'}

## See also

- Reference: [Relationship selects](relationship-select.md)
- How-to: [Validate input](validation.md)
- Reference: [Field basics](field-basics.md)
- Testing: [Test forms](../testing/forms.md)
