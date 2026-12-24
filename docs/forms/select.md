---
title: Select
description: Let your team choose one or more options from a list.
type: reference
related:
  - forms/relationship-select
  - forms/checkbox-list
  - forms/conditional-fields
  - forms/validation
filament: Select
api:
  rust: halogen::form::Select
  go: halogenhq.dev/halogen/form.Select
---

## Introduction

A select lets your team choose from a list of options. You may pass the options to the :rust[`options`]:go[`Options`]:php[`options`] method:

::include[../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/3]{meta='preview="An open Status select offering Waiting for payment, Being packed and With the carrier, which is chosen."'}

::include[../../go/examples/shop/docs/forms/select/admin/order_forms.go#forms/select/3]{meta='title="admin/order_forms.go"'}

::include[../../php/examples/shop/docs/forms/select.php#forms/select/3]{meta='title="app/Admin/OrderResource.php"'}

Each option has a value and a label. Your team sees the label, and only the value is saved. This means you may change a label later without updating your records.

You don't need to write a validation rule for the options. When the form is submitted, Halogen checks that the value is one of them and shows an error on the field if it isn't.

Like every field, a select also has methods such as :rust[`label`]:go[`Label`]:php[`label`], :rust[`required`]:go[`Required`]:php[`required`] and :rust[`helper_text`]:go[`HelperText`]:php[`helperText`]. You may read about them on the [fields page](fields.md).

## Defining options

### Using an enum [#enum_options]

If your column is an enum, you don't need to list its cases again. The :rust[`enum_options`]:go[`EnumOptions`]:php[`Select::enum`] method reads their labels for you:

::include[../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/4]{meta='preview="An open Status select offering the five order statuses, with Shipped chosen."'}

::include[../../go/examples/shop/docs/forms/select/admin/order_forms.go#forms/select/4]{meta='title="admin/order_forms.go"'}

::include[../../php/examples/shop/docs/forms/select.php#forms/select/4]{meta='title="app/Admin/OrderResource.php"'}

:::rust
The options appear in the order you declare the variants, and each label comes from the enum's `HasLabel` implementation.
:::

:::go
The options appear in the order you pass the constants, and each label comes from the enum's `Label` method.
:::

:::php
The options appear in the order you declare the cases. Each label comes from the enum's `label` method if it implements `HasLabel`. Otherwise, Halogen makes one from the case's name.
:::

### Grouping options

If the list is long, you may group related options under a heading using the :rust[`option_groups`]:go[`OptionGroups`]:php[`optionGroups`] method:

::include[../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/5]{meta='title="src/admin/resources/customers.rs" preview="An open Country select with Canada and United States under North America, and France and Germany under Europe."'}

::include[../../go/examples/shop/docs/forms/select/admin/customer_forms.go#forms/select/5]{meta='title="admin/customer_forms.go"'}

::include[../../php/examples/shop/docs/forms/select.php#forms/select/5]{meta='title="app/Admin/CustomerResource.php"'}

A value may only appear once, even when the options are in different groups.

### Boolean options

For a boolean column, the :rust[`boolean`]:go[`Boolean`]:php[`Select::boolean`] method offers "Yes" and "No":

::include[../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/6]{meta='preview="An open Featured select offering Yes, which is chosen, and No."'}

::include[../../go/examples/shop/docs/forms/select/admin/products.go#forms/select/6]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/select.php#forms/select/6]{meta='title="app/Admin/ProductResource.php"'}

:::rust
If you would like other words, such as "Open" and "Closed", pass `true` and `false` to the `options` method with your own labels.
:::

### Countries, currencies, languages and time zones

Halogen includes these lists, so you don't have to write them yourself. A country select saves a two-letter code, such as `VN`, and shows the country's name in the language of the person using the panel:

::include[../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/country]{meta='preview="An open Country select with a search field, listing every country from Afghanistan on."'}

::include[../../go/examples/shop/docs/forms/select/admin/customer_forms.go#forms/select/country]{meta='title="admin/customer_forms.go"'}

::include[../../php/examples/shop/docs/forms/select.php#forms/select/country]{meta='title="app/Admin/CustomerResource.php"'}

You may do the same for a time zone, which is saved by its name, such as `Asia/Ho_Chi_Minh`:

::include[../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/time-zone]

::include[../../go/examples/shop/docs/forms/select/admin/team_forms.go#forms/select/time-zone]{meta='title="admin/team_forms.go"'}

::include[../../php/examples/shop/docs/forms/select.php#forms/select/time-zone]{meta='title="app/Admin/UserResource.php"'}

:::php
Debian's and Ubuntu's own PHP packages leave out the former names of time zones, such as `Asia/Saigon`. If your records still hold one, install the `tzdata-legacy` package.
:::

For the other two, use :rust[`Select::currency`]:go[`form.NewCurrencySelect`]:php[`Select::currency`] and :rust[`Select::language`]:go[`form.NewLanguageSelect`]:php[`Select::language`]. A currency is saved as a code such as `VND`, and a language as a tag such as `vi`.

These lists are long, so they include a search box. To move the options your team uses most to the top, use the :rust[`preferred`]:go[`Preferred`]:php[`preferred`] method:

::include[../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/preferred]{meta='preview="An open Country select with United States and United Kingdom above the other countries."'}

::include[../../go/examples/shop/docs/forms/select/admin/customer_forms.go#forms/select/preferred]{meta='title="admin/customer_forms.go"'}

::include[../../php/examples/shop/docs/forms/select.php#forms/select/preferred]{meta='title="app/Admin/CustomerResource.php"'}

Or, to offer only some of them, use the :rust[`only`]:go[`Only`]:php[`only`] method. In this example, the team may choose between two languages:

::include[../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/only]{meta='preview="An open Locale select offering English, which is chosen, and Spanish."'}

::include[../../go/examples/shop/docs/forms/select/admin/team_forms.go#forms/select/only]{meta='title="admin/team_forms.go"'}

::include[../../php/examples/shop/docs/forms/select.php#forms/select/only]{meta='title="app/Admin/UserResource.php"'}

## Searching options

When there are many options, you may add a search box using the :rust[`searchable`]:go[`Searchable`]:php[`searchable`] method:

::include[../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/14]{meta='title="src/admin/resources/customers.rs" preview="An open Country select whose field takes text to search, offering Canada and United States."'}

::include[../../go/examples/shop/docs/forms/select/admin/customer_forms.go#forms/select/14]{meta='title="admin/customer_forms.go"'}

::include[../../php/examples/shop/docs/forms/select.php#forms/select/14]{meta='title="app/Admin/CustomerResource.php"'}

The search runs in the browser, over the options that are already on the page.

### Searching on the server [#search-on-the-server]

If you have too many options to load at once, you may search for them on the server instead. The :rust[`search_results_with`]:go[`SearchResultsFunc`]:php[`searchResultsUsing`] method receives what the user typed and returns the options that match. It runs on the server, so it may query your database or call another service.

You also need the :rust[`option_label_with`]:go[`OptionLabelsFunc`]:php[`optionLabelsUsing`] method, which returns the label of a value that is already saved:

::include[../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/7]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/select/admin/shipping_countries.go#forms/select/7]{meta='title="admin/shipping_countries.go"'}

::include[../../php/examples/shop/docs/forms/select.php#forms/select/7]{meta='title="app/Admin/OrderResource.php"'}

Why both? When someone opens a record to edit it, they haven't searched for anything yet. Halogen only knows the saved value, so it asks you for the label.

:::warning
Halogen also uses this label to validate the form. If you return a label for a value, users may save that value. Only return labels for values they are allowed to choose.
:::

If your options are records of another model, you don't need to write any of this. Use a [relationship select](relationship-select.md) instead.

### Changing the search delay

Halogen waits for the user to stop typing before it searches on the server. If your search is slow or expensive, you may wait longer using the :rust[`search_debounce`]:go[`SearchDebounce`]:php[`searchDebounce`] method:

::include[../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/15]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/select/admin/order_forms.go#forms/select/15]{meta='title="admin/order_forms.go"'}

::include[../../php/examples/shop/docs/forms/select.php#forms/select/15]{meta='title="app/Admin/OrderResource.php"'}

## Options that depend on another field

Sometimes the options depend on what the user chose in another field. For example, the regions you offer depend on the country. You may load them using the :rust[`options_with`]:go[`OptionsFunc`]:php[`optionsUsing`] method:

::include[../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/dependent]{meta='title="src/admin/resources/customers.rs" preview="A customer in the United States, with an open Region select offering California, New York and Texas."'}

::include[../../go/examples/shop/docs/forms/select/admin/regions.go#forms/select/dependent]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/forms/select.php#forms/select/dependent]{meta='title="app/Admin/CustomerResource.php"'}

Until the user chooses a country, the region has no options. When they change the country, Halogen loads the new regions and clears the selected one if it isn't among them. When the form is saved, Halogen checks that the region belongs to the country.

:::rust
To depend on more than one field, pass a tuple of up to four columns. Your function receives their values in the same order:
:::

:::go
To depend on more than one field, pass more fields after the function. It receives their values as strings, in the same order:
:::

:::php
To depend on more than one field, pass more columns after the function. It receives their values as strings, in the same order:
:::

::include[../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/dependent-fields]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/select/admin/regions.go#forms/select/dependent-fields]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/select.php#forms/select/dependent-fields]{meta='title="app/Admin/OrderResource.php"'}

## Selecting multiple options

If your column stores a list, you may let users select more than one option using the :rust[`multiple`]:go[`Multiple`]:php[`multiple`] method:

::include[../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/11]{meta='preview="An open Newsletters select with New arrivals and Offers chosen, and Back in stock not."'}

::include[../../go/examples/shop/docs/forms/select/admin/customer_forms.go#forms/select/11]{meta='title="admin/customer_forms.go"'}

::include[../../php/examples/shop/docs/forms/select.php#forms/select/11]{meta='title="app/Admin/CustomerResource.php"'}

The column must be able to hold a list, such as :rust[`Json<Vec<String>>`]:go[`db.JSON[[]string]`]:php[one that your model casts to `array`].

### Limiting the number of options

You may set how many options users must select, and how many they may select, using the :rust[`min_items`]:go[`MinItems`]:php[`minItems`] and :rust[`max_items`]:go[`MaxItems`]:php[`maxItems`] methods:

::include[../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/12]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/forms/select/admin/customer_forms.go#forms/select/12]{meta='title="admin/customer_forms.go"'}

::include[../../php/examples/shop/docs/forms/select.php#forms/select/12]{meta='title="app/Admin/CustomerResource.php"'}

### Reordering the selected options

If the order matters, the :rust[`reorderable`]:go[`Reorderable`]:php[`reorderable`] method lets users drag what they selected into order, or move it with the arrows on it. The list is saved in that order:

::include[../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/13]{meta='preview="A Newsletters select holding the first two choices, each with a drag handle, two arrows and a remove button."'}

::include[../../go/examples/shop/docs/forms/select/admin/customer_forms.go#forms/select/13]{meta='title="admin/customer_forms.go"'}

::include[../../php/examples/shop/docs/forms/select.php#forms/select/13]{meta='title="app/Admin/CustomerResource.php"'}

### Limiting the size of a request

To protect your server, Halogen refuses a request that selects more than 500 options. You may change this number using the :rust[`max_items_for_processing`]:go[`MaxItemsForProcessing`]:php[`maxItemsForProcessing`] method:

::include[../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/max-items-for-processing]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/forms/select/admin/customer_forms.go#forms/select/max-items-for-processing]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/forms/select.php#forms/select/max-items-for-processing]{meta='title="app/Admin/CustomerResource.php"'}

## Setting a default option

You may select an option in advance on the create page using the :rust[`default`]:go[`Default`]:php[`default`] method:

::include[../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/9]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/forms/select/admin/customer_forms.go#forms/select/9]{meta='title="admin/customer_forms.go"'}

::include[../../php/examples/shop/docs/forms/select.php#forms/select/9]{meta='title="app/Admin/CustomerResource.php"'}

If the default depends on who is creating the record, pass a function to :rust[`default_with`]:go[`DefaultFunc`]:php[`defaultUsing`]. In this example, orders that an admin creates start as already paid:

::include[../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/10]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/select/admin/order_forms.go#forms/select/10]{meta='title="admin/order_forms.go"'}

::include[../../php/examples/shop/docs/forms/select.php#forms/select/10]{meta='title="app/Admin/OrderResource.php"'}

A default is only used when creating a record. It never changes a record that already exists.

## Disabling options

Sometimes you want to show an option without letting anyone select it. You may do this using the :rust[`disabled_options_with`]:go[`DisabledOptionsFunc`]:php[`disabledOptionsUsing`] method. In this example, only the carrier marks an order as delivered:

::include[../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/18]{meta='title="src/admin/resources/orders.rs" preview="An open Status select with Delivered faded, since it is disabled."'}

::include[../../go/examples/shop/docs/forms/select/admin/order_forms.go#forms/select/18]{meta='title="admin/order_forms.go"'}

::include[../../php/examples/shop/docs/forms/select.php#forms/select/18]{meta='title="app/Admin/OrderResource.php"'}

Halogen checks this on the server too, so nobody can submit the value by hand.

:::go
If you already know which values to disable, you may pass them to the `DisabledOptions` method instead of writing a function.
:::

:::php
If you already know which values to disable, you may pass them to the `disabledOptions` method instead of writing a function.
:::

### Preventing the same option twice in a repeater

Inside a [repeater](repeater.md), you may want each item to have a different option. The :rust[`distinct_sibling_options`]:go[`DistinctSiblingOptions`]:php[`distinctSiblingOptions`] method disables the options that other items have already taken:

::include[../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/distinct-sibling-options]{meta='title="src/admin/resources/customers.rs" preview="Two addresses, the first labelled Home. The open select of the second has Home faded, and offers Work and Warehouse."'}

::include[../../go/examples/shop/docs/forms/select/admin/customer_forms.go#forms/select/distinct-sibling-options]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/forms/select.php#forms/select/distinct-sibling-options]{meta='title="app/Admin/CustomerResource.php"'}

If two items are submitted with the same option anyway, the later one shows a validation error.

## Customizing the options

### Adding descriptions

If a label isn't enough, you may show a line of text under each option using the :rust[`descriptions`]:go[`Descriptions`]:php[`descriptions`] method:

::include[../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/16]{meta='title="src/admin/resources/customers.rs" preview="An open Newsletters select with a line of text under each newsletter."'}

::include[../../go/examples/shop/docs/forms/select/admin/customer_forms.go#forms/select/16]{meta='title="admin/customer_forms.go"'}

::include[../../php/examples/shop/docs/forms/select.php#forms/select/16]{meta='title="app/Admin/CustomerResource.php"'}

### Adding icons

You may show an icon beside each option. The :rust[`icons`]:go[`EnumIcons`]:php[`icons`] method takes them from your enum:

::include[../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/17]{meta='title="src/admin/resources/orders.rs" preview="An open Status select with an icon before each status."'}

::include[../../go/examples/shop/docs/forms/select/admin/order_forms.go#forms/select/17]{meta='title="admin/order_forms.go"'}

::include[../../php/examples/shop/docs/forms/select.php#forms/select/17]{meta='title="app/Admin/OrderResource.php"'}

### Opening the list above the field

The list opens below the field, or above it when there isn't enough room. To always open it above, use the :rust[`position`]:go[`Position`]:php[`position`] method:

::include[../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/20]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/forms/select/admin/customer_forms.go#forms/select/20]{meta='title="admin/customer_forms.go"'}

::include[../../php/examples/shop/docs/forms/select.php#forms/select/20]{meta='title="app/Admin/CustomerResource.php"'}

## Customizing the empty state

### Preventing the selection from being cleared

If your column is nullable and the field isn't required, users may clear their selection. You may stop this using the :rust[`without_selectable_placeholder`]:go[`WithoutSelectablePlaceholder`]:php[`withoutSelectablePlaceholder`] method. Users may still leave the field empty, but once they have selected an option, they can only change it to another one:

::include[../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/placeholder]{meta='title="src/admin/resources/customers.rs" preview="An open Region select reading Choose a state, offering California, New York and Texas."'}

::include[../../go/examples/shop/docs/forms/select/admin/customer_forms.go#forms/select/placeholder]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/forms/select.php#forms/select/placeholder]{meta='title="app/Admin/CustomerResource.php"'}

This only changes what the form offers. If the server must refuse an empty value, use :rust[`required`]:go[`Required`]:php[`required`].

### Changing the empty message

When a list has no options, or a search finds none, it says "No options found". You may change this text using the :rust[`empty_message`]:go[`EmptyMessage`]:php[`emptyMessage`] method:

::include[../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/empty-message]{meta='title="src/admin/resources/customers.rs" preview="An open Region select saying Addresses in this country have no region."'}

::include[../../go/examples/shop/docs/forms/select/admin/customer_forms.go#forms/select/empty-message]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/forms/select.php#forms/select/empty-message]{meta='title="app/Admin/CustomerResource.php"'}

A good message tells your team what to do next. In this example, it sends them to the page where they can add the missing customer:

::include[../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/19]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/select/admin/order_forms.go#forms/select/19]{meta='title="admin/order_forms.go"'}

::include[../../php/examples/shop/docs/forms/select.php#forms/select/19]{meta='title="app/Admin/OrderResource.php"'}

To change the text for every select in the panel, [change the panel's own text](../panels/languages.md#reword-english-messages) instead.

## Adding text or an icon beside the field

You may show text before or after the field using the :rust[`prefix`]:go[`Prefix`]:php[`prefix`] and :rust[`suffix`]:go[`Suffix`]:php[`suffix`] methods. Neither is saved with the value:

::include[../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/22]{meta='preview="A Discount select on 10 with a % off add-on after it."'}

::include[../../go/examples/shop/docs/forms/select/admin/customer_forms.go#forms/select/22]{meta='title="admin/customer_forms.go"'}

::include[../../php/examples/shop/docs/forms/select.php#forms/select/22]{meta='title="app/Admin/CustomerResource.php"'}

To show an icon instead, use :rust[`prefix_icon`]:go[`PrefixIcon`]:php[`prefixIcon`] or :rust[`suffix_icon`]:go[`SuffixIcon`]:php[`suffixIcon`]:

::include[../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/23]{meta='preview="A Status select showing Shipped with a truck icon before the control."'}

::include[../../go/examples/shop/docs/forms/select/admin/order_forms.go#forms/select/23]{meta='title="admin/order_forms.go"'}

::include[../../php/examples/shop/docs/forms/select.php#forms/select/23]{meta='title="app/Admin/OrderResource.php"'}

## Available methods

This table lists every method on this page. A select also has the [methods that all fields share](fields.md).

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Choices | `options`, `enum_options`, `option_groups` | `Options`, `EnumOptions`, `OptionGroups` | `options`, `Select::enum`, `optionGroups` | Supply value and label pairs, enum choices or named groups. |
| Yes and no | `boolean` | `Boolean` | `Select::boolean` | Offer both states of a boolean. |
| Dependent choices | `options_with` | `OptionsFunc` | `optionsUsing` | Reload from [other fields](conditional-fields.md#dependent-options). |
| Server search | `search_results_with`, `option_label_with` | `SearchResultsFunc`, `OptionLabelsFunc` | `searchResultsUsing`, `optionLabelsUsing` | Find matches and resolve stored values. |
| Standard codes | `Select::time_zone`, `Select::country`, `Select::currency`, `Select::language` | `NewTimeZoneSelect`, `NewCountrySelect`, `NewCurrencySelect`, `NewLanguageSelect` | `Select::timeZone`, `Select::country`, `Select::currency`, `Select::language` | Offer time zones, countries, currencies or languages. |
| Code lists | `only`, `preferred` | `Only`, `Preferred` | `only`, `preferred` | Restrict accepted codes or put favourites first. |
| List column | `multiple`, `min_items`, `max_items` | `Multiple`, `MinItems`, `MaxItems` | `multiple`, `minItems`, `maxItems` | Declare multiple selection explicitly and bound the count. |
| Order | `reorderable` | `Reorderable` | `reorderable` | Save the order the user chooses. |
| Request limit | `max_items_for_processing` | `MaxItemsForProcessing` | `maxItemsForProcessing` | Change the 500-value processing limit. |
| Repeater | `distinct_sibling_options` | `DistinctSiblingOptions` | `distinctSiblingOptions` | Disable choices taken by siblings and reject duplicates. |
| Search | `searchable`, `search_debounce` | `Searchable`, `SearchDebounce` | `searchable`, `searchDebounce` | Filter labels or set the delay before a search. |
| Details | `descriptions`, `icons` | `Descriptions`, `Icons`, `EnumIcons` | `descriptions`, `icons` | Explain or illustrate choices. |
| Unavailable choices | `disabled_options_with` | `DisabledOptionsFunc`, `DisabledOptions` | `disabledOptionsUsing`, `disabledOptions` | Show options the user can't select or save. |
| Empty message | `empty_message` | `EmptyMessage` | `emptyMessage` | Set the text shown when there is nothing to choose. |
| Clearing | `without_selectable_placeholder` | `WithoutSelectablePlaceholder` | `withoutSelectablePlaceholder` | Remove the empty choice and clear button. |
| Menu | `position` | `Position` | `position` | Choose the opening side. |
| Affixes | `prefix`, `suffix`, `prefix_icon`, `suffix_icon` | `Prefix`, `Suffix`, `PrefixIcon`, `SuffixIcon` | `prefix`, `suffix`, `prefixIcon`, `suffixIcon` | Put text or icons beside the control. |
