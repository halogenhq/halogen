---
title: Validation rules
description: Find the arguments, rule names and default messages of each validation rule that a field offers.
type: reference
related:
  - forms/validation
  - forms/field-basics
  - forms/text-input
  - forms/date-time-picker
  - testing/forms
prerequisites:
  - forms/form-state
filament: Validation
---

Choose a rule by the value you need to check. The panel runs each rule that applies on the server, the constraints that the browser also enforces included.

## Reading the rule tables

Each row lists a setter's arguments, its rule name and its default English error. `:attribute` expands to the field's label unless `ValidationAttribute` names it otherwise. Parameters such as `:min` come from the rule. Translations and `ValidationMessage` can change the message.

The rule name is what `ValidationMessage` takes as a `form.RuleKind`: a constant such as `form.RuleKindMaxLength`, whose value is `max`, or a conversion such as `form.RuleKind("alpha")`. Rules that share a name share an override: `form.RuleKindMaxLength`, `form.RuleKindMaxValue` and `form.RuleKindMaxItems` are all `max`.

Most rules skip a blank or absent value. Add a requirement to refuse one. Rules don't run on a field that the request doesn't write, whether its operation, the user's access or the form's state leaves it out.

## Requirements

One matching condition makes the field required. Conditional requirements are [expressions](expressions.md), which the browser and the server evaluate. Each fails with the rule name `required` and the same message.

| Method | Arguments | Requires a value when | Message |
|---|---|---|---|
| `Required` | None | The page writes the field | The :attribute field is required. |
| `RequiredOn` | `...schema.Operation` | One of those operations writes the field | The :attribute field is required. |
| `RequiredIf` | Pointer to another field, a value | The other field holds the value | The :attribute field is required. |
| `RequiredUnless` | Pointer to another field, a value | The other field holds another value | The :attribute field is required. |
| `RequiredWith` | Pointer to another field | The other field is filled | The :attribute field is required. |
| `RequiredWithout` | Pointer to another field | The other field is blank | The :attribute field is required. |
| `RequiredIfAccepted` | `*bool` field | The other field is true | The :attribute field is required. |
| `RequiredWhen` | `*form.Expression` | The expression holds | The :attribute field is required. |

Blank includes `nil`, text of whitespace alone, and empty slices and maps. The values `0` and `false` count as filled. `RequiredWhen` replaces the conditions that `RequiredIf` and the others gave the field before it, so call it first.

## Text rules

`TextInput`, `Textarea` and `MarkdownEditor` take these rules. Text lengths count characters. `Length(int)` sets equal minimum and maximum lengths, so either message can apply. The alpha rules recognize the letters and digits of every script.

| Method | Arguments | Rule name | Default message |
|---|---|---|---|
| `MinLength` | `int` characters | `min` | The :attribute field must be at least :min characters. |
| `MaxLength` | `int` characters | `max` | The :attribute field must not be greater than :max characters. |
| `Regex` | `string` pattern | `regex` | The :attribute field format is invalid. |
| `NotRegex` | `string` pattern | `not_regex` | The :attribute field format is invalid. |
| `Alpha` | None | `alpha` | The :attribute field must only contain letters. |
| `AlphaNum` | None | `alpha_num` | The :attribute field must only contain letters and numbers. |
| `AlphaDash` | None | `alpha_dash` | The :attribute field must only contain letters, numbers, dashes, and underscores. |
| `ASCII` | None | `ascii` | The :attribute field must only contain single-byte alphanumeric characters and symbols. |
| `StartsWith` | `...string` prefixes | `starts_with` | The :attribute field must start with one of the following: :values. |
| `EndsWith` | `...string` suffixes | `ends_with` | The :attribute field must end with one of the following: :values. |
| `DoesntStartWith` | `...string` prefixes | `doesnt_start_with` | The :attribute field must not start with one of the following: :values. |
| `DoesntEndWith` | `...string` suffixes | `doesnt_end_with` | The :attribute field must not end with one of the following: :values. |
| `OneOf` | `...string` values | `in` | The selected :attribute is invalid. |
| `NotOneOf` | `...string` values | `not_in` | The selected :attribute is invalid. |
| `UUID` | None | `uuid` | The :attribute field must be a valid UUID. |
| `ULID` | None | `ulid` | The :attribute field must be a valid ULID. |
| `IP` | None | `ip` | The :attribute field must be a valid IP address. |
| `IPv4` | None | `ipv4` | The :attribute field must be a valid IPv4 address. |
| `IPv6` | None | `ipv6` | The :attribute field must be a valid IPv6 address. |
| `MACAddress` | None | `mac_address` | The :attribute field must be a valid MAC address. |
| `JSON` | None | `json` | The :attribute field must be a valid JSON string. |
| `HexColor` | None | `hex_color` | The :attribute field must be a valid hexadecimal color. |
| `Email` | None, `TextInput` alone | `email` | The :attribute field must be a valid email address. |
| `URL` | None, `TextInput` alone | `url` | The :attribute field must be a valid URL. |

