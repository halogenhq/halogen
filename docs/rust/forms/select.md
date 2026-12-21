---
title: Select
description: Offer fixed, enum, grouped, dependent or searched choices, or a standard's codes, and write one value or a list to a model column.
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

`Select` offers labelled choices and writes the chosen value to a model column: one value on a scalar column, several on a list column.

## Usage

`CustomerResource::form` has two selects. **Country** offers the five names in `COUNTRIES`, filters them as the user types and requires one. **Newsletters** takes several values, with a line of text under each. `HasOptions` gives the `Newsletter` enum's options and `HasDescription` their descriptions.

::include[../../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/1]{meta='title="src/admin/resources/customers.rs" preview="A customer’s form with a searchable country select on United States and a multiple select of newsletters with two chosen."'}

**Binds to:** a scalar column, such as text, a number or an enum, or a list column, such as `Json<Vec<String>>`. Either may be an `Option`.

**Compiles only on:** a list column for `multiple`, `min_items`, `max_items`, `reorderable` and the processing limit, a column whose type implements `HasOptions`, or a list of one, for `enum_options`, a `bool` column for `boolean`, and a column of text for the [codes of a standard](#codes-of-a-standard). A single country takes no list setter:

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

Each option's value must decode as the column's type, or as its items' type on a list column. A value that doesn't panics as the panel boots. A text among the options of the numeric `discount` column stops it with “the option `ten` of the `discount` select isn't a value of its column”.

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Declared choices](#options-1) | `options` | `(value, label)` pairs | Adds choices in order. |
| [Enum choices](#enum_options) | `enum_options` | Nothing | Adds each value of an enum. |
| [Grouped choices](#option_groups) | `option_groups` | `(heading, options)` pairs | Adds choices under headings. |
| [Boolean choices](#boolean) | `boolean` | Nothing | Offers yes and no. |
| [Dependent choices](#options_with) | `options_with` | Other fields, `Fn(values) -> Future` | Loads the choices for the parents' values. |
| [Remote search](#search_results_with) | `search_results_with` | `Fn(String) -> Future` | Finds the choices on the server as the user types. |
| [Selected labels](#option_label_with) | `option_label_with` | `Fn(value) -> Future` | Labels the chosen values of a remote search. |
| [Time zones](#time_zone) | `Select::time_zone` | A column | Offers the IANA time zones. |
| [Countries](#country) | `Select::country` | A column | Offers the countries of ISO 3166-1. |
| [Currencies](#currency) | `Select::currency` | A column | Offers the currencies of ISO 4217. |
| [Languages](#language) | `Select::language` | A column | Offers the languages of BCP 47. |
| [Some of the codes](#only) | `only` | Codes | Offers these codes alone. |
| [Codes at the top](#preferred) | `preferred` | Codes | Shows these codes before the others. |
| [Default](#default) | `default` | A value of the column | Starts the Create page with a choice. |
| [Default for the user](#default_with) | `default_with` | `Fn(&User) -> V` | Starts the Create page with the user's choice. |
| [Multiple selection](#multiple) | `multiple` | Nothing | States that the select takes several values. |
| [Minimum count](#min_items) | `min_items` | `u32` | Requires a number of choices. |
| [Maximum count](#max_items) | `max_items` | `u32` | Limits the number of choices. |
| [Stored order](#reorderable) | `reorderable` | Nothing | Lets the user order the choices. |
| [Processing limit](#max_items_for_processing) | `max_items_for_processing` | `usize` | Caps the values that one request may send. |
| [Unbounded processing](#without_max_items_for_processing) | `without_max_items_for_processing` | Nothing | Removes the processing limit. |
| [Choices used by siblings](#distinct_sibling_options) | `distinct_sibling_options` | Nothing | Refuses a choice that another item holds. |
| [Search input](#searchable) | `searchable` | Nothing | Filters the choices by label. |
| [Search delay](#search_debounce) | `search_debounce` | A length of time | Waits for a pause before the server searches. |
| [Option descriptions](#descriptions) | `descriptions` | `(value, text)` pairs, the text as words or a catalog key | Puts text under some options. |
| [Option icons](#icons) | `icons` | `(value, Icon)` pairs | Puts an icon before some options. |
| [Unavailable choices](#disabled_options_with) | `disabled_options_with` | `Fn(&str) -> bool` | Shows some options and refuses them. |
| [Initial loading text](#loading_message) | `loading_message` | `impl Into<Label>` | Shows while the first options load. |
| [Search progress text](#searching_message) | `searching_message` | `impl Into<Label>` | Shows while a search runs. |
| [No matching choices](#no_search_results_message) | `no_search_results_message` | `impl Into<Label>` | Shows when a search finds nothing. |
| [Empty choice list](#no_options_message) | `no_options_message` | `impl Into<Label>` | Shows when there is no option. |
| [Search invitation](#search_prompt) | `search_prompt` | `impl Into<Label>` | Shows while the search is empty. |
| [Clearing a choice](#without_selectable_placeholder) | `without_selectable_placeholder` | Nothing | Removes the empty option and the clear button. |
| [Opening side](#position) | `position` | `SelectPosition` | Sets the side that the list opens on. |
| [Single-line labels](#without_option_label_wrapping) | `without_option_label_wrapping` | Nothing | Cuts long labels to one line. |
| [Leading text](#prefix) | `prefix` | `impl Into<Label>` | Puts text before the control. |
| [Trailing text](#suffix) | `suffix` | `impl Into<Label>` | Puts text after the control. |
| [Leading icon](#prefix_icon) | `prefix_icon` | `Icon` | Puts an icon before the control. |
| [Trailing icon](#suffix_icon) | `suffix_icon` | `Icon` | Puts an icon after the control. |

A `Label` is words or a [catalog's key](../../panels/languages.md#label-your-own-fields-from-a-catalog), which reads in the request's locale. [Field basics](field-basics.md) covers the options that every field shares, and [Relationship selects](relationship-select.md) the choices of related records.

## Options and values

A select takes its options from one kind of source: fixed options from `options`, `enum_options` and `option_groups`, or else `boolean`, `options_with` or `search_results_with` alone. The [codes of a standard](#codes-of-a-standard) have constructors of their own. Each call that gives fixed options adds them after those of the calls before it, and the groups of `option_groups` follow the options without a group. A second kind of source beside the first panics as the panel boots, and so does a value that two options share. A save accepts only the values of the options, and any other value is a field error.

A select that names no source of options fails the boot, since no save could choose a value:

```text
CustomerResource: `country` names no source of options: give it one with `options`, `enum_options`, `option_groups`, `boolean`, `options_with` or `search_results_with`
```

A source that gives no option boots, such as `options` over an empty list or a function whose query finds nothing that day, and a save then chooses no value.

### Declared choices [#options-1]

`Select::options` takes `(value, label)` pairs and adds them in that order. A value serializes to a string or a number of the column's type, and a label is words or a catalog's key. This order form offers three statuses, each labelled with what happens next.

::include[../../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/3]{meta='preview="A Status select showing With the carrier for the shipped order."'}

[`options` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.options)

### Enum choices [#enum_options]

`enum_options` adds each value of a type that implements `HasOptions`, in the enum's order, labelled by its `HasLabel`, which gives words or a catalog's key. The form writes each value's serde name, such as `shipped`, which stays the same when its label changes. Here it offers every order status.

::include[../../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/4]{meta='preview="A Status select showing Shipped, the label the order status enum gives order 10263."'}

[`enum_options` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.enum_options)

### Grouped choices [#option_groups]

`option_groups` takes `(heading, options)` pairs, each group's options as `options` takes them. A heading, like an option's label, is words or a catalog's key, which reads in the request's locale. The customer's countries sit under **North America** and **Europe**. A value is one option across all the groups, and the options without a group come first.

::include[../../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/5]{meta='title="src/admin/resources/customers.rs"'}

[`option_groups` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.option_groups)

### Boolean choices [#boolean]

`boolean` offers **Yes** and **No** for `Product::featured`, the catalog's `values.true` and `values.false` in the request's locale. It writes a boolean and takes no other options. For labels of your own, write `options([(true, "Open"), (false, "Closed")])`.

::include[../../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/6]{meta='preview="A Featured select showing Yes for the Aria Wireless Headphones."'}

[`boolean` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.boolean)

### Dependent choices [#options_with]

`options_with` takes another field's column, or a tuple of two to four columns, and an async function of their values that returns `(value, label)` pairs. A parent column holds text, a number, a boolean, a date or a timestamp, or an `Option` of one. The function runs on the server, so it may query the database, and its labels are words that it writes in the request's locale.

The page loads the options from the panel's field-options endpoint, and again a moment after a parent's value changes. It drops a choice that the reloaded options don't hold. While a parent has no value, such as `null` or empty text, there are no options and the function doesn't run. A parent that is the select's own column panics as the panel boots.

A save accepts only the options of the parents' values that it writes, or of the record's when an edit leaves a parent out. [Make options follow other fields](dependent-options.md) walks through a country and its regions.

[`options_with` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.options_with)

### Remote search [#search_results_with]

`search_results_with` sends the typed text to an async function on the server, which returns the matching `(value, label)` pairs and makes the select searchable. Here `countries_matching` searches eight names whatever their case and returns at most 50 pairs. `shipping_country` labels a chosen value.

::include[../../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/7]{meta='title="src/admin/resources/orders.rs"'}

A remote search needs `option_label_with`, without which the panel fails to boot:

```text
OrderResource: `shipping_country` finds its options with `search_results_with` and labels none of its values: add `option_label_with(..)`, which labels the record's values and checks a save's
```

It panics when another source of options or `disabled_options_with` comes before it.

[`search_results_with` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.search_results_with)

### Selected labels [#option_label_with]

`option_label_with` exists only after `search_results_with`. It takes an async function of a chosen value, as the column or a list's item holds it, which returns its label or `None`. The Edit page labels the stored value with it before the user searches. A save that changes the value runs it too, and a value that it answers with `None` is a field error. This order form keeps the country's value and shows its label in capitals.

::include[../../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/8]{meta='title="src/admin/resources/orders.rs"'}

A relationship's [label callback](relationship-select.md#option_label_with) takes the related record instead.

[`option_label_with` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.option_label_with)

### Default [#default]

`default` sets the choice that the Create page starts with, and a create that leaves the field out writes it. On a list column it takes a list. The customer form starts with `Newsletter::NewArrivals` chosen, and the Edit page reads the stored list. A value that the column can't take panics as the panel boots. One that no fixed option holds, or that `disabled_options_with` disables, fails the boot.

::include[../../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/9]{meta='title="src/admin/resources/customers.rs"'}

[`default` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.default)

### Default for the user [#default_with]

`default_with` takes a function of the user who opens the Create page, and a create that leaves the field out writes its value too. Here an admin starts at **Processing** and the staff at **Pending**. A value that the column can't take is a server error when the page opens. A create checks the value against the options, as it checks one that the user chose.

::include[../../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/10]{meta='title="src/admin/resources/orders.rs"'}

[`default_with` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.default_with)

## Codes of a standard

Four constructors offer the codes of a standard: `Select::time_zone`, `country`, `currency` and `language`. Each writes the code and shows its name in the viewer's language, and the search finds a code by that name. The names come from the browser, which shows a code that it has no name for as it is. A save takes only the codes of the standard, spelled as it spells them, so `vn` is a field error where `VN` is a country.

The column holds text, or a list of text to choose several, and any other doesn't compile. The select offers nothing but codes, so `options` and the other sources don't compile on it. A column or an entry shows the same names with its [name formatters](../tables/text-formatting.md#country_name).

### Time zones [#time_zone]

`time_zone` writes a name of the IANA database, such as `Europe/Madrid`, and shows it with its offset from UTC. Here it chooses the zone that one of the team works in.

::include[../../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/time-zone]

The list holds the zones of places, and `UTC`. A save also takes another name of one of them, such as `Asia/Saigon`, the former name of `Asia/Ho_Chi_Minh`, which a browser may report as its own. It refuses a fixed offset, such as `Etc/GMT+5`.

[`time_zone` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.time_zone)

### Countries [#country]

`country` writes a two-letter code of ISO 3166-1. A customer whose country is `US` lives in the **United States** for a viewer in English, and in **Estados Unidos** in Spanish.

::include[../../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/country]{meta='preview="A required Country select showing United States."'}

[`country` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.country)

### Currencies [#currency]

`currency` writes a three-letter code of ISO 4217 and shows its name with the code, such as **US Dollar (USD)**. It leaves out the codes of funds, precious metals and tests.

[`currency` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.currency)

### Languages [#language]

`language` writes a BCP 47 tag, and offers each language that has a two-letter code. For any other tag, such as `pt-BR` or `fil`, name the languages with [`only`](#only). Its language must be in the IANA registry, so `xx` fails the boot.

[`language` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.language)

### Some of the codes [#only]

`only` offers the codes that it names, in the order of their names, and a save takes no other. The list is short, so it has no search input unless `searchable` adds one. The team chooses between two languages here.

::include[../../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/only]{meta='preview="A Locale select showing Spanish."'}

A code that isn't the standard's fails the boot, and so does one that `only` names twice:

```text
UserResource: `locale` offers `es_ES`, which isn't a BCP 47 language tag
```

[`only` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.only)

### Codes at the top [#preferred]

`preferred` puts the codes that it names first, in your order, and the others under them. More of Shop's customers live in the United States and the United Kingdom than anywhere else, so those two lead the list. A code that the select doesn't offer, or that `preferred` names twice, fails the boot.

::include[../../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/preferred]

[`preferred` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.preferred)

## Several values

A select on a list column takes several choices and writes an empty list when none is chosen. A submission of more than 500 values is a `422` on the field before any value is checked.

### Multiple selection [#multiple]

The type of `Customer::newsletters` already makes the select take several values. `multiple` states it where the form is read, and doesn't compile on a scalar column.

::include[../../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/11]{meta='preview="A Newsletters select holding New arrivals and Offers."'}

[`multiple` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.multiple)

### Minimum count [#min_items]

`min_items` refuses a submitted list of fewer choices, an empty list included, with the `min_items` rule. A submission that leaves the field out skips it, so add `required` when a choice must exist.

[`min_items` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.min_items)

### Maximum count [#max_items]

`max_items` refuses a longer list with the `max_items` rule, and the control stops offering choices once the list is full. This newsletter field takes one or two choices.

::include[../../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/12]{meta='title="src/admin/resources/customers.rs"'}

[`max_items` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.max_items)

### Stored order [#reorderable]

`reorderable` lists the chosen newsletters below the control, with buttons that move each one. A save writes the list in that order, and the customer's welcome email leads with the first.

::include[../../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/13]{meta='preview="A Newsletters select holding New arrivals and Offers, listed again below in order with move up and move down buttons."'}

[`reorderable` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.reorderable)

### Processing limit [#max_items_for_processing]

`max_items_for_processing` sets how many values a submission may send before the field answers `422`, in place of 500. It bounds the server's work before any value is checked, while `max_items` validates the user's choice.

[`max_items_for_processing` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.max_items_for_processing)

### Unbounded processing [#without_max_items_for_processing]

`without_max_items_for_processing` checks every value, however many a submission sends. Keep a limit where each value costs the server work.

[`without_max_items_for_processing` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.without_max_items_for_processing)

### Choices used by siblings [#distinct_sibling_options]

`distinct_sibling_options`, inside a [repeater](repeater.md)'s items, shows the choices that the other items hold and keeps them from being chosen. It adds the `distinct` rule, so a save that holds one value in two items is a `422` on the later item. Outside a repeater or a builder, it fails the boot.

[`distinct_sibling_options` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.distinct_sibling_options)

## Searching

The browser filters a select's fixed options and a standard's codes. A relationship select and a remote search find theirs on the server.

### Search input [#searchable]

`searchable` adds a search input that filters the options by label, here the form's `COUNTRIES`.

::include[../../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/14]{meta='title="src/admin/resources/customers.rs"'}

[`searchable` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.searchable)

### Search delay [#search_debounce]

`search_debounce` waits for a pause in the typing before a relationship select or a remote search asks the server, in place of the renderer's own pause. It takes a length of time, such as a `std::time::Duration`, or `500.milliseconds()` with `laravel::time::ToSpan` imported. The order form waits half a second before it looks up customers.

::include[../../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/15]{meta='title="src/admin/resources/orders.rs"'}

[`search_debounce` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.search_debounce)

## Describing options

`descriptions` and `icons` name options by value, before or after the options are set. A value that no option holds fails the boot:

```text
CustomerResource: `newsletters` gives a description to `weekly`, which none of its options holds: add the option, or drop the value
```

### Option descriptions [#descriptions]

`descriptions` puts text under the label of each option that it names, here from `Newsletter::descriptions()` through `HasDescription`.

::include[../../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/16]{meta='title="src/admin/resources/customers.rs"'}

[`descriptions` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.descriptions)

### Option icons [#icons]

`icons` puts an icon before the label of each option that it names, here `OrderStatus::icons()` through `HasIcon`.

::include[../../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/17]{meta='title="src/admin/resources/orders.rs"'}

[`icons` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.icons)

### Unavailable choices [#disabled_options_with]

The carrier marks an order delivered, never the team. `disabled_options_with` takes each option's value as the browser sends it, a `&str`, and a `boolean` select's values are `"true"` and `"false"`. An option that it holds for shows and can't be chosen, in the browser or on save. Beside `options_with`, it panics as the panel boots.

::include[../../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/18]{meta='title="src/admin/resources/orders.rs"'}

[`disabled_options_with` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.disabled_options_with)

## Messages

A select's own messages replace the catalog's wording, to tell the user what to do next. Each takes a `Label`, so a key of your own catalog reads in the request's locale.

### Initial loading text [#loading_message]

`loading_message` shows while the first options load.

[`loading_message` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.loading_message)

### Search progress text [#searching_message]

`searching_message` shows while a search runs on the server.

[`searching_message` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.searching_message)

### No matching choices [#no_search_results_message]

`no_search_results_message` shows when a search finds no option. Here a lookup that finds no customer sends the team to **Customers**.

::include[../../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/19]{meta='title="src/admin/resources/orders.rs"'}

[`no_search_results_message` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.no_search_results_message)

### Empty choice list [#no_options_message]

`no_options_message` shows when the select has no option at all, before any search.

[`no_options_message` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.no_options_message)

### Search invitation [#search_prompt]

`search_prompt` tells the user what to type while the search input is empty.

[`search_prompt` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.search_prompt)

## Look

These options change what the user sees and leave the stored value as it is.

### Clearing a choice [#without_selectable_placeholder]

A select on an `Option` column that isn't required offers an empty option and a clear button. `without_selectable_placeholder` removes both, so the user can't go back to no choice once they made one. Add `required` for the server to insist on a choice. In a request, an empty text chooses nothing unless an option holds it, and a text of spaces is a field error.

[`without_selectable_placeholder` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.without_selectable_placeholder)

### Opening side [#position]

The list opens below the control, or above where there is no room below. `SelectPosition::Top`, from `halogen::schema`, always opens the country list above, and `Bottom` below.

::include[../../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/20]{meta='title="src/admin/resources/customers.rs"'}

[`position` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.position)

### Single-line labels [#without_option_label_wrapping]

A label wider than the list wraps. `without_option_label_wrapping` cuts it short on one line.

[`without_option_label_wrapping` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.without_option_label_wrapping)

### Leading text [#prefix]

`prefix` puts text before the control, which isn't part of the value. The customer form puts **Discount** before the numeric choices and writes the chosen number.

::include[../../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/21]{meta='preview="A Discount select showing 10 with Discount text before the control."'}

[`prefix` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.prefix)

### Trailing text [#suffix]

`suffix` puts text after the control. **% off** after the same choices names the unit.

::include[../../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/22]{meta='preview="A Discount select on 10 with a % off add-on after it."'}

[`suffix` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.suffix)

### Leading icon [#prefix_icon]

`prefix_icon` draws an icon before the control, after any leading text, here `halogen::Icon::Truck` before the order's status.

::include[../../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/23]{meta='preview="A Status select showing Shipped with a truck icon before the control."'}

[`prefix_icon` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.prefix_icon)

### Trailing icon [#suffix_icon]

`suffix_icon` draws the icon after the control, before any trailing text.

::include[../../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/24]{meta='preview="A Status select showing Shipped with a truck icon after the control."'}

[`suffix_icon` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.suffix_icon)

## Testing

This [test](../testing/forms.md) serves a panel with the page's `CustomerResource`, whose country is one of five. It submits **Atlantis** as one of the staff, checks the `country` error, and checks that no customer with that email exists.

::include[../../../rust/examples/shop/docs/forms-fields/tests/samples/select.rs#forms/select/25]{meta='title="tests/customers.rs"'}

## See also

- Reference: [Relationship selects](relationship-select.md)
- How-to: [Make options follow other fields](dependent-options.md)
- How-to: [Validate input](validation.md)
- Testing: [Test forms](../testing/forms.md)
