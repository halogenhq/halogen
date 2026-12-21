---
title: Validation rules
description: Find the typed arguments and default messages for validation rules.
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

Choose a rule by the value you need to check. Halogen runs each applicable rule on the server, including constraints the browser also enforces.

## Reading the rule tables

Each row lists the arguments and the default English error. `:attribute` expands to the label unless you set `validation_attribute`. Parameters such as `:min` come from the rule. Translations and field overrides can change the message.

Most rules skip empty or absent input. Add a requirement to reject an empty value. Both field and resource rules skip values excluded by access, operation or field state.

## Requirements

A single matching condition makes the field required. Halogen evaluates conditional requirements as [expressions](expressions.md). They share `RuleKind::Required` and the same error text.

| Method | Arguments | Requires a value when | Message |
|---|---|---|---|
| `required` | None | Create or Edit writes the field | The :attribute field is required. |
| `required_on` | `Operation` | That operation writes the field | The :attribute field is required. |
| `required_if` | Typed column, its value | The other field equals the value | The :attribute field is required. |
| `required_unless` | Typed column, its value | The other field differs | The :attribute field is required. |
| `required_with` | Typed column | The other field is filled | The :attribute field is required. |
| `required_without` | Typed column | The other field is blank | The :attribute field is required. |
| `required_if_accepted` | Boolean column | The other field is true | The :attribute field is required. |
| `required_when` | `Expression<M>` | The expression holds | The :attribute field is required. |

Blank includes `null`, whitespace-only text and empty collections. The values `0` and `false` count as filled.

## Text rules

Text lengths count characters. Use `length(usize)` for equal minimum and maximum lengths. Either message can apply. The alpha rules recognize letters and numbers across Unicode scripts.

| Field method | Arguments | Rule name | Default message |
|---|---|---|---|
| `min_length` | `usize` characters | `min_length` | The :attribute field must be at least :min characters. |
| `max_length` | `usize` characters | `max_length` | The :attribute field must not be greater than :max characters. |
| `regex` | `&str` pattern | `regex` | The :attribute field format is invalid. |
| `not_regex` | `&str` pattern | `not_regex` | The :attribute field format is invalid. |
| `alpha` | None | `alpha` | The :attribute field must only contain letters. |
| `alpha_num` | None | `alpha_num` | The :attribute field must only contain letters and numbers. |
| `alpha_dash` | None | `alpha_dash` | The :attribute field must only contain letters, numbers, dashes, and underscores. |
| `ascii` | None | `ascii` | The :attribute field must only contain single-byte alphanumeric characters and symbols. |
| `starts_with` | Iterable of prefixes | `starts_with` | The :attribute field must start with one of the following: :values. |
| `ends_with` | Iterable of suffixes | `ends_with` | The :attribute field must end with one of the following: :values. |
| `doesnt_start_with` | Iterable of prefixes | `doesnt_start_with` | The :attribute field must not start with one of the following: :values. |
| `doesnt_end_with` | Iterable of suffixes | `doesnt_end_with` | The :attribute field must not end with one of the following: :values. |
| `one_of` | Iterable of text, or of the variants of a `laravel::Enum` | `one_of` | The selected :attribute is invalid. |
| `not_one_of` | Iterable of text, or of the variants of a `laravel::Enum` | `not_one_of` | The selected :attribute is invalid. |
| `uuid` | None | `uuid` | The :attribute field must be a valid UUID. |
| `ulid` | None | `ulid` | The :attribute field must be a valid ULID. |
| `ip` | None | `ip` | The :attribute field must be a valid IP address. |
| `ipv4` | None | `ipv4` | The :attribute field must be a valid IPv4 address. |
| `ipv6` | None | `ipv6` | The :attribute field must be a valid IPv6 address. |
| `mac_address` | None | `mac_address` | The :attribute field must be a valid MAC address. |
| `json` | None | `json` | The :attribute field must be a valid JSON string. |
| `hex_color` | None | `hex_color` | The :attribute field must be a valid hexadecimal color. |
| `email` | None, TextInput kind | `email` | The :attribute field must be a valid email address. |
| `url` | None, TextInput kind | `url` | The :attribute field must be a valid URL. |

`TextInput::tel` adds a regex check. Invalid Rust patterns stop boot. To match browser behaviour, anchor the pattern to the whole value and use syntax JavaScript's `v` flag accepts.

`OneTimeCodeInput::length` takes a positive `u8` and requires that many ASCII digits. Zero stops boot. The default `RuleKind::Digits` message reads “The :attribute field must be 6 digits.”