`TextInput.Tel` adds a `regex` check. A pattern that doesn't compile stops the boot. The browser checks the whole value against `Regex`, so anchor the pattern for both to agree, and keep to syntax that JavaScript's `v` flag accepts.

`OneTimeCodeInput.Length` takes a `uint8` and requires that many ASCII digits, six unless set. Zero stops the boot. The rule name is `digits`, and the default message for six reads "The :attribute field must be 6 digits."

## Numbers

These rules belong to `TextInput`. A number column makes the input numeric, and `Numeric` or `Integer` makes a text column's input check a number. To enforce increments on save, set `MultipleOf`. `Step` guides entry in the browser alone.

| Method | Arguments | Rule name | Default message |
|---|---|---|---|
| `Numeric` | None | `numeric` | The :attribute field must be a number. |
| `Integer` | None | `integer` | The :attribute field must be an integer. |
| `MinValue` | `float64` | `min` | The :attribute field must be at least :min. |
| `MaxValue` | `float64` | `max` | The :attribute field must not be greater than :max. |
| `MultipleOf` | A number | `multiple_of` | The :attribute field must be a multiple of :value. |
| `GT` | Pointer to a number field | `gt` | The :attribute field must be greater than :value. |
| `GTE` | Pointer to a number field | `gte` | The :attribute field must be greater than or equal to :value. |
| `LT` | Pointer to a number field | `lt` | The :attribute field must be less than :value. |
| `LTE` | Pointer to a number field | `lte` | The :attribute field must be less than or equal to :value. |

`GT` and the other comparisons stop the boot when the other field's column isn't a number.

A `Slider` checks its bounds on save, with three failures:

- A single value outside the bounds gives "The :attribute field must be between :min and :max." under the rule name `between`.
- A range outside them gives "The :attribute field must be a range within :min and :max." under `between`.
- Reversed ends give "The :attribute field's low end must not be above its high end." under `range`.

## Other fields and prohibited values

`Confirmed` compares the field with the field named after its column with `_confirmation` appended, such as `password_confirmation`, which an [extra input](extra-inputs.md) can hold. A prohibited field must be empty. A `Checkbox` or `Toggle` with both `Accepted` and `Declined` stops the boot.

| Method | Arguments | Rule name | Default message |
|---|---|---|---|
| `Confirmed` | None, `TextInput` alone | `confirmed` | The :attribute field confirmation does not match. |
| `Same` | Pointer to another field | `same` | The :attribute field must match :other. |
| `Different` | Pointer to another field | `different` | The :attribute field and :other must be different. |
| `Accepted` | None, `Checkbox` or `Toggle` | `accepted` | The :attribute field must be accepted. |
| `Declined` | None, `Checkbox` or `Toggle` | `declined` | The :attribute field must be declined. |
| `Prohibited` | None | `prohibited` | The :attribute field is prohibited. |
| `ProhibitedIf` | Pointer to another field, a value | `prohibited_if` | The :attribute field is prohibited when :other is :value. |
| `ProhibitedUnless` | Pointer to another field, a value | `prohibited_unless` | The :attribute field is prohibited unless :other is in :values. |
| `Prohibits` | Pointer to another field | `prohibits` | The :attribute field prohibits :other from being present. |

