---
title: Validation rules
description: Look up field validation methods, typed arguments, rule names and error messages before choosing constraints for a form.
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

Field validation methods declare server constraints, with browser hints where the control can express the same requirement.

## Reading the rule tables

The tables name the field method, its arguments, the underlying rule and its default English message. `:attribute` uses the field label unless `validation_attribute` overrides it. Other placeholders carry rule parameters. Application translations and field message overrides can change this wording.

Most value rules skip missing or empty values. Add a requirement where a value must be present. Hidden, disabled, read-only and unauthorized fields are excluded before their rules run; resource rules cannot bypass that exclusion.

## Requirements

Halogen expresses conditional requirements as shared expressions. They all use the `required` message and `RuleKind::Required`, even where a standalone Laravel conditional rule has a more specific message. Requirements accumulate rather than replacing one another.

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

Use [field expressions](expressions.md) for compound predicates. Blank includes `null`, blank text and empty collections; `0` and `false` are filled.

## Text rules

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
| `one_of` | Iterable of text values | `one_of` | The selected :attribute is invalid. |
| `not_one_of` | Iterable of text values | `not_one_of` | The selected :attribute is invalid. |
| `uuid` | None | `uuid` | The :attribute field must be a valid UUID. |
| `ulid` | None | `ulid` | The :attribute field must be a valid ULID. |
| `ip` | None | `ip` | The :attribute field must be a valid IP address. |
| `ipv4` | None | `ipv4` | The :attribute field must be a valid IPv4 address. |
| `ipv6` | None | `ipv6` | The :attribute field must be a valid IPv6 address. |
| `mac_address` | None | `mac_address` | The :attribute field must be a valid MAC address. |
| `json` | None | `json` | The :attribute field must be a valid JSON string. |
| `hex_color` | None | `hex_color` | The :attribute field must be a valid hexadecimal color. |
| `email` | None; TextInput kind | `email` | The :attribute field must be a valid email address. |
| `url` | None; TextInput kind | `url` | The :attribute field must be a valid URL. |

`length(usize)` combines the minimum and maximum character counts; it can produce either length message. Text lengths count characters, not bytes. Letters and numbers in the alpha rules include Unicode scripts.

`tel()` selects telephone entry and adds a regex rule, using the regex message. An invalid Rust pattern stops boot. Browser patterns match the whole input with JavaScript’s `v` flag; anchor the server pattern and use compatible syntax.

`OneTimeCodeInput::length(u8)` instead requires exactly that many ASCII digits and uses `RuleKind::Digits`: “The :attribute field must be 6 digits.” for the default six. Zero digits stops boot.

## Numbers

| Field method | Arguments | Rule name | Default message |
|---|---|---|---|
| `numeric` | None; TextInput | `numeric` | The :attribute field must be a number. |
| `integer` | None; TextInput | `integer` | The :attribute field must be an integer. |
| `min_value` | Column number type | `min_value` | The :attribute field must be at least :min. |
| `max_value` | Column number type | `max_value` | The :attribute field must not be greater than :max. |
| `multiple_of` | Column number type | `multiple_of` | The :attribute field must be a multiple of :value. |
| `gt` | Typed numeric column | `gt` | The :attribute field must be greater than :value. |
| `gte` | Typed numeric column | `gte` | The :attribute field must be greater than or equal to :value. |
| `lt` | Typed numeric column | `lt` | The :attribute field must be less than :value. |
| `lte` | Typed numeric column | `lte` | The :attribute field must be less than or equal to :value. |

Integer bounds use the column’s number type; decimal bounds use `f64`. Decimal values retain their decimal representation. `step` only guides browser movement and does not add a server multiple rule.

Slider bounds use `RuleKind::SliderBounds`. A scalar outside its bounds reports “The :attribute field must be between :min and :max.” A range reports “The :attribute field must be a range within :min and :max.” Reversed ends report “The :attribute field’s low end must not be above its high end.”

## Other fields and prohibited values

| Field method | Arguments | Rule name | Default message |
|---|---|---|---|
| `confirmed` | None; `<field>_confirmation` | `confirmed` | The :attribute field confirmation does not match. |
| `same` | Typed column | `same` | The :attribute field must match :other. |
| `different` | Typed column | `different` | The :attribute field and :other must be different. |
| `accepted` | None; boolean control | `accepted` | The :attribute field must be accepted. |
| `declined` | None; boolean control | `declined` | The :attribute field must be declined. |
| `prohibited` | None | `prohibited` | The :attribute field is prohibited. |
| `prohibited_if` | Typed column and its value | `prohibited_if` | The :attribute field is prohibited when :other is :value. |
| `prohibited_unless` | Typed column and its value | `prohibited_unless` | The :attribute field is prohibited unless :other is in :values. |
| `prohibits` | Typed column | `prohibits` | The :attribute field prohibits :other from being present. |

Confirmation values can be [extra inputs](extra-inputs.md). Boolean controls accept JSON booleans; the accepted and declined rules cannot both apply to one control. A prohibited field must be empty, rather than merely absent from the visible page.

