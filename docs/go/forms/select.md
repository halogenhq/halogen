---
title: Select
description: Show labeled choices for one or several values.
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

`Select` shows labels and writes the matching values to a model column. A single choice writes a scalar, and several choices write a list.

## Usage

`form.NewSelect` takes a pointer to a field of the model that the resource's form function receives. Shop's customer form has two selects. The country is searchable among the five names in `countries`, and required. The newsletters take several values, each labeled by its `Label` method through `EnumOptions` and explained by `Descriptions`:

::include[../../../go/examples/shop/docs/forms/select/admin/customers.go#forms/select/1]{meta='title="admin/customers.go"'}

**Binds to:** a scalar field, such as a `string`, a number, a `bool` or a type defined over one, or with `Multiple`, a list field such as a `*db.JSON[[]models.Newsletter]`. A pointer makes the column nullable.

**Checked at boot:** `Multiple` on a field that isn't a list, `Boolean` on a field that isn't a `bool`, and `MinItems` or `MaxItems` without `Multiple`. The select needs exactly one source of options: fixed options from `Options`, `EnumOptions` and `OptionGroups`, or else `Boolean`, `Relationship`, `OptionsFunc` or `SearchResultsFunc`. Each option's value must decode as the column's type, or as a list's item, and two options can't share a value. A description or an icon for a value that no option has stops the boot too.

<details>
<summary>Boot error</summary>

For Shop's customers whose form opens with a discount select that offers `form.Option("ten", "Ten")`, `laravel.New` returns:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's customers resource: its form: the form's component 1: the option "ten" of the discount field isn't a value of its column, of type int
```

</details>

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Declared choices](#options-1) | `Options` | `form.SelectOption` values from `form.Option` | Supplies ordered choices. |
| [Enum choices](#enum_options) | `EnumOptions` | Values of a type with a `Label` method | Offers each value under its label. |
| [Grouped choices](#option_groups) | `OptionGroups` | Groups from `form.NewOptionGroup` | Organizes choices under headings. |
| [Boolean choices](#boolean) | `Boolean` | None | Chooses Yes or No. |
| [Dependent choices](#options_with) | `OptionsFunc` | `func(ctx context.Context, parents []string) ([]schema.SelectOption, error)` and pointers to other fields | Loads options for the parents' values. |
| [Remote search](#search_results_with) | `SearchResultsFunc` | `func(ctx context.Context, search string) ([]schema.SelectOption, error)` | Searches on the server. |
| [Selected labels](#option_label_with) | `OptionLabelsFunc` | `func(ctx context.Context, values []string) ([]schema.SelectOption, error)` | Labels the chosen values. |
| [Initial value](#default) | `Default` | A value of the column | Preselects a value. |
| [Initial value from the user](#default_with) | `DefaultFunc` | `func(ctx context.Context) (V, error)` | Works out a starting choice for the request. |
| [Multiple selection](#multiple) | `Multiple` | None | Allows several choices. |
| [Minimum count](#min_items) | `MinItems` | `int` | Requires a minimum count. |
| [Maximum count](#max_items) | `MaxItems` | `int` | Limits the count. |
| [Stored order](#reorderable) | `Reorderable` | None | Lets users order the choices. |
| [Processing limit](#max_items_for_processing) | `MaxItemsForProcessing` | `int` | Caps the choices a request may send. |
| [Unbounded processing](#without_max_items_for_processing) | `WithoutMaxItemsForProcessing` | None | Removes the cap. |
| [Choices used by siblings](#distinct_sibling_options) | `DistinctSiblingOptions` | None | Prevents duplicates across items. |
| [Search input](#searchable) | `Searchable` | None | Filters by label. |
| [Search delay](#search_debounce) | `SearchDebounce` | `time.Duration` | Delays server searches. |
| [Option descriptions](#descriptions) | `Descriptions` | `map[string]string`, by value | Explains options. |
| [Option icons](#icons) | `Icons` | `map[string]schema.Icon`, by value | Shows an icon per choice. |
| [Unavailable choices](#disabled_options_with) | `DisabledOptionsFunc` | `func(value string) bool` | Blocks matching options. |
| [Initial loading text](#loading_message) | `LoadingMessage` | `string` or an `i18n.Label` | Describes the first load. |
| [Search progress text](#searching_message) | `SearchingMessage` | `string` or an `i18n.Label` | Shows while a search runs. |
| [No matching choices](#no_search_results_message) | `NoSearchResultsMessage` | `string` or an `i18n.Label` | Explains an empty search. |
| [Empty choice list](#no_options_message) | `NoOptionsMessage` | `string` or an `i18n.Label` | Explains an empty list. |
| [Search invitation](#search_prompt) | `SearchPrompt` | `string` or an `i18n.Label` | Invites a search. |
| [Clearing a choice](#without_selectable_placeholder) | `WithoutSelectablePlaceholder` | None | Removes the clearing controls. |
| [Opening side](#position) | `Position` | `schema.SelectPosition` | Chooses the side the list opens on. |
| [Single-line labels](#without_option_label_wrapping) | `WithoutOptionLabelWrapping` | None | Keeps labels to one line. |
| [Leading text](#prefix) | `Prefix` | `string` or an `i18n.Label` | Adds text before the control. |
| [Trailing text](#suffix) | `Suffix` | `string` or an `i18n.Label` | Adds text after the control. |
| [Leading icon](#prefix_icon) | `PrefixIcon` | `schema.Icon` | Shows an icon before the control. |
| [Trailing icon](#suffix_icon) | `SuffixIcon` | `schema.Icon` | Shows an icon after the control. |

An `i18n.Label` is a [key of your own catalog](../panels/languages.md#label-your-own-fields-from-a-catalog), read in the request's locale. [Field basics](field-basics.md) covers the options that every field shares. `Relationship` chooses a related record by its key, and `form.NewBelongsToManySelect` the records of a many-to-many relationship, each within the related resource's scope in the panel.

## Options and values

Give the select one source of options. Each value is the text that the browser submits, and it must decode as the column's type, or as a list's item.

### Declared choices [#options-1]

`Options` takes options in the order the select shows them, each from `form.Option(value, label)`, whose label is words or a catalog's label, which reads in the request's locale. A function that finds options for a request, such as `OptionsFunc`'s, returns `schema.SelectOption` values and reads their words in the request's locale itself. The order form offers three statuses, labeled by what happens to the order next:

::include[../../../go/examples/shop/docs/forms/select/admin/order_forms.go#forms/select/3]{meta='title="admin/order_forms.go"'}

[`Select.Options` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Select.Options)

### Enum choices [#enum_options]

`EnumOptions` takes the values to offer, such as every constant of an enum type, in the order you pass them. Each option writes the value as `fmt.Sprint` prints it and shows its `Label`:

::include[../../../go/examples/shop/docs/forms/select/admin/order_forms.go#forms/select/4]{meta='title="admin/order_forms.go"'}

`Label` returns words, or an `i18n.Label` of your catalog, which each request reads in its own language. A string type's constants can be the catalog's keys, so that `Label` returns `catalog.Label(s)`. Radios, checkbox lists, toggle buttons, select columns and select filters read `EnumOptions` the same way.

[`Select.EnumOptions` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Select.EnumOptions)

### Grouped choices [#option_groups]

`OptionGroups` puts options under headings, each group from `form.NewOptionGroup(label, options...)`. A heading is words or a catalog's label, which reads in the request's locale, and a group's `EnumOptions` labels an enum's constants as the select's does. The customer's countries sit under **North America** and **Europe**:

::include[../../../go/examples/shop/docs/forms/select/admin/customer_forms.go#forms/select/5]{meta='title="admin/customer_forms.go"'}

[`Select.OptionGroups` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Select.OptionGroups)

### Boolean choices [#boolean]

`Boolean` offers **Yes** and **No** for a `bool` field, here whether the home page features a product:

::include[../../../go/examples/shop/docs/forms/select/admin/products.go#forms/select/6]{meta='title="admin/products.go"'}

[`Select.Boolean` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Select.Boolean)

### Dependent choices [#options_with]

`OptionsFunc` finds the options from the values of other fields of the form, which you pass as pointers after the callback. The browser sends their values to the field-options route as the user changes them, and the callback receives them in the same order. A parent without a value offers no options. A write chooses one of the options of the parents' submitted values, or on an edit, of the record's value for a parent that the request leaves out. [Make options follow other fields](dependent-options.md) walks through a country and its regions.

[`Select.OptionsFunc` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Select.OptionsFunc)

### Remote search [#search_results_with]

`SearchResultsFunc` sends the search text to a function on the server, which may query the database or another service, and makes the select searchable. Here `countriesMatching` searches eight names without regard to case and returns 50 options at most, and `shippingCountry` labels the chosen values:

::include[../../../go/examples/shop/docs/forms/select/admin/shipping_countries.go#forms/select/7]{meta='title="admin/shipping_countries.go"'}

A remote search needs `OptionLabelsFunc`. Leaving it out, declaring another source of options, or disabling options with `DisabledOptions` or `DisabledOptionsFunc` stops the boot.

[`Select.SearchResultsFunc` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Select.SearchResultsFunc)

### Selected labels [#option_label_with]

`OptionLabelsFunc` takes the chosen values, as the column or a list's items hold them, and returns an option for each value it labels, leaving out any other. The edit page labels the record's values with it before the user searches, and a write may choose only the values that it labels. This order form searches the carrier's two countries and shows the chosen one in capitals, as the carrier's labels print it, while the column keeps the name as it is:

::include[../../../go/examples/shop/docs/forms/select/admin/carrier_labels.go#forms/select/8]{meta='title="admin/carrier_labels.go"'}

`OptionLabelsFunc` without `SearchResultsFunc` stops the boot. A relationship's options take their labels from the related records, with `OptionLabelFunc` for a label of your own.

[`Select.OptionLabelsFunc` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Select.OptionLabelsFunc)

### Initial value [#default]

`Default` takes a value of the column, which the create page starts with and a create writes when the request leaves the field out. The customer form starts with `models.NewsletterNewArrivals` chosen. The edit page reads the record's list:

::include[../../../go/examples/shop/docs/forms/select/admin/customer_forms.go#forms/select/9]{meta='title="admin/customer_forms.go"'}

A value that doesn't decode as the column's type stops the boot.

[`Select.Default` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Select.Default)

### Initial value from the user [#default_with]

`DefaultFunc` works the value out for each request, from the user that `auth.User` reads from `ctx`. Admins start at Processing, since they enter the orders paid by invoice, and the staff at Pending:

::include[../../../go/examples/shop/docs/forms/select/admin/order_forms.go#forms/select/10]{meta='title="admin/order_forms.go"'}

The callback's result type must be one that the column takes, which the panel checks at boot. A select with both `Default` and `DefaultFunc` stops the boot.

[`Select.DefaultFunc` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Select.DefaultFunc)

## Several values

`Multiple` chooses several values, which a list column holds. A request that sends more than 500 choices fails with `422` before any other rule reads them.

### Multiple selection [#multiple]

The customer's newsletters are a `*db.JSON[[]models.Newsletter]`, so the select chooses several:

::include[../../../go/examples/shop/docs/forms/select/admin/customer_forms.go#forms/select/11]{meta='title="admin/customer_forms.go"'}

`Multiple` on a column that isn't a list stops the boot.

[`Select.Multiple` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Select.Multiple)

### Minimum count [#min_items]

`MinItems` requires at least that many choices in a list that holds any. Add `Required` to refuse an empty list.

[`Select.MinItems` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Select.MinItems)

### Maximum count [#max_items]

`MaxItems` caps the choices. This newsletter field takes one or two. The control stops offering more at two, and the server refuses a longer list:

::include[../../../go/examples/shop/docs/forms/select/admin/customer_forms.go#forms/select/12]{meta='title="admin/customer_forms.go"'}

`MinItems` and `MaxItems` need `Multiple`, or the boot stops.

[`Select.MaxItems` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Select.MaxItems)

### Stored order [#reorderable]

`Reorderable` shows the chosen newsletters below the input with buttons that move them. The save keeps their order in the list column, and the customer's welcome email leads with the first:

::include[../../../go/examples/shop/docs/forms/select/admin/customer_forms.go#forms/select/13]{meta='title="admin/customer_forms.go"'}

[`Select.Reorderable` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Select.Reorderable)

### Processing limit [#max_items_for_processing]

`MaxItemsForProcessing` refuses a request that sends more than that many choices before any other rule reads them, in place of 500. Use `MaxItems` for the count the user sees.

[`Select.MaxItemsForProcessing` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Select.MaxItemsForProcessing)

### Unbounded processing [#without_max_items_for_processing]

`WithoutMaxItemsForProcessing` reads a request however many choices it sends. Keep a finite limit when each choice costs the server work.

[`Select.WithoutMaxItemsForProcessing` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Select.WithoutMaxItemsForProcessing)

### Choices used by siblings [#distinct_sibling_options]

In a [repeater](repeater.md)'s item, `DistinctSiblingOptions` disables the choices that other items have taken. It also adds `Distinct`, so the server marks the later of two equal items on save.

[`Select.DistinctSiblingOptions` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Select.DistinctSiblingOptions)

## Searching

Fixed options filter in the browser. A relationship's records and `SearchResultsFunc` search on the server.

### Search input [#searchable]

`Searchable` lets the user type to narrow the countries by label:

::include[../../../go/examples/shop/docs/forms/select/admin/customer_forms.go#forms/select/14]{meta='title="admin/customer_forms.go"'}

[`Select.Searchable` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Select.Searchable)

### Search delay [#search_debounce]

`SearchDebounce` waits for a pause in the typing before a relationship's search asks the server, in place of the renderer's wait. It takes a `time.Duration`. The order form waits half a second before it looks up customers:

::include[../../../go/examples/shop/docs/forms/select/admin/order_forms.go#forms/select/15]{meta='title="admin/order_forms.go"'}

[`Select.SearchDebounce` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Select.SearchDebounce)

## Describing options

`Descriptions` and `Icons` key their text and icons by the options' values. A key that matches no option stops the boot.

### Option descriptions [#descriptions]

`Descriptions` adds a line under each matching label. `models.NewsletterDescriptions` returns what each newsletter sends:

::include[../../../go/examples/shop/docs/forms/select/admin/customer_forms.go#forms/select/16]{meta='title="admin/customer_forms.go"'}

[`Select.Descriptions` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Select.Descriptions)

### Option icons [#icons]

`Icons` shows an icon before each matching label. `statusIcons` builds the map from each status's `Icon` method:

::include[../../../go/examples/shop/docs/forms/select/admin/order_forms.go#forms/select/17]{meta='title="admin/order_forms.go"'}

[`Select.Icons` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Select.Icons)

### Unavailable choices [#disabled_options_with]

`DisabledOptionsFunc` reports, for each fixed option's value, whether to disable it. It runs once, when the panel registers. A disabled choice stays visible, and the user can't choose or submit it. Delivered is left to the carrier's tracking, which marks an order delivered:

::include[../../../go/examples/shop/docs/forms/select/admin/order_forms.go#forms/select/18]{meta='title="admin/order_forms.go"'}

`DisabledOptions` takes the values to disable as a list.

[`Select.DisabledOptionsFunc` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Select.DisabledOptionsFunc)

## Messages

Each message replaces the catalog's wording on one select, to tell the user what to do next. It takes words or an `i18n.Label`, which reads in the request's locale.

### Initial loading text [#loading_message]

`LoadingMessage` shows while the first options load.

[`Select.LoadingMessage` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Select.LoadingMessage)

### Search progress text [#searching_message]

`SearchingMessage` shows while the server runs a search.

[`Select.SearchingMessage` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Select.SearchingMessage)

### No matching choices [#no_search_results_message]

When a lookup finds no customer, `NoSearchResultsMessage` sends the team to **Customers**:

::include[../../../go/examples/shop/docs/forms/select/admin/order_forms.go#forms/select/19]{meta='title="admin/order_forms.go"'}

[`Select.NoSearchResultsMessage` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Select.NoSearchResultsMessage)

### Empty choice list [#no_options_message]

`NoOptionsMessage` says why the list has no choices, before any search.

[`Select.NoOptionsMessage` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Select.NoOptionsMessage)

### Search invitation [#search_prompt]

`SearchPrompt` tells the user what to type before they type anything into a searchable select.

[`Select.SearchPrompt` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Select.SearchPrompt)

## Look

These setters change how the select looks and leave the stored values as they are.

### Clearing a choice [#without_selectable_placeholder]

`WithoutSelectablePlaceholder` doesn't let the user choose the placeholder to clear the choice. Add `Required` to make the server refuse an empty value.

[`Select.WithoutSelectablePlaceholder` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Select.WithoutSelectablePlaceholder)

### Opening side [#position]

The list opens on the side where it fits. `schema.SelectPositionTop` always opens this country list above, and `schema.SelectPositionBottom` below:

::include[../../../go/examples/shop/docs/forms/select/admin/customer_forms.go#forms/select/20]{meta='title="admin/customer_forms.go"'}

[`Select.Position` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Select.Position)

### Single-line labels [#without_option_label_wrapping]

Long labels wrap. `WithoutOptionLabelWrapping` keeps each on one line.

[`Select.WithoutOptionLabelWrapping` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Select.WithoutOptionLabelWrapping)

### Leading text [#prefix]

The customer form shows **Discount** before the numbers it offers. The form writes the chosen number to the `int` column:

::include[../../../go/examples/shop/docs/forms/select/admin/customer_forms.go#forms/select/21]{meta='title="admin/customer_forms.go"'}

[`Select.Prefix` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Select.Prefix)

### Trailing text [#suffix]

**% off** after the same choices shows their unit:

::include[../../../go/examples/shop/docs/forms/select/admin/customer_forms.go#forms/select/22]{meta='title="admin/customer_forms.go"'}

[`Select.Suffix` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Select.Suffix)

### Leading icon [#prefix_icon]

`PrefixIcon` draws `schema.IconTruck` before the order's status:

::include[../../../go/examples/shop/docs/forms/select/admin/order_forms.go#forms/select/23]{meta='title="admin/order_forms.go"'}

[`Select.PrefixIcon` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Select.PrefixIcon)

### Trailing icon [#suffix_icon]

`SuffixIcon` draws the truck after the status:

::include[../../../go/examples/shop/docs/forms/select/admin/order_forms.go#forms/select/24]{meta='title="admin/order_forms.go"'}

[`Select.SuffixIcon` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Select.SuffixIcon)

## Testing

This [test](../testing/forms.md) serves Shop's panel with the page's customers, whose country is one of five. As one of the staff, it submits **Atlantis**, then checks the `country` error and that no customer has the email:

::include[../../../go/examples/shop/docs/forms/select/tests/customers_test.go#forms/select/25]{meta='title="tests/customers_test.go"'}

## See also

- How-to: [Make options follow other fields](dependent-options.md)
- Reference: [CheckboxList](checkbox-list.md)
- Reference: [Validation rules](validation-rules.md)
- Testing: [Test forms](../testing/forms.md)