## Numbers

Use the column's integer type for integer bounds and `f64` for decimal bounds. Decimal values retain their decimal representation. To enforce increments on save, set `multiple_of`. A control's `step` guides entry only.

| Field method | Arguments | Rule name | Default message |
|---|---|---|---|
| `numeric` | None, TextInput | `numeric` | The :attribute field must be a number. |
| `integer` | None, TextInput | `integer` | The :attribute field must be an integer. |
| `min_value` | Column number type | `min_value` | The :attribute field must be at least :min. |
| `max_value` | Column number type | `max_value` | The :attribute field must not be greater than :max. |
| `multiple_of` | Column number type | `multiple_of` | The :attribute field must be a multiple of :value. |
| `gt` | Typed numeric column | `gt` | The :attribute field must be greater than :value. |
| `gte` | Typed numeric column | `gte` | The :attribute field must be greater than or equal to :value. |
| `lt` | Typed numeric column | `lt` | The :attribute field must be less than :value. |
| `lte` | Typed numeric column | `lte` | The :attribute field must be less than or equal to :value. |

`RuleKind::SliderBounds` covers three failures.

- A single value outside the bounds gives “The :attribute field must be between :min and :max.”
- A range outside them gives “The :attribute field must be a range within :min and :max.”
- Reversed ends give “The :attribute field’s low end must not be above its high end.”

## Other fields and prohibited values

Name a confirmation [extra input](extra-inputs.md) after its field with `_confirmation` appended. A prohibited field must be empty. Boolean controls accept JSON booleans and reject the combination of `accepted` and `declined` at boot.

| Field method | Arguments | Rule name | Default message |
|---|---|---|---|
| `confirmed` | None, `<field>_confirmation` | `confirmed` | The :attribute field confirmation does not match. |
| `same` | Typed column | `same` | The :attribute field must match :other. |
| `different` | Typed column | `different` | The :attribute field and :other must be different. |
| `accepted` | None, boolean control | `accepted` | The :attribute field must be accepted. |
| `declined` | None, boolean control | `declined` | The :attribute field must be declined. |
| `prohibited` | None | `prohibited` | The :attribute field is prohibited. |
| `prohibited_if` | Typed column and its value | `prohibited_if` | The :attribute field is prohibited when :other is :value. |
| `prohibited_unless` | Typed column and its value | `prohibited_unless` | The :attribute field is prohibited unless :other is in :values. |
| `prohibits` | Typed column | `prohibits` | The :attribute field prohibits :other from being present. |

## Database checks

Use `unique` to check the resource model's table. `unique_where` restricts that query. Both exclude the edited record. Keep a database constraint for concurrent writes.

| Field method | Arguments | Rule name | Default message |
|---|---|---|---|
| `unique` | None, the form's model's table and connection | `unique` | The :attribute has already been taken. |
| `unique_where` | `Fn(Unique) -> Unique` | `unique` | The :attribute has already been taken. |
| `unique_in` | Typed column of any model | `unique` | The :attribute has already been taken. |
| `unique_in_where` | Column and `Fn(Unique) -> Unique` | `unique` | The :attribute has already been taken. |
| `exists_in` | Compatible typed column | `exists` | The selected :attribute is invalid. |
| `exists_in_where` | Column and `Fn(Exists) -> Exists`, run for each request | `exists` | The selected :attribute is invalid. |

`unique_in(Product::sku)` checks the named model's connection and table. The check excludes the current record when the model matches. A tenant-owned resource limits the check to the current tenant.

