---
title: CheckboxList
description: CheckboxList shows every option as a checkbox and writes the checked values as a list, syncs a belongs-to-many relationship, or keeps a related value.
type: reference
related:
  - forms/form-state
  - forms/field-basics
  - forms/validation
  - extending/custom-components
  - testing/forms
prerequisites:
  - forms/form-state
filament: CheckboxList
---

`CheckboxList` is a field that shows every option as a checkbox and writes the checked options' values as a list.

## Usage

`form.NewCheckboxList` takes a pointer to a field of the probe that the resource's form function receives. The customers resource offers the newsletters in two columns. `EnumOptions` lists every newsletter, `Descriptions` puts a line under each, and `BulkToggleable` lets the user check or clear them all at once.

::include[../../../go/examples/shop/docs/forms/checkbox-list/admin/customers.go#forms/checkbox-list/1]{meta='title="admin/customers.go"'}

**Binds to:** a list field, such as a `db.JSON[[]Newsletter]` or a pointer to one for a nullable column, whose items are text, numbers or a type defined over one. [`form.NewBelongsToManyCheckboxList`](#checkboxlistbelongs_to_many) binds to a belongs-to-many relationship, and [`form.NewRelatedCheckboxList`](#checkboxlistrelated) to a related value in rows of your own. The create page starts with no box checked.

**Checked at boot:** a list field, a source of options, and option values that are distinct and that the column's items hold. The server checks each checked value against the options.

<details>
<summary>Boot error</summary>

For Shop with a checkbox list of the newsletters over a customer's country, `laravel.New` returns:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's customers resource: its form: the form's component 1: the country checkbox list chooses several values, which its column, of type string, can't hold: use a list column, such as a db.JSON[[]string]
```

</details>

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Declared choices](#options-1) | `Options` | `...form.SelectOption`, from `form.Option` | Adds options in the order given. |
| [Enum choices](#enum_options) | `EnumOptions` | Values of a type with a `Label` method | Adds each value, labelled by its `Label` method. |
| [Grouped choices](#option_groups) | `OptionGroups` | Groups from `form.NewOptionGroup` | Adds options under headings, after those without one. |
| [Initial value](#default) | `Default` | `...string` | Starts the create page with these boxes checked. |
| [Initial value from the user](#default_with) | `DefaultFunc` | `func(ctx context.Context) (V, error)` | Works the checked values out for the request. |
| [Option descriptions](#descriptions) | `Descriptions` | A map of words or catalog labels, by value | Puts a line of text under the labels of those options. |
| [Unavailable choices](#disabled_options_with) | `DisabledOptionsFunc` | `func(ctx context.Context, value string) bool` | Shows the options that it reports disabled, for each request, and refuses them. |
| [Minimum count](#min_items) | `MinItems` | `int` | Requires at least that many checked options when any is checked. |
| [Maximum count](#max_items) | `MaxItems` | `int` | Refuses more checked options than the count. |
| [Processing limit](#max_items_for_processing) | `MaxItemsForProcessing` | `int` | Caps how many values a request may carry, 500 by default. |
| [Unbounded processing](#without_max_items_for_processing) | `WithoutMaxItemsForProcessing` | None | Removes the cap. |
| [Option columns](#columns) | `Columns`, `ResponsiveColumns` | `int`, or a `schema.Responsive[int]` | Lays the options out in columns. |
| [Column filling order](#grid_direction) | `GridDirection` | `schema.GridDirection` | Fills the columns across or down. |
| [Search input](#searchable) | `Searchable` | None | Filters the options by label. |
| [Selecting all choices](#bulk_toggleable) | `BulkToggleable` | None | Checks or clears every enabled option. |
| [Many-to-many records](#checkboxlistbelongs_to_many) | `form.NewBelongsToManyCheckboxList` | A pointer to a relationship, a title column | Checks related records and syncs their join rows. |
| [Options of a related value](#checkboxlistrelated) | `form.NewRelatedCheckboxList` | A pointer to the probe's field and a related value | Checks the options that the value gives each record and user, and saves through the value. |

[Field basics](field-basics.md) covers the setters that every field shares, such as `Label`, `HelperText` and `Required`. [Validation rules](validation-rules.md#lists-and-choices) lists the rules of a list and their messages, and `Rules` adds any of Laravel Go's [validation rules](https://laravel.com/go/docs/0.x/validation).

## Options and values

A checkbox list's options come from `Options`, `EnumOptions` and `OptionGroups`, which each add to the list, from its [relationship](#checkboxlistbelongs_to_many), or from its [related value](#checkboxlistrelated). An option's label is what the user reads, and its value is the text that the column's items decode from.

A list that names no source of options has no value that a save could check, so the boot stops with `the newsletters checkbox list names no source of options: call Options, EnumOptions or OptionGroups`. An `Options` call with no option boots, and a save then checks no value.

### Declared choices [#options-1]

`Options` takes options from `form.Option(value, label)`, shown in the order given, after the options of an earlier call. A label is words or an `i18n.Label`, which each request reads in its own language. Two options limit the newsletters to `models.NewsletterNewArrivals` and `models.NewsletterOffers`, in the shop's own words.

::include[../../../go/examples/shop/docs/forms/checkbox-list/admin/customers.go#forms/checkbox-list/3]{meta='title="admin/customers.go"'}

The boot stops on a value that two options share, in one call or two, and on a value that the column's items can't hold, such as text in a list of numbers.

[`CheckboxList.Options` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#CheckboxList.Options)

### Enum choices [#enum_options]

`EnumOptions` adds the values that it takes, in their order, each labelled by its `Label` method, as `form.Labeled` describes. The method returns words or an `i18n.Label`. An option's value is the value's text, as `fmt.Sprint` writes it, so a string type's constants store their own text, such as `back_in_stock`. Shop's `models.Newsletters` lists the type's constants.

::include[../../../go/examples/shop/docs/forms/checkbox-list/admin/customers.go#forms/checkbox-list/4]{meta='title="admin/customers.go"'}

[`CheckboxList.EnumOptions` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#CheckboxList.EnumOptions)

### Grouped choices [#option_groups]

`OptionGroups` takes groups from `form.NewOptionGroup(heading, options...)`, whose `EnumOptions` adds an enum's values too, and shows each group under its heading after the options without one, as a [select's groups](select.md#option_groups) show. A heading is words or an `i18n.Label`, which each request reads in its own language. A value is one option across the groups, so the boot stops on two groups that share one. Here the newsletters that save the customer money sit under **Savings**.

::include[../../../go/examples/shop/docs/forms/checkbox-list/admin/customers.go#forms/checkbox-list/option-groups]{meta='title="admin/customers.go"'}

The control draws each group as a group of checkboxes named by its heading, which a screen reader announces. A search hides a group that keeps no matching option, and **Select all** checks the options of every group.

[`CheckboxList.OptionGroups` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#CheckboxList.OptionGroups)

### Initial value [#default]

`Default` sets the values that the create page starts checked, and a create that leaves the field out writes them. The edit page shows the stored values. This form starts with `NewsletterNewArrivals` and `NewsletterBackInStock` checked. A value that the column can't hold stops the boot, and so does one that no fixed option holds.

::include[../../../go/examples/shop/docs/forms/checkbox-list/admin/customers.go#forms/checkbox-list/5]{meta='title="admin/customers.go"'}

[`CheckboxList.Default` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#CheckboxList.Default)

### Initial value from the user [#default_with]

`DefaultFunc` works the create page's values out for each request, whose user `auth.User[models.User](ctx)` reads. A create that leaves the field out checks them against the options and writes them too. Its result type, `V`, must be one that the field's column takes, or the boot stops. A field takes a `Default` or a `DefaultFunc`, not both.

[`CheckboxList.DefaultFunc` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#CheckboxList.DefaultFunc)

## Describing and disabling options

A description explains an option. A disabled option stays in sight, and the server refuses it.

### Option descriptions [#descriptions]

`Descriptions` puts a line of text under the label of the option of each of its keys. Shop's `models.NewsletterDescriptions` gives one for each newsletter. A key that is no option's value stops the boot with `the newsletters field's description for "weekly" matches none of its options`.

::include[../../../go/examples/shop/docs/forms/checkbox-list/admin/customers.go#forms/checkbox-list/6]{meta='title="admin/customers.go"'}

[`CheckboxList.Descriptions` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#CheckboxList.Descriptions)

### Unavailable choices [#disabled_options_with]

`DisabledOptionsFunc` receives the request's context and each option's value as text, and disables the options that it reports. Stock alerts stay in sight, since the store sets them up from a customer's wishlist. The function checks the value `back_in_stock` and reads nothing of the request, so it takes `_ context.Context`.

::include[../../../go/examples/shop/docs/forms/checkbox-list/admin/customers.go#forms/checkbox-list/7]{meta='title="admin/customers.go"'}

The panel calls the function on each request: for the page's schema, with the user who opens the page, and for the save, with the user who saves. `auth.User[models.User](ctx)` reads the user, and a catalog's `Message(ctx, key)` the request's language, so a function that reports `"offers"` for a user whose `Role` isn't `models.RoleAdmin` keeps the offers newsletter for the admins. A disabled option shows its state, checked or not, and the user can't change it. The server refuses a save that checks it with **The selected newsletters is invalid.**

A [relationship's](#checkboxlistbelongs_to_many) or a [related value's](#checkboxlistrelated) list disables none with `DisabledOptionsFunc`, and the boot stops on one that calls it.

[`CheckboxList.DisabledOptionsFunc` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#CheckboxList.DisabledOptionsFunc)

## Counting

The counts bound what the user checks. The processing limit bounds what the server reads.

The server refuses a value outside the enabled options with **The selected newsletters is invalid.** An empty list passes, so add `Required` when the user must check at least one box.

### Minimum count [#min_items]

`MinItems` requires at least that many checked options once any is checked.

[`CheckboxList.MinItems` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#CheckboxList.MinItems)

### Maximum count [#max_items]

`MaxItems` refuses a longer list. This field takes two newsletters at most. Once two are checked, the control disables the other boxes.

::include[../../../go/examples/shop/docs/forms/checkbox-list/admin/customers.go#forms/checkbox-list/8]{meta='title="admin/customers.go"'}

[`CheckboxList.MaxItems` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#CheckboxList.MaxItems)

### Processing limit [#max_items_for_processing]

`MaxItemsForProcessing` caps how many values a request may carry, 500 by default. A longer list answers `422` with **The newsletters field has more than 500 items.**, before the field's other rules read the values.

[`CheckboxList.MaxItemsForProcessing` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#CheckboxList.MaxItemsForProcessing)

### Unbounded processing [#without_max_items_for_processing]

`WithoutMaxItemsForProcessing` removes the cap. Keep one where a request must bound its work.

[`CheckboxList.WithoutMaxItemsForProcessing` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#CheckboxList.WithoutMaxItemsForProcessing)

## Layout

The space and the search fit the number of options.

### Option columns [#columns]

`Columns` lays the options out in as many of its columns as the container fits at 14rem each. `ResponsiveColumns` takes a `schema.Responsive[int]`, whose counts hold from container sizes up. This one starts in one column and switches to three from `schema.ContainerSizeMD`. Each group lays its options out in the same columns.

::include[../../../go/examples/shop/docs/forms/checkbox-list/admin/customers.go#forms/checkbox-list/9]{meta='title="admin/customers.go"'}

[`CheckboxList.Columns` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#CheckboxList.Columns)

### Column filling order [#grid_direction]

The options fill the columns across, row by row. `GridDirection` with `schema.GridDirectionColumn` fills them down, column by column.

[`CheckboxList.GridDirection` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#CheckboxList.GridDirection)

### Search input [#searchable]

`Searchable` adds a search input above the options, which then shows those whose label holds what the user types, whatever the case. A search that matches none shows **No options match.**

[`CheckboxList.Searchable` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#CheckboxList.Searchable)

### Selecting all choices [#bulk_toggleable]

`BulkToggleable` adds **Select all**, which checks every enabled option that the search shows, and **Deselect all** once they are all checked. A disabled option keeps its state through both. A field with `MaxItems` doesn't offer it.

[`CheckboxList.BulkToggleable` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#CheckboxList.BulkToggleable)

## Many-to-many records [#checkboxlistbelongs_to_many]

`form.NewBelongsToManyCheckboxList` takes a pointer to a belongs-to-many relationship's field and the related model's title column. It shows the first 50 related records by title, within the scope of the related model's resource in the panel. A save syncs the relationship's join rows to the checked records in the save's transaction, as a [`form.NewBelongsToManySelect`](relationship-select.md#selectbelongs_to_many) does. A checked record that the user can't see stays in the list.

The product form below shows the tags in three columns under a search input.

::include[../../../go/examples/shop/docs/forms/checkbox-list/admin/products.go#forms/checkbox-list/10]{meta='title="admin/products.go"'}

The search filters the loaded records in the browser, while a belongs-to-many select searches the database past those 50. The boot refuses `Options` and `DisabledOptionsFunc` on such a list, a relationship of another kind and a title column that the related model lacks.

[`form.NewBelongsToManyCheckboxList` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#NewBelongsToManyCheckboxList)

## Options of a related value [#checkboxlistrelated]

`form.NewRelatedCheckboxList[M]` checks the options of a [related value](../../extending/custom-components.md#keep-a-related-value-in-your-own-tables), which keeps the field's value in rows of your own and gives its options for each record and request, such as the abilities that a role may hold, grouped by what they guard and disabled where the editor lacks them. It takes a pointer to a field of the probe that no column holds, tagged `db:"-"` with a json name, such as Shop's ``TagSlugs []string `json:"tag_slugs,omitzero" db:"-"` ``, and the value, a `form.RelatedValue[M, V]` that implements [`form.RelatedOptioner[M]`](https://pkg.go.dev/halogenhq.dev/halogen/form#RelatedOptioner) too.

`Options` takes the request's context, which carries its user and locale, and the record that the page shows with its value loaded, nil on create. It returns a `schema.CheckboxListOptions`: `Options` without a heading, then `OptionGroups` under theirs, in the order given, each option's label in words, with its `Description` under it, and `DisabledOptions`, the values that the user can't change. Here the field `tag_slugs` keeps a product's tags by slug in its `product_tag` rows, the rows of its `tags` relation, and only an admin puts a product on sale.

::include[../../../go/examples/shop/docs/forms/checkbox-list/admin/products.go#forms/checkbox-list/related]{meta='title="admin/products.go"'}

The page loads the options from the field's options route, `GET {resource}/fields/{name}/options?record={key}`, with no `record` on the create page, and draws them as the list's own. The route answers a user who sees the field: with a record, one whom the resource's policy lets view or edit it, and on create, one whom it lets list or create the records. A record outside the user's scope is a `404`, and a record that they may neither view nor edit a `403`. The View page shows the list with its boxes disabled. A value that the record holds and that no option shows stays checked.

`Load` reads the value, and `Check` and `Save` write it in the save's transaction, as for a [`form.NewRelatedCustomField`](../../extending/custom-components.md#give-a-field-a-column-and-an-entry-the-value) field. Before `Check`, the save refuses a value that is neither an option nor held by the record, and a disabled option that the record doesn't hold, with **The selected tag slugs is invalid.** A value that leaves out a disabled option that the record holds reaches `Check` and `Save` as sent, so the value decides whether to keep it. A save that fails after `Save` wrote its rows rolls them back with the record.

The options come from the value alone, so the boot stops on such a list with `Options`, `EnumOptions`, `OptionGroups`, `Descriptions` or `DisabledOptionsFunc`, and on a value that isn't a `form.RelatedOptioner`, with `the tag_slugs checkbox list offers the options of its related value, which offers none: implement form.RelatedOptioner, its Options method`. `Columns`, `Searchable`, `BulkToggleable` and the counts work as on any list.

[`form.NewRelatedCheckboxList` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#NewRelatedCheckboxList)

## Testing

This [test](../testing/forms.md) creates a customer as a staff member, with the offers newsletter checked. The create goes on to the created record's edit page, which `AssertRedirectContains` checks. The test then reads the customer by email and checks that its list holds that newsletter alone.

::include[../../../go/examples/shop/docs/forms/checkbox-list/tests/customers_test.go#forms/checkbox-list/11]{meta='title="tests/customers_test.go"'}

A related value's options are JSON from the field's options route, which a test reads with `GetJSON(..).JSON[schema.CheckboxListOptions]()`, and its save is an update of the record, as `PatchJSON` sends it.

## See also

- How-to: [Keep a related value in your own tables](../../extending/custom-components.md#keep-a-related-value-in-your-own-tables)
- Reference: [Field basics](field-basics.md)
- Reference: [Relationship selects](relationship-select.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- Testing: [Test forms](../testing/forms.md)
