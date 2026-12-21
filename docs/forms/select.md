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

`Select` stores the value behind a label, such as a country code or an order status.

::include[../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/1]{meta='title="src/admin/resources/customers.rs" preview="A customer’s form with a searchable country select on United States and a multiple select of newsletters with two chosen."'}

::include[../../go/examples/shop/docs/forms/select/admin/customers.go#forms/select/1]{meta='title="admin/customers.go"'}

## Options

See [Field basics](field-basics.md) for shared options and [Setter grammar](setters.md) for naming conventions.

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

## Choose a source [#enum_options]

Choose one source of options. A select without a source fails at boot. For a fixed list, supply values that decode as the column's type. :rust[Use `enum_options` to take the enum's labelled variants.]:go[Pass the constants to `EnumOptions` in display order. Each supplies a `Label`.] Changing a label leaves stored values intact.

:::go
Use `form.Option` for each pair and `form.NewOptionGroup` for a labelled group.
:::

::include[../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/4]{meta='preview="A Status select showing Shipped, the label the order status enum gives order 10263."'}

::include[../../go/examples/shop/docs/forms/select/admin/order_forms.go#forms/select/4]{meta='title="admin/order_forms.go"'}

<details>
<summary>Fixed choices, groups, booleans and initial values</summary>

::include[../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/3]{meta='preview="A Status select showing With the carrier for the shipped order."'}

::include[../../go/examples/shop/docs/forms/select/admin/order_forms.go#forms/select/3]{meta='title="admin/order_forms.go"'}

::include[../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/5]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/forms/select/admin/customer_forms.go#forms/select/5]{meta='title="admin/customer_forms.go"'}

::include[../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/6]{meta='preview="A Featured select showing Yes for the Aria Wireless Headphones."'}

::include[../../go/examples/shop/docs/forms/select/admin/products.go#forms/select/6]{meta='title="admin/products.go"'}

::include[../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/9]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/forms/select/admin/customer_forms.go#forms/select/9]{meta='title="admin/customer_forms.go"'}

::include[../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/10]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/select/admin/order_forms.go#forms/select/10]{meta='title="admin/order_forms.go"'}

</details>

### Codes of a standard

A country select stores `VN`, a currency select `VND`, a language select a BCP 47 tag and a time zone select an IANA identifier. Use the ordinary choices above for custom values.

<details>
<summary>Time zones, countries and preferred codes</summary>

::include[../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/time-zone]

::include[../../go/examples/shop/docs/forms/select/admin/team_forms.go#forms/select/time-zone]{meta='title="admin/team_forms.go"'}

::include[../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/country]{meta='preview="A required Country select showing United States."'}

::include[../../go/examples/shop/docs/forms/select/admin/customer_forms.go#forms/select/country]{meta='title="admin/customer_forms.go"'}

::include[../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/only]{meta='preview="A Locale select showing Spanish."'}

::include[../../go/examples/shop/docs/forms/select/admin/team_forms.go#forms/select/only]{meta='title="admin/team_forms.go"'}

::include[../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/preferred]

::include[../../go/examples/shop/docs/forms/select/admin/customer_forms.go#forms/select/preferred]{meta='title="admin/customer_forms.go"'}

</details>

### Search on the server

Pair the search callback with a label lookup. Edit needs labels before the first search. Resolve only values the user may choose, since the lookup also checks submissions. :rust[Return a label for each value individually.]:go[Resolve the requested values together in `OptionLabelsFunc`.]

::include[../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/7]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/select/admin/shipping_countries.go#forms/select/7]{meta='title="admin/shipping_countries.go"'}

<details>
<summary>Resolve labels, tune search and style the menu</summary>

::include[../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/8]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/select/admin/carrier_labels.go#forms/select/8]{meta='title="admin/carrier_labels.go"'}

::include[../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/14]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/forms/select/admin/customer_forms.go#forms/select/14]{meta='title="admin/customer_forms.go"'}

::include[../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/15]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/select/admin/order_forms.go#forms/select/15]{meta='title="admin/order_forms.go"'}

::include[../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/16]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/forms/select/admin/customer_forms.go#forms/select/16]{meta='title="admin/customer_forms.go"'}

::include[../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/17]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/select/admin/order_forms.go#forms/select/17]{meta='title="admin/order_forms.go"'}

::include[../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/18]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/select/admin/order_forms.go#forms/select/18]{meta='title="admin/order_forms.go"'}

::include[../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/19]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/select/admin/order_forms.go#forms/select/19]{meta='title="admin/order_forms.go"'}

::include[../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/20]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/forms/select/admin/customer_forms.go#forms/select/20]{meta='title="admin/customer_forms.go"'}

</details>

### Store several choices

A list column automatically accepts several choices. Bind a list such as :rust[`Json<Vec<String>>`]:go[`db.JSON[[]string]`]. Use a [required field](field-basics.md) if the request must include it. :rust[Setting a count on a scalar column fails to compile.]:go[The panel rejects `Multiple` or a count on a scalar column at boot.]

<details>
<summary>Newsletters in the customer's preferred order</summary>

::include[../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/11]{meta='preview="A Newsletters select holding the first two choices."'}

::include[../../go/examples/shop/docs/forms/select/admin/customer_forms.go#forms/select/11]{meta='title="admin/customer_forms.go"'}

::include[../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/12]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/forms/select/admin/customer_forms.go#forms/select/12]{meta='title="admin/customer_forms.go"'}

::include[../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/13]{meta='preview="A Newsletters select holding the first two choices, listed again below in order with move up and move down buttons."'}

::include[../../go/examples/shop/docs/forms/select/admin/customer_forms.go#forms/select/13]{meta='title="admin/customer_forms.go"'}

</details>

<details>
<summary>Text and icon affixes</summary>

::include[../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/21]{meta='preview="A Discount select showing 10 with Discount text before the control."'}

::include[../../go/examples/shop/docs/forms/select/admin/customer_forms.go#forms/select/21]{meta='title="admin/customer_forms.go"'}

::include[../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/22]{meta='preview="A Discount select on 10 with a % off add-on after it."'}

::include[../../go/examples/shop/docs/forms/select/admin/customer_forms.go#forms/select/22]{meta='title="admin/customer_forms.go"'}

::include[../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/23]{meta='preview="A Status select showing Shipped with a truck icon before the control."'}

::include[../../go/examples/shop/docs/forms/select/admin/order_forms.go#forms/select/23]{meta='title="admin/order_forms.go"'}

::include[../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/24]{meta='preview="A Status select showing Shipped with a truck icon after the control."'}

::include[../../go/examples/shop/docs/forms/select/admin/order_forms.go#forms/select/24]{meta='title="admin/order_forms.go"'}

</details>