`Different` leaves a value free while the other field is blank. Each `Prohibits` call adds one field.

## Database checks

`Unique` checks the resource model's table, and `UniqueWhere` narrows that query. Both leave out the record that the edit page updates. Keep a unique index for concurrent writes: `halogen:doctor` reports a `Unique` column without one.

| Method | Arguments | Rule name | Default message |
|---|---|---|---|
| `Unique` | None, the resource model's table and connection | `unique` | The :attribute has already been taken. |
| `UniqueWhere` | `func(*model.Builder[M]) *model.Builder[M]` | `unique` | The :attribute has already been taken. |
| `UniqueIn` | `func(*M) *V`, a column of any model | `unique` | The :attribute has already been taken. |
| `UniqueInWhere` | A column and `func(*model.Builder[M]) *model.Builder[M]` | `unique` | The :attribute has already been taken. |
| `ExistsIn` | `func(*R) *V`, a column of any model | `exists` | The selected :attribute is invalid. |
| `ExistsInWhere` | A column and `func(*model.Builder[R]) *model.Builder[R]` | `exists` | The selected :attribute is invalid. |

`UniqueIn(func(p *models.Product) *string { return &p.SKU })` checks the named model's connection and table, and leaves out the record that a record page edits. In a panel with tenants, it checks the tenant's records alone when a resource that tenants own keeps the model, as that resource's `Unique` does. A `UniqueWhere` over another model than the resource's stops the boot.

A resource whose tenant owns its records through a relationship can't check `Unique` across every tenant: the boot stops until `UniqueWhere` narrows the check. Dashboard filters, repeater items, action modals and the forms of [schema pages](../pages/schema-pages.md#choose-related-records-and-check-unique-values) and [record pages](../resources/record-pages.md#choose-related-records-check-unique-values-and-upload-files) refuse `Unique` at boot, since none of them has a model of its own. A modal and a page's form take `UniqueIn`, which names its column.

Use `Relationship` on a [Select](select.md) when a record must also pass the related resource's policy and query scope.

## Lists and choices

A disabled or unknown fixed option of a `Select`, `Radio` or `CheckboxList` gives "The selected :attribute is invalid." under the rule name `in`. Override `form.RuleKindOneOf` to change it.

| Method | Arguments | Rule name | Default message |
|---|---|---|---|
| `MinItems` | `int` | `min` | The :attribute field must have at least :min items. |
| `MaxItems` | `int` | `max` | The :attribute field must not have more than :max items. |

`MinItems` and `MaxItems` belong to a multiple `Select`, `CheckboxList`, `TagsInput`, `Repeater` and `Builder`.

`Distinct` takes no argument and requires a value that no other item of the repeater or builder holding the field has. It marks the later of two equal items with "The :attribute field has a duplicate value." and skips blanks. It also catches the same option chosen in two items. `TagsInput.TagRules` takes Laravel for Go's rules and reports an error under the tag's position, such as `tags.2`. Repeater and builder errors name the item's position and field, such as `addresses.0.city`.

Processing limits apply before the rules of each item. A multiple choice or a tag list over its limit fails with `422` and "The :attribute field has more than :max items." A repeater or builder list over its limit fails with `413`.

## Date comparisons

`DateTimePicker` compares its value with another date field of the form. [Date pickers](date-time-picker.md) also check the format of the stored instant, wall time or calendar date. Each takes a pointer to a field of type `time.Time`, `date.Date` or a pointer to either.

| Method | Arguments | Rule name | Default message |
|---|---|---|---|
| `After` | Pointer to a date field | `after` | The :attribute field must be a date after :date. |
| `AfterOrEqual` | Pointer to a date field | `after_or_equal` | The :attribute field must be a date after or equal to :date. |
| `Before` | Pointer to a date field | `before` | The :attribute field must be a date before :date. |
| `BeforeOrEqual` | Pointer to a date field | `before_or_equal` | The :attribute field must be a date before or equal to :date. |

For fixed bounds and comparisons with the clock, use the picker's setters below. Instant bounds follow the picker's time zone. A calendar date compares as its own day. Relative rules read the server's clock when they validate.