A [schema page](../pages/schema-pages.md#choose-related-records-and-check-unique-values) or [record page](../../resources/record-pages.md#choose-related-records-check-unique-values-and-upload-files) needs an explicit column. Calling `unique` there stops boot. Action modals, dashboard filters and repeater items reject uniqueness rules at boot.

Use a [relationship select](relationship-select.md) when a record must also pass the related resource's policy and query scope.

## Lists and choices

A disabled or unknown static option gives “The selected :attribute is invalid.” Override `RuleKind::OneOf` to change it. Relationship keys must exist.

| Field method | Arguments | Rule name | Default message |
|---|---|---|---|
| `distinct` | None, sibling item values | `distinct` | The :attribute field has a duplicate value. |
| `min_items` | `u32` | `min_items` | The :attribute field must have at least :min items. |
| `max_items` | `u32` | `max_items` | The :attribute field must not have more than :max items. |

`distinct` flags the later duplicate and skips blanks. It also catches repeated selections across sibling items. `TagsInput::tag_rules` takes an iterable of rules and reports errors by index, such as `tags.2`. Repeater and builder errors include the item's index and field.

Processing limits apply before item rules. An oversized multiple choice or tag list returns `422`. An oversized submitted or stored repeater or builder list returns `413`.

## Date comparisons

Compare compatible date columns with these methods. [Date pickers](date-time-picker.md) also check the format for the stored instant, wall time or calendar date.

| Field method | Arguments | Rule name | Default message |
|---|---|---|---|
| `after` | Typed date column | `after` | The :attribute field must be a date after :date. |
| `after_or_equal` | Typed date column | `after_or_equal` | The :attribute field must be a date after or equal to :date. |
| `before` | Typed date column | `before` | The :attribute field must be a date before :date. |
| `before_or_equal` | Typed date column | `before_or_equal` | The :attribute field must be a date before or equal to :date. |

For fixed bounds and clock comparisons, use the picker's methods below. Instant bounds follow the picker's zone. Civil values use their own calendar day. Relative rules read the server clock at validation.

| Field method | Arguments | Message kind | Failure message |
|---|---|---|---|
| `min_date` | `civil::Date` | `MinDate` | The :attribute field must be a date after or equal to :date. |
| `max_date` | `civil::Date` | `MaxDate` | The :attribute field must be a date before or equal to :date. |
| `after_date` | `Date::Now` or `Date::Today` | `AfterDate` | The :attribute field must be a date after :date. |
| `before_date` | `Date::Now` or `Date::Today` | `BeforeDate` | The :attribute field must be a date before :date. |
| `disabled_dates` | Iterable of `civil::Date` | `DisabledDates` | The :attribute field must be a date that can be picked, which :date isn't. |
| `hours_step`, `minutes_step`, `seconds_step` | `u8` | `MultipleOf` | The :attribute field's :unit must be a multiple of :step. |
| `min_time` | `civil::Time` | `MinTime` | The :attribute field must be a time after or equal to :time. |
| `max_time` | `civil::Time` | `MaxTime` | The :attribute field must be a time before or equal to :time. |

Hour steps accept 1 to 23. Minute and second steps accept 1 to 59. Other values stop boot. With an hour or minute step and no seconds step, partial minutes give “The :attribute field must be a time in whole minutes.”

## Files and specialized fields

[FileUpload](file-upload.md) describes upload limits and which files a record can keep. The size rules below apply to each file.

| Field option | Arguments | Check and error |
|---|---|---|
| `accepted_file_types` | MIME types, wildcards or extensions | The content must match. The :attribute field must be a file of type: :values. |
| `min_size` | `u32`, in 1,024-byte units | The :attribute field must be at least :min kilobytes. |
| `max_size` | `u32`, in 1,024-byte units | The :attribute field must not be greater than :max kilobytes. |
| `image` | None | The file's content must be a supported image. |
| `image_dimensions` | `ImageDimensions` | Pixel bounds. Each error names the bound it breaks. |
| `image_aspect_ratio` | `AspectRatio` | A ratio within one pixel of rounding. The error names the ratio. |
| `min_files`, `max_files` | `u32` | Bound the number of files. |
| `ColorPicker::format` | `ColorFormat` | Hex reports the hex-color message. Other formats report The :attribute field must be a valid color. |
| `current_password` | None, password input | The password is incorrect. |

A current-password check uses one of five guesses per user per minute. Precognition skips this check until submit.

## Messages and additional rules

Pass a `RuleKind` and text to `validation_message`. In the product form, this SKU input uses **stock code** for `:attribute` and 32 for `:max`. The override affects the maximum-length error alone.

::include[../../../rust/examples/shop/docs/forms/src/validation_rules.rs#forms/validation-rules/1]{meta='title="src/admin/resources/products.rs"'}

For an exact length you can override both `MinLength` and `MaxLength`. Other kinds include `Unique`, `Required`, `Regex`, `Exists` and `Confirmed`.

Pass a `laravel::validation::Rule` to `rule` for other built-in or custom rules. Set the rule's own `message`. It has no Halogen message kind or browser constraint. [Validate input](validation.md) also shows how to add `Rules<Model>` based on the user or record.

## See also

- How-to: [Validate input](validation.md)
- Reference: [TextInput](text-input.md)
- Reference: [DateTimePicker and DatePicker](date-time-picker.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- Testing: [Test forms](../testing/forms.md)
