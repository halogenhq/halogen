---
title: TagsInput
description: TagsInput edits short text values as chips in a list or separated text column.
type: reference
related:
  - forms/form-state
  - forms/field-basics
  - forms/validation
  - testing/forms
prerequisites:
  - forms/form-state
filament: TagsInput
---

`TagsInput` edits short text values as chips in a list or separated text column.

## Usage

`form.NewTagsInput` takes a pointer to a field of the model that the resource's form function receives:

::include[../../../go/examples/shop/docs/forms/tags-input/admin/customers.go#forms/tags-input/1]{meta='title="admin/customers.go"'}

**Binds to:** a list of text, such as a `db.JSON[[]string]` or a `[]string`, or a pointer to one for a nullable column. `form.NewSeparatedTagsInput` binds to a `string` or `*string` column.

**Checked at boot:** the field's type, and a separator that holds more than whitespace.

<details>
<summary>Boot error</summary>

`laravel.New` returns, for Shop with a tags input over a product's name:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's products resource: its form: the form's component 1: the name tags input collects a list, which its column, of type string, can't hold: use a list column, such as a db.JSON[[]string], or NewSeparatedTagsInput
```

</details>

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Suggested tags](#suggestions) | `Suggestions` | `...string` | Offer matching tags without restricting the user to them. |
| [Tag commit keys](#split_keys) | `SplitKeys` | `...schema.SplitKey` | Commit pending text with the given keys as well as Enter. |
| [Text before a tag](#tag_prefix) | `TagPrefix` | `string` or an `i18n.Label` | Show text before each chip's value without storing it. |
| [Text after a tag](#tag_suffix) | `TagSuffix` | `string` or an `i18n.Label` | Show text after each chip's value without storing it. |
| [Chip color](#color) | `Color` | `schema.Color` | Draw the chips in a semantic color. |
| [Minimum count](#min_items) | `MinItems` | `int` | Require at least that many tags when any is given. |
| [Maximum count](#max_items) | `MaxItems` | `int` | Refuse a list of more tags than the count. |
| [Rules for each tag](#tag_rules) | `TagRules` | `...validation.Rule` | Validate each tag with Laravel for Go's rules. |
| [Stored order](#reorderable) | `Reorderable` | None | Let the user reorder the chips, and save that order. |
| [Movement buttons](#reorderable_with_buttons) | `ReorderableWithButtons` | None | Add back and forth buttons beside the drag handles. |
| [Processing limit](#max_items_for_processing) | `MaxItemsForProcessing` | `int` | Cap the tags a request may send before any other rule reads them. |
| [Unbounded processing](#without_max_items_for_processing) | `WithoutMaxItemsForProcessing` | None | Remove that cap. |
| [Whitespace removal](#trim) | `Trim` | None | Remove the whitespace around each tag before validation. |
| [Preserved whitespace](#without_trim) | `WithoutTrim` | None | Keep the whitespace around each tag. |
| [Character removal](#strip_characters) | `StripCharacters` | `...string` | Remove the given characters before trimming and validation. |

[Field basics](field-basics.md) covers the setters that every field shares, such as `Label`, `HelperText`, `Required` and `VisibleFor`. [Validation rules](validation-rules.md) gives the list rules' messages, and `Rules` adds any of Laravel for Go's [validation rules](https://laravel.com/go/docs/0.x/validation) to the list as a whole.

## Text storage with a separator [#tagsinputseparated]

`form.NewSeparatedTagsInput` joins the tags into a text column and splits that text on the Edit page. Typing the separator commits the pending text, and a separator of nothing but whitespace stops the boot. Clearing a nullable column's tags writes `null`.

::include[../../../go/examples/shop/docs/forms/tags-input/admin/fields.go#forms/tags-input/3]{meta='title="admin/products.go"'}

[`NewSeparatedTagsInput` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#NewSeparatedTagsInput)

## Adding tags

Enter commits the pending text, and so does leaving the field. Escape discards it. Backspace in an empty input removes the last chip. The browser trims the tags that the user adds, and drops blanks and duplicates.

### Suggested tags [#suggestions]

`Suggestions` offers matching tags as the user types, and the user may still add others: the rules for each tag decide what the field accepts. Each call adds to the earlier ones.

[`TagsInput.Suggestions` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TagsInput.Suggestions)

### Tag commit keys [#split_keys]

`SplitKeys` commits the pending text on each of the given keys as well as Enter. Tab commits text that isn't empty, and moves the focus when the input is empty.

::include[../../../go/examples/shop/docs/forms/tags-input/admin/fields.go#forms/tags-input/4]{meta='title="admin/customers.go"'}

[`TagsInput.SplitKeys` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TagsInput.SplitKeys)

## Look

These options change how the chips look and leave the stored tags alone. The text around a tag takes words or a label of one of your [catalogs](../panels/languages.md#label-your-own-fields-from-a-catalog).

### Text before a tag [#tag_prefix]

`TagPrefix` shows text before each chip's value, which the tag doesn't hold.

::include[../../../go/examples/shop/docs/forms/tags-input/admin/fields.go#forms/tags-input/5]{meta='title="admin/customers.go"'}

[`TagsInput.TagPrefix` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TagsInput.TagPrefix)

### Text after a tag [#tag_suffix]

`TagSuffix` shows text after each chip's value, which the tag doesn't hold.

::include[../../../go/examples/shop/docs/forms/tags-input/admin/fields.go#forms/tags-input/6]{meta='title="admin/customers.go"'}

[`TagsInput.TagSuffix` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TagsInput.TagSuffix)

### Chip color [#color]

`Color` draws the chips in a semantic color, such as `schema.ColorInfo`. Without it, they're neutral.

::include[../../../go/examples/shop/docs/forms/tags-input/admin/fields.go#forms/tags-input/7]{meta='title="admin/customers.go"'}

[`TagsInput.Color` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TagsInput.Color)

## Validation

The count rules constrain the list, and the rules for each tag constrain each member. A request of more than 500 tags fails with `422` before any rule reads its tags, unless the processing limit says otherwise.

### Minimum count [#min_items]

`MinItems` requires at least that many tags when any is given. Add `Required` when an empty list must fail.

[`TagsInput.MinItems` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TagsInput.MinItems)

### Maximum count [#max_items]

`MaxItems` refuses a list of more tags, and the control stops offering more once it holds that many.

[`TagsInput.MaxItems` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TagsInput.MaxItems)

### Rules for each tag [#tag_rules]

`TagRules` runs Laravel for Go's validation rules on each tag. A tag that fails reports its error under its position, such as `tags.2`.

::include[../../../go/examples/shop/docs/forms/tags-input/admin/fields.go#forms/tags-input/8]{meta='title="admin/customers.go"'}

[`TagsInput.TagRules` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TagsInput.TagRules)

### Processing limit [#max_items_for_processing]

`MaxItemsForProcessing` caps the tags that a request may send, apart from the count that the user sees. The default is 500.

[`TagsInput.MaxItemsForProcessing` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TagsInput.MaxItemsForProcessing)

### Unbounded processing [#without_max_items_for_processing]

`WithoutMaxItemsForProcessing` reads a request however many tags it holds. Keep a finite cap when requests must bound the work that each tag costs.

[`TagsInput.WithoutMaxItemsForProcessing` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TagsInput.WithoutMaxItemsForProcessing)

## Order

The ordering controls change the sequence that the list stores.

### Stored order [#reorderable]

`Reorderable` lets the user drag the chips, or move them with the keyboard, and saves the chosen order in the list column.

::include[../../../go/examples/shop/docs/forms/tags-input/admin/fields.go#forms/tags-input/9]{meta='title="admin/customers.go"'}

[`TagsInput.Reorderable` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TagsInput.Reorderable)

### Movement buttons [#reorderable_with_buttons]

`ReorderableWithButtons` also gives each chip buttons that move it back and forth, beside its drag handle.

::include[../../../go/examples/shop/docs/forms/tags-input/admin/fields.go#forms/tags-input/10]{meta='title="admin/customers.go"'}

[`TagsInput.ReorderableWithButtons` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TagsInput.ReorderableWithButtons)

## Cleaning the value

The server cleans each tag before it validates it. [Form values and their lifecycle](form-state.md) gives the order of the steps.

### Whitespace removal [#trim]

`Trim` removes the whitespace around each tag. A text field trims by default, unless the panel's `FormDefaults` say `WithoutTrim`, so `Trim` matters on a panel that keeps whitespace. The browser trims the tags it adds either way.

[`TagsInput.Trim` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TagsInput.Trim)

### Preserved whitespace [#without_trim]

`WithoutTrim` keeps the whitespace that a request sends around each tag, whatever the panel's form defaults say. Tags added in the browser stay trimmed there.

[`TagsInput.WithoutTrim` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TagsInput.WithoutTrim)

### Character removal [#strip_characters]

`StripCharacters` removes every occurrence of the given characters before trimming and validation. Each call adds to the characters of the earlier ones.

::include[../../../go/examples/shop/docs/forms/tags-input/admin/fields.go#forms/tags-input/11]{meta='title="admin/customers.go"'}

[`TagsInput.StripCharacters` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TagsInput.StripCharacters)

## Testing

Submit a rejected value and an accepted value, then read the record again to check what was saved. An update validates the whole form, so send every field that the Edit page sends. A JSON request answers `422` with the errors by field, which [Laravel for Go's testing guide](https://laravel.com/go/docs/0.x/testing) asserts with `AssertUnprocessable` and `AssertInvalid`. [Test forms](../testing/forms.md) covers the rest of a form's tests.

::include[../../../go/examples/shop/docs/forms/tags-input/tests/customers_test.go#forms/tags-input/12]{meta='title="tests/customers_test.go"'}

## See also

- How-to: [Validate input](validation.md)
- Reference: [Field basics](field-basics.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- Testing: [Test forms](../testing/forms.md)
