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

`form.NewSelect` takes a pointer to a field of the probe that the resource's form function receives. Shop's customer form has two selects. **Country** offers the five names in `countries`, filters them as the user types and requires one. **Newsletters** takes several values, labelled by each constant's `Label` method through `EnumOptions`, with a line of text under each from `Descriptions`.

::include[../../../go/examples/shop/docs/forms/select/admin/customers.go#forms/select/1]{meta='title="admin/customers.go"'}

**Binds to:** a scalar field, such as a `string`, a number, a `bool` or a type defined over one, or a list field such as a `*db.JSON[[]models.Newsletter]`, on which the select chooses [several values](#several-values). A pointer makes the column nullable.

**Checked at boot:** `Multiple`, `MinItems` or `MaxItems` on a field that isn't a list, `Boolean` on a field that isn't a `bool`, and the [codes of a standard](#codes-of-a-standard) on a field that isn't text. Each option's value must decode as the column's type, or as a list's item, and two options can't share a value. A default, a description or an icon for a value that no option holds stops the boot too.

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
| [Declared choices](#options-1) | `Options` | `form.SelectOption` values from `form.Option` | Adds choices in order. |
| [Enum choices](#enum_options) | `EnumOptions` | Values of a type with a `Label` method | Adds each value under its label. |
| [Grouped choices](#option_groups) | `OptionGroups` | Groups from `form.NewOptionGroup` | Adds choices under headings. |
| [Boolean choices](#boolean) | `Boolean` | Nothing | Offers yes and no. |
| [Dependent choices](#options_with) | `OptionsFunc` | `func(ctx context.Context, parents []string) ([]schema.SelectOption, error)` and pointers to other fields | Loads the choices for the parents' values. |
| [Remote search](#search_results_with) | `SearchResultsFunc` | `func(ctx context.Context, search string) ([]schema.SelectOption, error)` | Finds the choices on the server as the user types. |
| [Selected labels](#option_label_with) | `OptionLabelsFunc` | `func(ctx context.Context, values []string) ([]schema.SelectOption, error)` | Labels the chosen values of a remote search. |
| [Time zones](#time_zone) | `form.NewTimeZoneSelect` | A pointer to a field | Offers the IANA time zones. |
| [Countries](#country) | `form.NewCountrySelect` | A pointer to a field | Offers the countries of ISO 3166-1. |
| [Currencies](#currency) | `form.NewCurrencySelect` | A pointer to a field | Offers the currencies of ISO 4217. |
| [Languages](#language) | `form.NewLanguageSelect` | A pointer to a field | Offers the languages of BCP 47. |
| [Some of the codes](#only) | `Only` | Codes | Offers these codes alone. |
| [Codes at the top](#preferred) | `Preferred` | Codes | Shows these codes before the others. |
| [Default](#default) | `Default` | A value of the column | Starts the create page with a choice. |
| [Default for the user](#default_with) | `DefaultFunc` | `func(ctx context.Context) (V, error)` | Starts the create page with the request's choice. |
| [Multiple selection](#multiple) | `Multiple` | Nothing | States that the user chooses several. |
| [Minimum count](#min_items) | `MinItems` | `int` | Requires a number of choices. |
| [Maximum count](#max_items) | `MaxItems` | `int` | Limits the number of choices. |
| [Stored order](#reorderable) | `Reorderable` | Nothing | Lets the user order the choices. |
| [Processing limit](#max_items_for_processing) | `MaxItemsForProcessing` | `int` | Caps the values that one request may send. |
| [Unbounded processing](#without_max_items_for_processing) | `WithoutMaxItemsForProcessing` | Nothing | Removes the processing limit. |
| [Choices used by siblings](#distinct_sibling_options) | `DistinctSiblingOptions` | Nothing | Refuses a choice that another item holds. |
| [Search input](#searchable) | `Searchable` | Nothing | Filters the choices by label. |
| [Search delay](#search_debounce) | `SearchDebounce` | `time.Duration` | Waits for a pause before the server searches. |
| [Option descriptions](#descriptions) | `Descriptions` | A map of words or catalog labels, by value | Puts text under some options. |
| [Option icons](#icons) | `Icons` | `map[string]schema.Icon`, by value | Puts an icon before some options. |
| [Unavailable choices](#disabled_options_with) | `DisabledOptionsFunc`, `DisabledOptions` | `func(value string) bool`, or values | Shows some options and refuses them. |
| [Initial loading text](#loading_message) | `LoadingMessage` | Words or an `i18n.Label` | Shows while the first options load. |
| [Search progress text](#searching_message) | `SearchingMessage` | Words or an `i18n.Label` | Shows while a search runs. |
| [No matching choices](#no_search_results_message) | `NoSearchResultsMessage` | Words or an `i18n.Label` | Shows when a search finds nothing. |
| [Empty choice list](#no_options_message) | `NoOptionsMessage` | Words or an `i18n.Label` | Shows when there is no option. |
| [Search invitation](#search_prompt) | `SearchPrompt` | Words or an `i18n.Label` | Shows while the search is empty. |
| [Clearing a choice](#without_selectable_placeholder) | `WithoutSelectablePlaceholder` | Nothing | Removes the empty option and the clear button. |
| [Opening side](#position) | `Position` | `schema.SelectPosition` | Sets the side that the list opens on. |
| [Single-line labels](#without_option_label_wrapping) | `WithoutOptionLabelWrapping` | Nothing | Cuts long labels to one line. |
| [Leading text](#prefix) | `Prefix` | Words or an `i18n.Label` | Puts text before the control. |
| [Trailing text](#suffix) | `Suffix` | Words or an `i18n.Label` | Puts text after the control. |
| [Leading icon](#prefix_icon) | `PrefixIcon` | `schema.Icon` | Puts an icon before the control. |
| [Trailing icon](#suffix_icon) | `SuffixIcon` | `schema.Icon` | Puts an icon after the control. |

An `i18n.Label` is a [key of your own catalog](../../panels/languages.md#label-your-own-fields-from-a-catalog), which reads in the request's locale. [Field basics](field-basics.md) covers the setters that every field shares, and [Relationship selects](relationship-select.md) the choices of related records: `Relationship` chooses a related record by its key, and `form.NewBelongsToManySelect` the records of a many-to-many relationship.

## Options and values

A select takes its options from one source: fixed options from `Options`, `EnumOptions` and `OptionGroups`, or else `Boolean`, `Relationship`, `OptionsFunc` or `SearchResultsFunc` alone. The [codes of a standard](#codes-of-a-standard) have constructors of their own. Each call that gives fixed options adds them after those of the calls before it, and the groups of `OptionGroups` follow the options without a group. Each value is the text that the browser submits. A save accepts only the values of the options, and any other value is a field error.

A select with no source, or with two, stops the boot, since no save could choose a value:

```text
the country select needs one source of options: Options, EnumOptions, OptionGroups, Boolean, Relationship, OptionsFunc or SearchResultsFunc
```

A source that gives no option boots, such as `EnumOptions` with no values or a function whose query finds nothing that day, and a save then chooses no value.

### Declared choices [#options-1]

`Options` takes options in the order the select shows them, each from `form.Option(value, label)`, whose label is words or a catalog's label, which reads in the request's locale. This order form offers three statuses, each labelled with what happens next.

::include[../../../go/examples/shop/docs/forms/select/admin/order_forms.go#forms/select/3]{meta='title="admin/order_forms.go"'}

[`Select.Options` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Select.Options)

### Enum choices [#enum_options]

`EnumOptions` takes the values to offer, such as every constant of an enum type, in the order you pass them. Each option writes the value as `fmt.Sprint` prints it, such as `shipped`, which stays the same when its label changes. It shows the value's `Label`, as `form.Labeled` describes. Here it offers every order status.

::include[../../../go/examples/shop/docs/forms/select/admin/order_forms.go#forms/select/4]{meta='title="admin/order_forms.go"'}

`Label` returns words, or an `i18n.Label` of your catalog, which each request reads in its own locale. A string type's constants can be the catalog's keys, so that `Label` returns `catalog.Label(s)`. Radios, checkbox lists, toggle buttons, select columns, select filters and select constraints read `EnumOptions` the same way.

[`Select.EnumOptions` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Select.EnumOptions)

### Grouped choices [#option_groups]

`OptionGroups` puts options under headings, each group from `form.NewOptionGroup(label, options...)`. A heading is words or a catalog's label, which reads in the request's locale, and a group's `EnumOptions` labels an enum's constants as the select's does. The customer's countries sit under **North America** and **Europe**. A value is one option across all the groups.

::include[../../../go/examples/shop/docs/forms/select/admin/customer_forms.go#forms/select/5]{meta='title="admin/customer_forms.go"'}

[`Select.OptionGroups` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Select.OptionGroups)

### Boolean choices [#boolean]

`Boolean` offers **Yes** and **No** for a `bool` field, the catalog's `values.true` and `values.false` in the request's locale, here whether the home page features a product. It writes a boolean.

::include[../../../go/examples/shop/docs/forms/select/admin/products.go#forms/select/6]{meta='title="admin/products.go"'}

[`Select.Boolean` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Select.Boolean)

### Dependent choices [#options_with]

`OptionsFunc` finds the options from the values of other fields of the form, which you pass as pointers after the callback. The callback receives their values as text, in the same order, and runs on the server, so it may query the database. It returns `schema.SelectOption` values, whose words it writes in the request's locale. `OptionsFunc` without a field stops the boot.

The browser asks the panel's field-options endpoint for the options as the user changes a parent. A parent without a value offers no options, and the callback doesn't run. A save accepts only the options of the parents' submitted values, or on an edit, of the record's value for a parent that the request leaves out. [Make options follow other fields](dependent-options.md) walks through a country and its regions.

[`Select.OptionsFunc` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Select.OptionsFunc)

### Remote search [#search_results_with]

`SearchResultsFunc` sends the typed text to a function on the server, which may query the database or another service, and makes the select searchable. Here `countriesMatching` searches eight names whatever their case and returns at most 50 options. `shippingCountry` labels the chosen values.

::include[../../../go/examples/shop/docs/forms/select/admin/shipping_countries.go#forms/select/7]{meta='title="admin/shipping_countries.go"'}

A remote search needs `OptionLabelsFunc`, without which the boot stops:

```text
the shipping_country select finds its options with SearchResultsFunc and labels none of its values: add OptionLabelsFunc, which labels the record's values and checks a write's
```

`DisabledOptions` or `DisabledOptionsFunc` beside it stops the boot too.

[`Select.SearchResultsFunc` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Select.SearchResultsFunc)

### Selected labels [#option_label_with]

`OptionLabelsFunc` takes the chosen values, as the column or a list's items hold them, and returns an option for each value that it labels, leaving out any other. The edit page labels the record's values with it before the user searches. A save that changes the value runs it too, and a value that it leaves out is a field error. This order form keeps the country's value and shows its label in capitals, as the carrier's labels print it.

::include[../../../go/examples/shop/docs/forms/select/admin/carrier_labels.go#forms/select/8]{meta='title="admin/carrier_labels.go"'}

`OptionLabelsFunc` without `SearchResultsFunc` stops the boot. A relationship's options take their labels from the related records, with [`OptionLabelFunc`](relationship-select.md#option_label_with) for a label of your own.

[`Select.OptionLabelsFunc` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Select.OptionLabelsFunc)

### Default [#default]

`Default` sets the choice that the create page starts with, and a create that leaves the field out writes it. On a list field it takes a list. The customer form starts with `models.NewsletterNewArrivals` chosen, and the edit page reads the stored list. A value that doesn't decode as the column's type stops the boot, and so does one that no fixed option holds or that `DisabledOptions` or `DisabledOptionsFunc` disables.

::include[../../../go/examples/shop/docs/forms/select/admin/customer_forms.go#forms/select/9]{meta='title="admin/customer_forms.go"'}

[`Select.Default` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Select.Default)

### Default for the user [#default_with]

`DefaultFunc` works the choice out for each request, from the user that `auth.User` reads from `ctx`, and a create that leaves the field out writes it too. Here an admin starts at **Processing** and the staff at **Pending**.

::include[../../../go/examples/shop/docs/forms/select/admin/order_forms.go#forms/select/10]{meta='title="admin/order_forms.go"'}

The callback's `V` must be a type that the column takes, which the panel checks at boot. A create checks the value that it returns against the options, as it checks one that the user chose. A select with both `Default` and `DefaultFunc` stops the boot.

[`Select.DefaultFunc` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Select.DefaultFunc)

## Codes of a standard

Four constructors offer the codes of a standard: `form.NewTimeZoneSelect`, `NewCountrySelect`, `NewCurrencySelect` and `NewLanguageSelect`. Each writes the code and shows its name in the viewer's language, and the search finds a code by that name. The names come from the browser, which shows a code that it has no name for as it is. A save takes only the codes of the standard, spelled as it spells them, so `vn` is a field error where `VN` is a country.

The field holds text, or a list of text to choose several, and any other stops the boot. So does a second source of options beside the codes. A column or an entry shows the same names with its [name formatters](../tables/text-formatting.md#country_name).

### Time zones [#time_zone]

`NewTimeZoneSelect` writes a name of the IANA database, such as `Europe/Madrid`, and shows it with its offset from UTC. Here it chooses the zone that one of the team works in.

::include[../../../go/examples/shop/docs/forms/select/admin/team_forms.go#forms/select/time-zone]{meta='title="admin/team_forms.go"'}

The list holds the zones of places, and `UTC`. A save also takes another name of one of them, such as `Asia/Saigon`, the former name of `Asia/Ho_Chi_Minh`, which a browser may report as its own. It refuses a fixed offset, such as `Etc/GMT+5`.

[`NewTimeZoneSelect` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#NewTimeZoneSelect)

### Countries [#country]

`NewCountrySelect` writes a two-letter code of ISO 3166-1. A customer whose country is `US` lives in the **United States** for a viewer in English, and in **Estados Unidos** in Spanish.

::include[../../../go/examples/shop/docs/forms/select/admin/customer_forms.go#forms/select/country]{meta='title="admin/customer_forms.go"'}

[`NewCountrySelect` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#NewCountrySelect)

### Currencies [#currency]

`NewCurrencySelect` writes a three-letter code of ISO 4217 and shows its name with the code, such as **US Dollar (USD)**. It leaves out the codes of funds, precious metals and tests.

[`NewCurrencySelect` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#NewCurrencySelect)

### Languages [#language]

`NewLanguageSelect` writes a BCP 47 tag, and offers each language that has a two-letter code. For any other tag, such as `pt-BR` or `fil`, name the languages with [`Only`](#only). Its language must be in the IANA registry, so `xx` stops the boot.

[`NewLanguageSelect` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#NewLanguageSelect)

### Some of the codes [#only]

`Only` offers the codes that it names, in the order of their names, and a save takes no other. The list is short, so it has no search input unless `Searchable` adds one. The team chooses between two languages here.

::include[../../../go/examples/shop/docs/forms/select/admin/team_forms.go#forms/select/only]{meta='title="admin/team_forms.go"'}

A code that isn't the standard's stops the boot, and so does one that `Only` names twice:

```text
the locale select offers "es_ES", which isn't a BCP 47 language tag
```

[`Select.Only` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Select.Only)

### Codes at the top [#preferred]

`Preferred` puts the codes that it names first, in your order, and the others under them. More of Shop's customers live in the United States and the United Kingdom than anywhere else, so those two lead the list. A code that the select doesn't offer, or that `Preferred` names twice, stops the boot.

::include[../../../go/examples/shop/docs/forms/select/admin/customer_forms.go#forms/select/preferred]{meta='title="admin/customer_forms.go"'}

[`Select.Preferred` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Select.Preferred)

## Several values

A select on a list field takes several choices and writes an empty list when none is chosen. A request that sends more than 500 values fails with `422` before any other rule reads them.

### Multiple selection [#multiple]

The customer's newsletters are a `*db.JSON[[]models.Newsletter]`, so the select chooses several. `Multiple` states it where the form is read, and the boot refuses it on a field of one value.

::include[../../../go/examples/shop/docs/forms/select/admin/customer_forms.go#forms/select/11]{meta='title="admin/customer_forms.go"'}

[`Select.Multiple` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Select.Multiple)

### Minimum count [#min_items]

`MinItems` refuses a list of fewer choices. Add `Required` when a choice must exist.

[`Select.MinItems` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Select.MinItems)

### Maximum count [#max_items]

`MaxItems` refuses a longer list, and the control stops offering choices once the list is full. This newsletter field takes one or two choices. `MinItems` and `MaxItems` need a list field, or the boot stops.

::include[../../../go/examples/shop/docs/forms/select/admin/customer_forms.go#forms/select/12]{meta='title="admin/customer_forms.go"'}

[`Select.MaxItems` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Select.MaxItems)

### Stored order [#reorderable]

`Reorderable` lists the chosen newsletters below the control, with buttons that move each one. A save writes the list in that order, and the customer's welcome email leads with the first.

::include[../../../go/examples/shop/docs/forms/select/admin/customer_forms.go#forms/select/13]{meta='title="admin/customer_forms.go"'}

[`Select.Reorderable` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Select.Reorderable)

### Processing limit [#max_items_for_processing]

`MaxItemsForProcessing` sets how many values a request may send before the field answers `422`, in place of 500. It bounds the server's work before any other rule reads the values, while `MaxItems` validates the user's choice.

[`Select.MaxItemsForProcessing` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Select.MaxItemsForProcessing)

### Unbounded processing [#without_max_items_for_processing]

`WithoutMaxItemsForProcessing` reads every value, however many a request sends. Keep a limit where each value costs the server work.

[`Select.WithoutMaxItemsForProcessing` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Select.WithoutMaxItemsForProcessing)

### Choices used by siblings [#distinct_sibling_options]

`DistinctSiblingOptions`, inside a [repeater](repeater.md)'s items, shows the choices that the other items hold and keeps them from being chosen. It adds `Distinct`, so a save that holds one value in two items is an error on the later item.

[`Select.DistinctSiblingOptions` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Select.DistinctSiblingOptions)

## Searching

The browser filters a select's fixed options. A relationship select and a remote search find theirs on the server.

### Search input [#searchable]

`Searchable` adds a search input that filters the options by label, here the customer's countries.

::include[../../../go/examples/shop/docs/forms/select/admin/customer_forms.go#forms/select/14]{meta='title="admin/customer_forms.go"'}

[`Select.Searchable` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Select.Searchable)

### Search delay [#search_debounce]

`SearchDebounce` waits for a pause in the typing before a relationship select or a remote search asks the server, in place of the renderer's own pause. It takes a `time.Duration`. The order form waits half a second before it looks up customers.

::include[../../../go/examples/shop/docs/forms/select/admin/order_forms.go#forms/select/15]{meta='title="admin/order_forms.go"'}

[`Select.SearchDebounce` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Select.SearchDebounce)

## Describing options

`Descriptions` and `Icons` key their text and icons by the values of the fixed options. A key that no option holds stops the boot, as in `the newsletters field's description for "weekly" matches none of its options`.

### Option descriptions [#descriptions]

`Descriptions` puts text under the label of each option that it names. `models.NewsletterDescriptions` returns what each newsletter sends.

::include[../../../go/examples/shop/docs/forms/select/admin/customer_forms.go#forms/select/16]{meta='title="admin/customer_forms.go"'}

[`Select.Descriptions` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Select.Descriptions)

### Option icons [#icons]

`Icons` puts an icon before the label of each option that it names. `statusIcons` builds the map from each status's `Icon` method.

::include[../../../go/examples/shop/docs/forms/select/admin/order_forms.go#forms/select/17]{meta='title="admin/order_forms.go"'}

[`Select.Icons` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Select.Icons)

### Unavailable choices [#disabled_options_with]

The carrier marks an order delivered, never the team. `DisabledOptionsFunc` takes each fixed option's value as text, once, when the panel registers. An option that it reports shows and can't be chosen, in the browser or on save. `DisabledOptions` takes the values to disable as a list instead.

::include[../../../go/examples/shop/docs/forms/select/admin/order_forms.go#forms/select/18]{meta='title="admin/order_forms.go"'}

[`Select.DisabledOptionsFunc` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Select.DisabledOptionsFunc)

## Messages

A select's own messages replace the catalog's wording, to tell the user what to do next. Each takes words or an `i18n.Label`, which reads in the request's locale.

### Initial loading text [#loading_message]

`LoadingMessage` shows while the first options load.

[`Select.LoadingMessage` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Select.LoadingMessage)

### Search progress text [#searching_message]

`SearchingMessage` shows while a search runs on the server.

[`Select.SearchingMessage` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Select.SearchingMessage)

### No matching choices [#no_search_results_message]

`NoSearchResultsMessage` shows when a search finds no option. Here a lookup that finds no customer sends the team to **Customers**.

::include[../../../go/examples/shop/docs/forms/select/admin/order_forms.go#forms/select/19]{meta='title="admin/order_forms.go"'}

[`Select.NoSearchResultsMessage` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Select.NoSearchResultsMessage)

### Empty choice list [#no_options_message]

`NoOptionsMessage` shows when the select has no option at all, before any search.

[`Select.NoOptionsMessage` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Select.NoOptionsMessage)

### Search invitation [#search_prompt]

`SearchPrompt` tells the user what to type while the search input is empty.

[`Select.SearchPrompt` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Select.SearchPrompt)

## Look

These setters change what the user sees and leave the stored value as it is.

### Clearing a choice [#without_selectable_placeholder]

A select on a pointer field that isn't required offers an empty option and a clear button. `WithoutSelectablePlaceholder` removes both, so the user can't go back to no choice once they made one. Add `Required` for the server to insist on a choice. In a request, an empty text chooses nothing unless an option holds it, and a text of spaces is a field error.

[`Select.WithoutSelectablePlaceholder` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Select.WithoutSelectablePlaceholder)

### Opening side [#position]

The list opens below the control, or above where there is no room below. `schema.SelectPositionTop` always opens the country list above, and `schema.SelectPositionBottom` below.

::include[../../../go/examples/shop/docs/forms/select/admin/customer_forms.go#forms/select/20]{meta='title="admin/customer_forms.go"'}

[`Select.Position` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Select.Position)

### Single-line labels [#without_option_label_wrapping]

A label wider than the list wraps. `WithoutOptionLabelWrapping` cuts it short on one line.

[`Select.WithoutOptionLabelWrapping` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Select.WithoutOptionLabelWrapping)

### Leading text [#prefix]

`Prefix` puts text before the control, which isn't part of the value. The customer form puts **Discount** before the numeric choices and writes the chosen number to the `int` column.

::include[../../../go/examples/shop/docs/forms/select/admin/customer_forms.go#forms/select/21]{meta='title="admin/customer_forms.go"'}

[`Select.Prefix` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Select.Prefix)

### Trailing text [#suffix]

`Suffix` puts text after the control. **% off** after the same choices names the unit.

::include[../../../go/examples/shop/docs/forms/select/admin/customer_forms.go#forms/select/22]{meta='title="admin/customer_forms.go"'}

[`Select.Suffix` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Select.Suffix)

### Leading icon [#prefix_icon]

`PrefixIcon` draws an icon before the control, after any leading text, here `schema.IconTruck` before the order's status.

::include[../../../go/examples/shop/docs/forms/select/admin/order_forms.go#forms/select/23]{meta='title="admin/order_forms.go"'}

[`Select.PrefixIcon` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Select.PrefixIcon)

### Trailing icon [#suffix_icon]

`SuffixIcon` draws the icon after the control, before any trailing text.

::include[../../../go/examples/shop/docs/forms/select/admin/order_forms.go#forms/select/24]{meta='title="admin/order_forms.go"'}

[`Select.SuffixIcon` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Select.SuffixIcon)

## Testing

This [test](../testing/forms.md) serves Shop's panel with the page's customers, whose country is one of five. It submits **Atlantis** as one of the staff, checks the `country` error, and checks that no customer with that email exists.

::include[../../../go/examples/shop/docs/forms/select/tests/customers_test.go#forms/select/25]{meta='title="tests/customers_test.go"'}

## See also

- Reference: [Relationship selects](relationship-select.md)
- How-to: [Make options follow other fields](dependent-options.md)
- How-to: [Validate input](validation.md)
- Testing: [Test forms](../testing/forms.md)
