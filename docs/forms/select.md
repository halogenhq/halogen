---
title: Select
description: Offer fixed, grouped, dependent or searchable choices and store one value or a list.
type: reference
related:
  - forms/relationship-select
  - forms/checkbox-list
  - forms/expressions
  - forms/validation
filament: Select
api:
  rust: halogen::form::Select
  go: halogenhq.dev/halogen/form.Select
---

A select lets your team choose from a list. You may pass the choices to the :rust[`options`]:go[`Options`] method:

::include[../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/3]{meta='preview="A Status select showing With the carrier for the shipped order."'}

::include[../../go/examples/shop/docs/forms/select/admin/order_forms.go#forms/select/3]{meta='title="admin/order_forms.go"'}

Each choice has a value and a label. Only the value is saved, so you may change a label later without updating your records.

## Using an enum [#enum_options]

If your column is an enum, you don't need to list its cases again. The :rust[`enum_options`]:go[`EnumOptions`] method reads their labels for you:

::include[../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/4]{meta='preview="A Status select showing Shipped, the label the order status enum gives order 10263."'}

::include[../../go/examples/shop/docs/forms/select/admin/order_forms.go#forms/select/4]{meta='title="admin/order_forms.go"'}

:::go
Pass the constants in the order you want them to appear. Their text comes from the enum's `Label` method.
:::

## Grouping options

If the list is long, you may group related options under a heading using the :rust[`option_groups`]:go[`OptionGroups`] method:

::include[../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/5]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/forms/select/admin/customer_forms.go#forms/select/5]{meta='title="admin/customer_forms.go"'}

## Boolean options

For a boolean column, the :rust[`boolean`]:go[`Boolean`] method offers "Yes" and "No":

::include[../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/6]{meta='preview="A Featured select showing Yes for the Aria Wireless Headphones."'}

::include[../../go/examples/shop/docs/forms/select/admin/products.go#forms/select/6]{meta='title="admin/products.go"'}

## Searching options

When there are many options, you may add a search box with the :rust[`searchable`]:go[`Searchable`] method:

::include[../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/14]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/forms/select/admin/customer_forms.go#forms/select/14]{meta='title="admin/customer_forms.go"'}

The search runs in the browser, over the options already on the page.

### Searching on the server

If you have too many options to load at once, you may search for them on the server instead. The :rust[`search_results_with`]:go[`SearchResultsFunc`] method receives what the user typed and returns the matches. The :rust[`option_label_with`]:go[`OptionLabelsFunc`] method returns the label of a value that is already saved:

::include[../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/7]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/select/admin/shipping_countries.go#forms/select/7]{meta='title="admin/shipping_countries.go"'}

You need both. When a user opens a record to edit it, they haven't searched for anything yet, so Halogen asks you for the label of the saved value.

:::warning
Halogen also uses the label to validate what the user submits. Only return one for a value that they are allowed to choose.
:::

If your options are records of another model, use a [relationship select](relationship-select.md), which does this for you.

## Selecting multiple options

If your column stores a list, you may let users select more than one option using the :rust[`multiple`]:go[`Multiple`] method:

::include[../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/11]{meta='preview="A Newsletters select holding the first two choices."'}

::include[../../go/examples/shop/docs/forms/select/admin/customer_forms.go#forms/select/11]{meta='title="admin/customer_forms.go"'}

To limit how many they select, use :rust[`min_items`]:go[`MinItems`] and :rust[`max_items`]:go[`MaxItems`]:

::include[../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/12]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/forms/select/admin/customer_forms.go#forms/select/12]{meta='title="admin/customer_forms.go"'}

If the order matters, the :rust[`reorderable`]:go[`Reorderable`] method lets users arrange what they selected. The order is saved with the list:

::include[../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/13]{meta='preview="A Newsletters select holding the first two choices, listed again below in order with move up and move down buttons."'}

::include[../../go/examples/shop/docs/forms/select/admin/customer_forms.go#forms/select/13]{meta='title="admin/customer_forms.go"'}

## Setting a default option

You may select an option in advance on the create page using the :rust[`default`]:go[`Default`] method:

::include[../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/9]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/forms/select/admin/customer_forms.go#forms/select/9]{meta='title="admin/customer_forms.go"'}

If the default depends on the user, pass a function to :rust[`default_with`]:go[`DefaultFunc`]. In this example, orders that an admin creates are already paid:

::include[../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/10]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/select/admin/order_forms.go#forms/select/10]{meta='title="admin/order_forms.go"'}

## Countries, currencies, languages and time zones

Halogen includes these lists, so you don't have to write them yourself. A country is stored by its code, such as `VN`:

::include[../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/country]{meta='preview="A required Country select showing United States."'}

::include[../../go/examples/shop/docs/forms/select/admin/customer_forms.go#forms/select/country]{meta='title="admin/customer_forms.go"'}

You may move the ones you use most to the top with :rust[`preferred`]:go[`Preferred`]:

::include[../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/preferred]

::include[../../go/examples/shop/docs/forms/select/admin/customer_forms.go#forms/select/preferred]{meta='title="admin/customer_forms.go"'}

Or, to offer only some of them, use :rust[`only`]:go[`Only`]. Here, users may choose between two languages:

::include[../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/only]{meta='preview="A Locale select showing Spanish."'}

::include[../../go/examples/shop/docs/forms/select/admin/team_forms.go#forms/select/only]{meta='title="admin/team_forms.go"'}

## Adding descriptions and icons

If a label isn't enough, you may show a line of text under each option using the :rust[`descriptions`]:go[`Descriptions`] method:

::include[../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/16]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/forms/select/admin/customer_forms.go#forms/select/16]{meta='title="admin/customer_forms.go"'}

The :rust[`icons`]:go[`Icons`] method shows an icon beside each one:

::include[../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/17]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/select/admin/order_forms.go#forms/select/17]{meta='title="admin/order_forms.go"'}

## Disabling options

Sometimes you want to show an option without letting anyone select it. In this example, only the carrier marks an order as delivered:

::include[../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/18]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/select/admin/order_forms.go#forms/select/18]{meta='title="admin/order_forms.go"'}

Halogen checks this on the server too, so the value can't be submitted by hand.

## Adding a prefix or suffix

You may place text before or after the select using :rust[`prefix`]:go[`Prefix`] and :rust[`suffix`]:go[`Suffix`]:

::include[../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/22]{meta='preview="A Discount select on 10 with a % off add-on after it."'}

::include[../../go/examples/shop/docs/forms/select/admin/customer_forms.go#forms/select/22]{meta='title="admin/customer_forms.go"'}

For an icon, use :rust[`prefix_icon`]:go[`PrefixIcon`] or :rust[`suffix_icon`]:go[`SuffixIcon`]:

::include[../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/23]{meta='preview="A Status select showing Shipped with a truck icon before the control."'}

::include[../../go/examples/shop/docs/forms/select/admin/order_forms.go#forms/select/23]{meta='title="admin/order_forms.go"'}

## Available methods

Below is every method of the select. It also has the [methods that all fields share](field-basics.md).

| Option | Rust | Go | Does |
|---|---|---|---|
| Choices | `options`, `enum_options`, `option_groups` | `Options`, `EnumOptions`, `OptionGroups` | Supply value and label pairs, enum choices or named groups. |
| Yes and no | `boolean` | `Boolean` | Offer both states of a boolean. |
| Dependent choices | `options_with` | `OptionsFunc` | Reload from [other fields](expressions.md#dependent-options). |
| Server search | `search_results_with`, `option_label_with` | `SearchResultsFunc`, `OptionLabelsFunc` | Find matches and resolve stored values. |
| Standard codes | `Select::time_zone`, `Select::country`, `Select::currency`, `Select::language` | `NewTimeZoneSelect`, `NewCountrySelect`, `NewCurrencySelect`, `NewLanguageSelect` | Offer time zones, countries, currencies or languages. |
| Code lists | `only`, `preferred` | `Only`, `Preferred` | Restrict accepted codes or put favourites first. |
| List column | `multiple`, `min_items`, `max_items` | `Multiple`, `MinItems`, `MaxItems` | Declare multiple selection explicitly and bound the count. |
| Order | `reorderable` | `Reorderable` | Save the order the user chooses. |
| Request limit | `max_items_for_processing`, `without_max_items_for_processing` | `MaxItemsForProcessing`, `WithoutMaxItemsForProcessing` | Change or remove the 500-value processing limit. |
| Repeater | `distinct_sibling_options` | `DistinctSiblingOptions` | Disable choices taken by siblings and reject duplicates. |
| Search | `searchable`, `search_debounce` | `Searchable`, `SearchDebounce` | Filter labels or set the delay before a search. |
| Details | `descriptions`, `icons` | `Descriptions`, `Icons` | Explain or illustrate choices. |
| Unavailable choices | `disabled_options_with` | `DisabledOptionsFunc`, `DisabledOptions` | Show options the user can't select or save. |
| Progress | `loading_message`, `searching_message`, `search_prompt` | `LoadingMessage`, `SearchingMessage`, `SearchPrompt` | Set loading, searching and prompt text. |
| Empty results | `no_options_message`, `no_search_results_message` | `NoOptionsMessage`, `NoSearchResultsMessage` | Distinguish an empty list from a search without matches. |
| Clearing | `without_selectable_placeholder` | `WithoutSelectablePlaceholder` | Remove the empty choice and clear button. |
| Menu | `position`, `without_option_label_wrapping` | `Position`, `WithoutOptionLabelWrapping` | Choose the opening side or truncate labels. |
| Affixes | `prefix`, `suffix`, `prefix_icon`, `suffix_icon` | `Prefix`, `Suffix`, `PrefixIcon`, `SuffixIcon` | Put text or icons beside the control. |