## Database checks

| Field method | Arguments | Rule name | Default message |
|---|---|---|---|
| `unique` | None; model table and connection | `unique` | The :attribute has already been taken. |
| `unique_where` | `Fn(Unique) -> Unique` | `unique` | The :attribute has already been taken. |
| `exists_in` | Compatible typed column | `exists` | The selected :attribute is invalid. |
| `exists_in_where` | Column and `FnOnce(Exists) -> Exists` | `exists` | The selected :attribute is invalid. |

Uniqueness excludes the edited record, including after query customization. These checks do not replace database constraints against concurrent writes. A relationship select adds its own related-resource scope and policy checks rather than using an unrestricted existence query.

## Lists and choices

| Field method | Arguments | Rule name | Default message |
|---|---|---|---|
| `distinct` | None; sibling item values | `distinct` | The :attribute field has a duplicate value. |
| `min_items` | `u32` | `min_items` | The :attribute field must have at least :min items. |
| `max_items` | `u32` | `max_items` | The :attribute field must not have more than :max items. |

Static options reject undeclared and disabled values with “The selected :attribute is invalid.” Their message kind is `RuleKind::OneOf`. Relationship keys use existence validation. `distinct()` reports the later duplicate item; blank values do not count. Multiple-choice duplicates are checked across sibling items too.

`TagsInput::tag_rules` accepts an iterable of Laravel rules and reports indexed paths such as `tags.2`. Repeater and Builder child rules report their own indexed field paths. Processing caps run before per-item work: ordinary multiple choices and tags return `422`, while repeaters and builders return `413` for oversized submitted or stored lists. Caps are separate from count rules.

## Date comparisons

| Field method | Arguments | Rule name | Default message |
|---|---|---|---|
| `after` | Typed date column | `after` | The :attribute field must be a date after :date. |
| `after_or_equal` | Typed date column | `after_or_equal` | The :attribute field must be a date after or equal to :date. |
| `before` | Typed date column | `before` | The :attribute field must be a date before :date. |
| `before_or_equal` | Typed date column | `before_or_equal` | The :attribute field must be a date before or equal to :date. |

Date pickers also enforce their column’s date format. Instants, wall times and calendar days keep distinct semantics; [date pickers](date-time-picker.md) defines the stored representations.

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

Date bounds use the picker’s zone for instants and the column’s own day for civil values. Relative comparisons read the server clock at validation time. Hour steps accept 1–23 and minute or second steps accept 1–59; other steps stop boot. Hour and minute steps without a seconds step require whole minutes, reporting “The :attribute field must be a time in whole minutes.”

## Files and specialized fields

| Field option | Arguments | Check and error |
|---|---|---|
| `accepted_file_types` | MIME types, wildcards or extensions | Content must match; The :attribute field must be a file of type: :values. |
| `min_size_kb` | `u32`, in 1,024-byte units | The :attribute field must be at least :min kilobytes. |
| `max_size_kb` | `u32`, in 1,024-byte units | The :attribute field must not be greater than :max kilobytes. |
| `image` | None | File content must be a supported image. |
| `image_dimensions` | `ImageDimensions` | Pixel bounds; errors name the offending bound. |
| `image_aspect_ratio` | `AspectRatio` | Ratio within one pixel of rounding; errors name that ratio. |
| `min_files`, `max_files` | `u32` | Bound the file list’s count. |
| `ColorPicker::format` | `ColorFormat` | Hex uses the hex-color message; other formats report The :attribute field must be a valid color. |
| `current_password` | None; password input | The password is incorrect. |

[FileUpload](file-upload.md) covers ownership checks, upload request limits and file-count behaviour. Current-password verification runs on submit and spends the user’s five-per-minute guess budget; it is skipped for Precognition validation.

## Messages and additional rules

Replace a known rule’s message with `validation_message(RuleKind, text)`. For example, `MaxLength`, `Unique`, `Required`, `Regex`, `Exists` and `Confirmed` identify the corresponding checks. `length` can use both `MinLength` and `MaxLength`. Field labels provide the attribute name unless `validation_attribute` overrides it.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::form::{RuleKind, TextInput};
use crate::models::Product;

fn main() {
    let _ = TextInput::new(Product::sku)
        .required()
        .max_length(32)
        .validation_attribute("stock code")
        .validation_message(
            RuleKind::MaxLength,
            "The :attribute must fit within :max characters.",
        );
}
```

`rule(laravel::validation::Rule)` accepts additional built-in or custom Laravel rules. Configure that rule’s own `message`; it has no Halogen message kind and emits no browser constraint. The [framework validation reference](https://laravel.com/rust/docs/0.x/validation) lists its constructors. Resource `Rules<Model>` can add typed rules based on the user or record; [Validate input](validation.md) shows the complete declaration.

## See also

- How-to: [Validate input](validation.md)
- Reference: [TextInput](text-input.md)
- Reference: [DateTimePicker and DatePicker](date-time-picker.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- Testing: [Test forms](../testing/forms.md)
