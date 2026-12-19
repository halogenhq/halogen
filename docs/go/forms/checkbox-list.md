---
title: CheckboxList
description: CheckboxList shows every option as a checkbox and writes the checked values as a list, or syncs a belongs-to-many relationship.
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

`CheckboxList` is a field that shows every option as a checkbox and writes the checked options' values as a list.

## Usage

`form.NewCheckboxList` takes a pointer to a field of the probe that the resource's form function receives. The customers resource offers the newsletters in two columns. `EnumOptions` lists every newsletter, `Descriptions` puts a line under each, and `BulkToggleable` lets the user check or clear them all at once.

::include[../../../go/examples/shop/docs/forms/checkbox-list/admin/customers.go#forms/checkbox-list/1]{meta='title="admin/customers.go"'}

**Binds to:** a list field, such as a `db.JSON[[]Newsletter]` or a pointer to one for a nullable column, whose items are text, numbers or a type defined over one. [`form.NewBelongsToManyCheckboxList`](#checkboxlistbelongs_to_many) binds to a belongs-to-many relationship instead. The create page starts with no box checked.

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
| [Initial value](#default) | `Default` | `...string` | Starts the create page with these boxes checked. |
| [Initial value from the user](#default_with) | `DefaultFunc` | `func(ctx context.Context) (V, error)` | Works the checked values out for the request. |
| [Option descriptions](#descriptions) | `Descriptions` | A map of words or catalog labels, by value | Puts a line of text under the labels of those options. |
| [Unavailable choices](#disabled_options_with) | `DisabledOptionsFunc` | `func(value string) bool` | Shows matching options disabled and refuses them. |
| [Minimum count](#min_items) | `MinItems` | `int` | Requires at least that many checked options when any is checked. |
| [Maximum count](#max_items) | `MaxItems` | `int` | Refuses more checked options than the count. |
| [Processing limit](#max_items_for_processing) | `MaxItemsForProcessing` | `int` | Caps how many values a request may carry, 500 by default. |
| [Unbounded processing](#without_max_items_for_processing) | `WithoutMaxItemsForProcessing` | None | Removes the cap. |
| [Option columns](#columns) | `Columns`, `ResponsiveColumns` | `int`, or a `schema.Responsive[int]` | Lays the options out in columns. |
| [Column filling order](#grid_direction) | `GridDirection` | `schema.GridDirection` | Fills the columns across or down. |
| [Search input](#searchable) | `Searchable` | None | Filters the options by label. |
| [Selecting all choices](#bulk_toggleable) | `BulkToggleable` | None | Checks or clears every enabled option. |
| [Many-to-many records](#checkboxlistbelongs_to_many) | `form.NewBelongsToManyCheckboxList` | A pointer to a relationship, a title column | Checks related records and syncs their join rows. |

[Field basics](field-basics.md) covers the setters that every field shares, such as `Label`, `HelperText` and `Required`. [Validation rules](validation-rules.md#lists-and-choices) lists the rules of a list and their messages, and `Rules` adds any of Laravel for Go's [validation rules](https://laravel.com/go/docs/0.x/validation).

## Options and values

A checkbox list's options come from `Options` and `EnumOptions`, which each add to the list, or from its [relationship](#checkboxlistbelongs_to_many). An option's label is what the user reads, and its value is the text that the column's items decode from.

A list that names no source of options has no value that a save could check, so the boot stops with `the newsletters checkbox list names no source of options: call Options or EnumOptions`. An `Options` call with no option boots, and a save then checks no value.

### Declared choices [#options-1]

`Options` takes options from `form.Option(value, label)`, shown in the order given, after the options of an earlier call. A label is words or an `i18n.Label`, which each request reads in its own language. Two options limit the newsletters to `models.NewsletterNewArrivals` and `models.NewsletterOffers`, in the shop's own words.

::include[../../../go/examples/shop/docs/forms/checkbox-list/admin/customers.go#forms/checkbox-list/3]{meta='title="admin/customers.go"'}

The boot stops on a value that two options share, in one call or two, and on a value that the column's items can't hold, such as text in a list of numbers.

[`CheckboxList.Options` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#CheckboxList.Options)

### Enum choices [#enum_options]

`EnumOptions` adds the values that it takes, in their order, each labelled by its `Label` method, as `form.Labeled` describes. The method returns words or an `i18n.Label`. An option's value is the value's text, as `fmt.Sprint` writes it, so a string type's constants store their own text, such as `back_in_stock`. Shop's `models.Newsletters` lists the type's constants.

::include[../../../go/examples/shop/docs/forms/checkbox-list/admin/customers.go#forms/checkbox-list/4]{meta='title="admin/customers.go"'}

[`CheckboxList.EnumOptions` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#CheckboxList.EnumOptions)

### Initial value [#default]

`Default` sets the values that the create page starts checked, and a create that leaves the field out writes them. The edit page shows the stored values. This form starts with `NewsletterNewArrivals` and `NewsletterBackInStock` checked. A value that the column can't hold stops the boot.

::include[../../../go/examples/shop/docs/forms/checkbox-list/admin/customers.go#forms/checkbox-list/5]{meta='title="admin/customers.go"'}

[`CheckboxList.Default` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#CheckboxList.Default)

### Initial value from the user [#default_with]

`DefaultFunc` works the create page's values out for each request, whose user `auth.User[models.User](ctx)` reads. A create that leaves the field out writes them too. Its result type, `V`, must be one that the field's column takes, or the boot stops. A field takes a `Default` or a `DefaultFunc`, not both.

[`CheckboxList.DefaultFunc` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#CheckboxList.DefaultFunc)

## Describing and disabling options

A description explains an option. A disabled option stays in sight, and the server refuses it.

### Option descriptions [#descriptions]

`Descriptions` puts a line of text under the label of the option of each of its keys. Shop's `models.NewsletterDescriptions` gives one for each newsletter. A key that is no option's value stops the boot with `the newsletters field's description for "weekly" matches none of its options`.

::include[../../../go/examples/shop/docs/forms/checkbox-list/admin/customers.go#forms/checkbox-list/6]{meta='title="admin/customers.go"'}

[`CheckboxList.Descriptions` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#CheckboxList.Descriptions)

### Unavailable choices [#disabled_options_with]

`DisabledOptionsFunc` receives each option's value as text and disables the options that it reports. Stock alerts stay in sight, since the store sets them up from a customer's wishlist. The function checks the value `back_in_stock`, and the server refuses that value too.

::include[../../../go/examples/shop/docs/forms/checkbox-list/admin/customers.go#forms/checkbox-list/7]{meta='title="admin/customers.go"'}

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

`Columns` lays the options out in as many of its columns as the container fits at 14rem each. `ResponsiveColumns` takes a `schema.Responsive[int]`, whose counts hold from container sizes up. This one starts in one column and switches to three from `schema.ContainerSizeMD`.

::include[../../../go/examples/shop/docs/forms/checkbox-list/admin/customers.go#forms/checkbox-list/9]{meta='title="admin/customers.go"'}

[`CheckboxList.Columns` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#CheckboxList.Columns)

### Column filling order [#grid_direction]

The options fill the columns across, row by row. `GridDirection` with `schema.GridDirectionColumn` fills them down, column by column.

[`CheckboxList.GridDirection` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#CheckboxList.GridDirection)

### Search input [#searchable]

`Searchable` adds a search input above the options, which then shows those whose label holds what the user types, whatever the case. A search that matches none shows **No options match.**

[`CheckboxList.Searchable` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#CheckboxList.Searchable)

### Selecting all choices [#bulk_toggleable]

`BulkToggleable` adds **Select all**, which checks every enabled option that the search shows, and **Deselect all** once they are all checked. A field with `MaxItems` doesn't offer it.

[`CheckboxList.BulkToggleable` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#CheckboxList.BulkToggleable)

## Many-to-many records [#checkboxlistbelongs_to_many]

`form.NewBelongsToManyCheckboxList` takes a pointer to a belongs-to-many relationship's field and the related model's title column. It shows the first 50 related records by title, within the scope of the related model's resource in the panel. A save syncs the relationship's join rows to the checked records in the save's transaction, as a [`form.NewBelongsToManySelect`](relationship-select.md#selectbelongs_to_many) does. A checked record that the user can't see stays in the list.

The product form below shows the tags in three columns under a search input.

::include[../../../go/examples/shop/docs/forms/checkbox-list/admin/products.go#forms/checkbox-list/10]{meta='title="admin/products.go"'}

The search filters the loaded records in the browser, while a belongs-to-many select searches the database past those 50. The boot refuses `Options` and `DisabledOptionsFunc` on such a list, a relationship of another kind and a title column that the related model lacks.

[`form.NewBelongsToManyCheckboxList` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#NewBelongsToManyCheckboxList)

## Testing

This [test](../testing/forms.md) creates a customer as a staff member, with the offers newsletter checked. The create goes on to the created record's edit page, which `AssertRedirectContains` checks. The test then reads the customer by email and checks that its list holds that newsletter alone.

::include[../../../go/examples/shop/docs/forms/checkbox-list/tests/customers_test.go#forms/checkbox-list/11]{meta='title="tests/customers_test.go"'}

## See also

- How-to: [Validate input](validation.md)
- Reference: [Field basics](field-basics.md)
- Reference: [Relationship selects](relationship-select.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- Testing: [Test forms](../testing/forms.md)