| Method | Arguments | Rule name | Failure message |
|---|---|---|---|
| `MinDate` | `date.Date` | `after_or_equal` | The :attribute field must be a date after or equal to :date. |
| `MaxDate` | `date.Date` | `before_or_equal` | The :attribute field must be a date before or equal to :date. |
| `AfterDate` | `form.RelativeDateNow` or `form.RelativeDateToday` | `after_date` | The :attribute field must be a date after :date. |
| `BeforeDate` | `form.RelativeDateNow` or `form.RelativeDateToday` | `before_date` | The :attribute field must be a date before :date. |
| `DisabledDates` | `...date.Date` | `disabled_dates` | The :attribute field must be a date that can be picked, which :date isn't. |
| `HoursStep`, `MinutesStep`, `SecondsStep` | `int` | `multiple_of` | The :attribute field's :unit must be a multiple of :step. |
| `TimePicker.MinTime` | `string`, such as `"07:00"` | `min_time` | The :attribute field must be a time after or equal to :time. |
| `TimePicker.MaxTime` | `string`, such as `"18:00"` | `max_time` | The :attribute field must be a time before or equal to :time. |

`AfterDate` and `BeforeDate` fill `:date` with `today` or `now`. Hour steps take 1 to 23, and minute and second steps 1 to 59. Other values stop the boot. With an hour or minute step and no second step, a time with seconds gives "The :attribute field must be a time in whole minutes."

## Files and specialized fields

[FileUpload](file-upload.md) describes upload limits and which files a record can keep. The size rules below apply to each file.

| Method | Arguments | Check and error |
|---|---|---|
| `AcceptedFileTypes` | `...string` MIME types, wildcards or extensions | The content must match. The :attribute field must be a file of type: :values. |
| `MinSize` | `int64` kilobytes of 1,024 bytes | The :attribute field must be at least :min kilobytes. |
| `MaxSize` | `int64` kilobytes of 1,024 bytes | The :attribute field must not be greater than :max kilobytes. |
| `Image` | None | The file's content must be an image. The :attribute field must be an image. |
| `ImageDimensions` | `form.ImageDimensions` | Pixel bounds. Each error names the bound it breaks, such as The :attribute field must be at least :pixels pixels wide. |
| `ImageAspectRatio` | `form.AspectRatio` | The error names the ratio. The :attribute field must have an aspect ratio of :ratio. |
| `MinFiles`, `MaxFiles` | `int64` | Bound the number of files. |
| `ColorPicker.Format` | `schema.ColorFormat` | Hex reports the `hex_color` message. Other formats report The :attribute field must be a valid color. |
| `TextInput.CurrentPassword` | None, with `Password` | The password is incorrect. |

A current-password check takes five tries per user a minute. [Live validation](validation.md#validate-a-field-as-the-user-leaves-it) leaves it to the submit.

## Messages and additional rules

Pass a `form.RuleKind` and the text to `ValidationMessage`. In the product form, this SKU input uses **stock code** for `:attribute` and 32 for `:max`. The override replaces the field's `max` message, which on this input is the maximum-length error alone:

::include[../../../go/examples/shop/docs/forms/validation-rules/admin/products.go#forms/validation-rules/1]{meta='title="admin/products.go"'}

For an exact length, `Length` sets both bounds, so override `form.RuleKindMinLength` and `form.RuleKindMaxLength`. Other kinds include `form.RuleKindUnique`, `form.RuleKindRequired`, `form.RuleKindRegex`, `form.RuleKindExists` and `form.RuleKindConfirmed`. Each takes words or an `i18n.Label`, which reads in the request's locale.

Pass Laravel for Go's rules from `go.laravel.com/validation/rule` to `Rules` for other built-in or custom rules. Give a rule its own text with its `Message` method, or with `rule.Message` for a rule of your own. These rules run on the server alone. [Validate input](validation.md#check-what-depends-on-the-user-or-the-record) also shows how `RulesFunc` adds rules from the user or the record.

## See also

- How-to: [Validate input](validation.md)
- Reference: [TextInput](text-input.md)
- Reference: [DateTimePicker and DatePicker](date-time-picker.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- Testing: [Test forms](../testing/forms.md)
