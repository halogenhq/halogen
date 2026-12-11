---
title: CheckboxList
description: CheckboxList presents multiple selections as a visible list of checkboxes.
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

`CheckboxList` presents multiple selections as a visible list of checkboxes.

## Usage

`form.NewCheckboxList` takes a pointer to a field of the model that the resource's form function receives:

::include[../../../go/examples/shop/docs/forms/checkbox-list/admin/customers.go#forms/checkbox-list/1]{meta='title="admin/customers.go"'}

**Binds to:** a list field, such as a `db.JSON[[]Newsletter]` or a pointer to one for a nullable column, or a belongs-to-many relationship through `form.NewBelongsToManyCheckboxList`.

**Checked at boot:** a list field, and options from `Options` or `EnumOptions`. The server refuses a value outside the options with **The selected newsletters is invalid.** A request that checks more than 500 options fails before any other rule reads them.

<details>
<summary>Boot error</summary>

`laravel.New` returns, for Shop with a checkbox list of the newsletters over a customer's country:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's customers resource: its form: the form's component 1: the country checkbox list chooses several values, which its column, a string, can't hold: use a list column, such as a db.JSON[[]string]
the default of the country field, [], isn't a value of its column, a string
```

</details>

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Declared choices](#options-1) | `Options` | `schema.SelectOption` values, from `form.Option` | Offer options in the order given. |
| [Enum choices](#enum_options) | `EnumOptions` | values of a type with a `Label` method | Offer each value, labelled by its `Label` method. |
| [Initial value](#default) | `Default` | `...string` | Use a fixed Create value, including when a writable field is omitted from the create request. |
| [Initial value from the user](#default_with) | `DefaultFunc` | `func(ctx context.Context) (V, error)` | Compute the Create value for the request, such as for the user on `ctx`. |
| [Option descriptions](#descriptions) | `Descriptions` | `map[string]string` | Place supporting text beneath the labels of the options of its keys. |
| [Unavailable choices](#disabled_options_with) | `DisabledOptionsFunc` | `func(value string) bool` | Leave matching options visible but disabled. |
| [Minimum count](#min_items) | `MinItems` | `int` | Require at least the count of checked options when any is checked. |
| [Maximum count](#max_items) | `MaxItems` | `int` | Refuse more checked options than the count and stop the control offering more once it reaches it. |
| [Processing limit](#max_items_for_processing) | `MaxItemsForProcessing` | `int` | Cap how many values a request may carry, apart from the count rules. |
| [Unbounded processing](#without_max_items_for_processing) | `WithoutMaxItemsForProcessing` | nothing | Remove the processing cap. |
| [Option columns](#columns) | `Columns`, `ResponsiveColumns` | `int`, or `schema.Responsive[int]` | Lay the options out in fixed or responsive columns. |
| [Column filling order](#grid_direction) | `GridDirection` | `schema.GridDirection` | Fill down columns rather than across rows. |
| [Search input](#searchable) | `Searchable` | nothing | Add a search input that filters the options by label. |
| [Selecting all choices](#bulk_toggleable) | `BulkToggleable` | nothing | Offer a control that checks or clears every enabled option. |
| [Many-to-many records](#checkboxlistbelongs_to_many) | `form.NewBelongsToManyCheckboxList` | a relationship, a title column | Show the first 50 related records in scope as checkboxes and sync the checked ones when the record saves. |

The setters that every field shares, such as `Label`, `HelperText`, `ColumnSpanFull` and `VisibleFor`, are in the [form package's documentation](https://pkg.go.dev/halogenhq.dev/halogen/form). `Rules` adds any of Laravel for Go's [validation rules](https://laravel.com/go/docs/0.x/validation).

## Options and values

`Options` and `EnumOptions` each add to the list of options. An option's label describes the choice, and its value is the text that the list column's items decode from.

### Declared choices [#options-1]

`Options` offers options in the order given, each from `form.Option(value, label)`. Two options with one value, or a value that the column's items can't hold, stop the boot.

::include[../../../go/examples/shop/docs/forms/checkbox-list/admin/customers.go#forms/checkbox-list/3]{meta='title="admin/customers.go"'}

[`CheckboxList.Options` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#CheckboxList.Options)

### Enum choices [#enum_options]

`EnumOptions` offers the values it takes, in their order, each labelled by its `Label` method, as `form.Labeled` describes. An option's value is the value's text, as `fmt.Sprint` writes it, so a string type's constants store their own text. Shop's `models.Newsletters` lists the type's constants:

::include[../../../go/examples/shop/docs/forms/checkbox-list/admin/customers.go#forms/checkbox-list/4]{meta='title="admin/customers.go"'}

[`CheckboxList.EnumOptions` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#CheckboxList.EnumOptions)

### Initial value [#default]

`Default` sets the values that the Create page starts checked, which a create also writes when the request leaves the field out. The Edit page shows the stored values. A value that the column can't hold stops the boot.

::include[../../../go/examples/shop/docs/forms/checkbox-list/admin/customers.go#forms/checkbox-list/5]{meta='title="admin/customers.go"'}

[`CheckboxList.Default` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#CheckboxList.Default)

### Initial value from the user [#default_with]

`DefaultFunc` computes the Create value for each request from its context, where `auth.User[models.User](ctx)` reads the signed-in user. Its result type, `V`, must be one that the field's column takes, which the boot checks.

[`CheckboxList.DefaultFunc` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#CheckboxList.DefaultFunc)

## Describing and disabling options

A description explains an option. A disabled option stays visible, and the server refuses it when a request checks it.

### Option descriptions [#descriptions]

`Descriptions` places a line of text beneath the label of the option of each of its keys. A key that is no option's value stops the boot.

::include[../../../go/examples/shop/docs/forms/checkbox-list/admin/customers.go#forms/checkbox-list/6]{meta='title="admin/customers.go"'}

[`CheckboxList.Descriptions` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#CheckboxList.Descriptions)

### Unavailable choices [#disabled_options_with]

`DisabledOptionsFunc` shows the options whose values the function reports without letting the user check them. The function receives each option's value as text, and the server refuses those values too.

::include[../../../go/examples/shop/docs/forms/checkbox-list/admin/customers.go#forms/checkbox-list/7]{meta='title="admin/customers.go"'}

[`CheckboxList.DisabledOptionsFunc` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#CheckboxList.DisabledOptionsFunc)

## Counting

The count rules validate the checked values. The processing cap bounds a request's work before any rule reads them.

### Minimum count [#min_items]

`MinItems` requires at least the count of checked options when any is checked. Add `Required` when an empty list must fail.

[`CheckboxList.MinItems` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#CheckboxList.MinItems)

### Maximum count [#max_items]

`MaxItems` refuses a list longer than the count, and the control stops offering further options once the user reaches it.

::include[../../../go/examples/shop/docs/forms/checkbox-list/admin/customers.go#forms/checkbox-list/8]{meta='title="admin/customers.go"'}

[`CheckboxList.MaxItems` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#CheckboxList.MaxItems)

### Processing limit [#max_items_for_processing]

`MaxItemsForProcessing` caps how many values a request may carry, 500 by default, apart from the count rules. A longer list fails with **The newsletters field has more than 500 items.**, in the field's own words.

[`CheckboxList.MaxItemsForProcessing` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#CheckboxList.MaxItemsForProcessing)

### Unbounded processing [#without_max_items_for_processing]

`WithoutMaxItemsForProcessing` removes the cap. Keep a finite cap when a request must bound its work per value.

[`CheckboxList.WithoutMaxItemsForProcessing` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#CheckboxList.WithoutMaxItemsForProcessing)

## Layout

Choose how the options fill the space that the field takes. Responsive columns follow the width of the field's container.

### Option columns [#columns]

`Columns` lays the options out in as many of its columns as the container fits, each at least 14rem wide. `ResponsiveColumns` takes a `schema.Responsive[int]`, whose counts hold from container sizes up:

::include[../../../go/examples/shop/docs/forms/checkbox-list/admin/customers.go#forms/checkbox-list/9]{meta='title="admin/customers.go"'}

[`CheckboxList.Columns` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#CheckboxList.Columns)

### Column filling order [#grid_direction]

The options fill across rows. `GridDirection` with `schema.GridDirectionColumn` fills them down columns instead, column by column.

[`CheckboxList.GridDirection` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#CheckboxList.GridDirection)

### Search input [#searchable]

`Searchable` adds a search input above the options, which then shows only those whose label holds what the user types.

[`CheckboxList.Searchable` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#CheckboxList.Searchable)

### Selecting all choices [#bulk_toggleable]

`BulkToggleable` offers a control that checks or clears every enabled option. A search limits it to the matching options, and a maximum count removes it.

[`CheckboxList.BulkToggleable` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#CheckboxList.BulkToggleable)

## Many-to-many records [#checkboxlistbelongs_to_many]

`form.NewBelongsToManyCheckboxList` takes a pointer to a belongs-to-many relationship's field and the related model's title column. It shows the first 50 related records, within the scope of the related model's resource in the panel, and syncs the relationship's join rows to the checked records when the record saves. A relationship select searches beyond those 50. The boot refuses `Options` and `DisabledOptionsFunc` on such a list.

::include[../../../go/examples/shop/docs/forms/checkbox-list/admin/products.go#forms/checkbox-list/10]{meta='title="admin/products.go"'}

[`form.NewBelongsToManyCheckboxList` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#NewBelongsToManyCheckboxList)

## Testing

Submit the options a user checks, then read the record to check what was saved, and submit a value outside the options to see it refused. A create goes to the new record's edit page, which [Laravel for Go's testing guide](https://laravel.com/go/docs/0.x/testing) asserts with `AssertRedirectContains`:

::include[../../../go/examples/shop/docs/forms/checkbox-list/tests/customers_test.go#forms/checkbox-list/11]{meta='title="tests/customers_test.go"'}

## See also

- Reference: [Slider](slider.md)
- Reference: [KeyValue](key-value.md)
- Explanation: [Types, boot checks and request checks](../concepts/type-safety.md)
- Reference: [Flash data, validation and errors](../../shared/flash-and-errors.md)
