---
title: DateTimePicker and DatePicker
description: DateTimePicker edits dates and times; DatePicker selects calendar days.
type: reference
related:
  - forms/form-state
  - forms/field-basics
  - forms/validation
  - testing/forms
prerequisites:
  - forms/form-state
filament: DateTimePicker
---

`DateTimePicker` edits dates and times; `DatePicker` selects calendar days.

## Usage

```rust,standalone_crate {title="src/admin/resources/orders.rs" preview="An order's form with its number, customer, total and shipping country, and the Placed at and Shipped at pickers filled in."}
# use app::*;
use halogen::form::{Date, DateTimePicker, Form, Select, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Customer, Order, OrderPolicy};

#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    record_title_attribute = Order::number
)]
impl OrderResource {
    fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            TextInput::new(Order::number).required().max_length(20).unique(),
            Select::relationship(Order::customer_id, Customer::name).required(),
            TextInput::new(Order::total).prefix("$").required().min_value(0.0),
            TextInput::new(Order::shipping_country).required().max_length(100),
            DateTimePicker::new(Order::placed_at).required().before_date(Date::Now),
            DateTimePicker::new(Order::shipped_at).after_or_equal(Order::placed_at),
        ))
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table.columns((TextColumn::new(Order::placed_at).date_time().sortable(),))
    }
}
# fn main() {}
```

**Binds to:** `Timestamp`, `civil::DateTime`, `civil::Date` and nullable equivalents.

**Compiles only on:** `DateTime + FormValue` columns. Instants display in the request’s time zone and submit UTC RFC 3339. Wall times submit `YYYY-MM-DDTHH:MM:SS`; days submit `YYYY-MM-DD`. The offset beside an instant identifies its display zone. Clearing a nullable field writes `null`.

<details>
<summary>Compiler rejection</summary>

```text
error[E0277]: a date component can't show a column of type `String`
   --> src/admin/resources/orders.rs:6:9
    |
  6 |         DateTimePicker::new(Order::number),
    |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ this column isn't a `Timestamp`, a `Date` or a `DateTime`
    |
    = help: the trait `DateTime` is not implemented for `String`
    = note: date components take a `Timestamp`, `civil::Date` or `civil::DateTime` column, or an `Option` of one
```

</details>

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Initial value](#default) | `default` | A value compatible with the column | Use a fixed Create value, including when a writable field is omitted from the create request. |
| [Initial value from the user](#default_with) | `default_with` | `Fn(&User) -> V`, with a compatible return type | Compute the Create value with a typed `Fn(&User) -> V` closure. |
| [Calendar days](#without_time) | `without_time` | — | Remove time entry. |
| [Hours and minutes](#without_seconds) | `without_seconds` | — | Omit seconds from entry and write whole minutes. |
| [Visible seconds](#seconds) | `seconds` | — | Show seconds, overriding a panel default that omits them. |
| [Display time zone](#timezone) | `timezone` | `&str` | Interpret and display instants in the supplied IANA zone while submitting UTC. |
| [Earliest day](#min_date) | `min_date` | `civil::Date` | Reject dates before the supplied `civil::Date`. |
| [Latest day](#max_date) | `max_date` | `civil::Date` | Reject dates after the supplied `civil::Date`. |
| [After the server clock](#after_date) | `after_date` | `Date` | Require a value later than `Date::Now`, or a later calendar day than `Date::Today`, evaluated at validation time in the picker’s zone. |
| [Before the server clock](#before_date) | `before_date` | `Date` | Require a value earlier than `Date::Now`, or an earlier calendar day than `Date::Today`, using the server clock at validation time. |
| [Later than another field](#after) | `after` | a date column | Require a date strictly later than another typed date field included in the form. |
| [No earlier than another field](#after_or_equal) | `after_or_equal` | a date column | Require a date equal to or later than another typed date field included in the form. |
| [Earlier than another field](#before) | `before` | a date column | Require a date strictly earlier than another typed date field included in the form. |
| [No later than another field](#before_or_equal) | `before_or_equal` | a date column | Require a date equal to or earlier than another typed date field included in the form. |
| [Unavailable days](#disabled_dates) | `disabled_dates` | `civil::Date`s | Strike the supplied days from the calendar and reject them on save. |
| [Hour increments](#hours_step) | `hours_step` | `u8` | Require an hour divisible by a step from 1 to 23. |
| [Minute increments](#minutes_step) | `minutes_step` | `u8` | Require a minute divisible by a step from 1 to 59. |
| [Second increments](#seconds_step) | `seconds_step` | `u8` | Show seconds and require them to be divisible by a step from 1 to 59. |
| [Starting weekday](#first_day_of_week) | `first_day_of_week` | `Weekday` | Choose the calendar’s starting `Weekday` instead of the request locale’s default. |
| [Empty calendar position](#default_focused_date) | `default_focused_date` | `civil::Date` | Open an empty calendar on the supplied day instead of today. |
| [Calendar after selection](#without_closing_on_date_selection) | `without_closing_on_date_selection` | — | Keep the calendar open after choosing a day. |
| [Browser-native input](#native) | `native` | — | Use the browser’s own date or time input. |
| [Leading icon](#prefix_icon) | `prefix_icon` | `Icon` | Draw an `Icon` before the input value, after any leading text. |
| [Trailing icon](#suffix_icon) | `suffix_icon` | `Icon` | Draw an `Icon` after the input value, before any trailing text. |

[Field basics](field-basics.md) lists shared labels, access restrictions and placement. See [Validation rules](validation-rules.md) for constraints.

## Date-only selection [#datepicker]

`DatePicker::new(column)` constructs `DateTimePicker::new(column).without_time()`. It shares that builder’s options. Civil dates always use day-only entry, while a day selected for an instant stores midnight UTC without display-zone conversion.

```rust,standalone_crate {preview="A Birthday date picker holding April 12, 1988, with the helper text The shop sends a coupon on the day under it."}
# use app::*;
# use halogen::form::{DatePicker, Form};
# use crate::models::Customer;
# fn form(form: Form<Customer>) -> Form<Customer> {
#     form.components((
DatePicker::new(Customer::birthday).helper_text("The shop sends a coupon on the day.")
#     ,))
# }
# fn main() {}
```

[`DatePicker` on docs.rs](https://docs.rs/halogen/latest/halogen/form/enum.DatePicker.html)

## Values

Create uses defaults; Edit loads the stored value. A default supplies an omitted create value only when the field is writable.

### Initial value [#default]

Use a fixed Create value, including when a writable field is omitted from the create request. Edit uses the stored value.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
# use halogen::form::{Form, DateTimePicker};
# use laravel::time::civil;
# use crate::models::Product;
# fn form(form: Form<Product>) -> Form<Product> {
#     form.components((
DateTimePicker::new(Product::sale_starts_at)
    .without_time()
    .default(civil::date(2027, 11, 26))
#     ,))
# }
# fn main() {}
```

[`default` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateTimePicker.html#method.default)

### Initial value from the user [#default_with]

Compute the Create value with a typed `Fn(&User) -> V` closure. The result must fit the column; an incompatible result is a server error.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
# use halogen::form::{DateTimePicker, Form};
# use laravel::time::Timestamp;
# use crate::models::{Order, User};
# fn form(form: Form<Order>) -> Form<Order> {
#     form.components((
// A phone order is placed as the call ends.
DateTimePicker::new(Order::placed_at).default_with(|_: &User| Timestamp::now())
#     ,))
# }
# fn main() {}
```

[`default_with` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateTimePicker.html#method.default_with)

## Time

Choose whether users enter an instant, a wall time or a calendar day. These have different storage semantics.

### Calendar days [#without_time]

Remove time entry. A `Timestamp` stores the selected day at midnight UTC; a civil date-time stores midnight without an offset.

[`without_time` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateTimePicker.html#method.without_time)

### Hours and minutes [#without_seconds]

Omit seconds from entry and write whole minutes. This overrides the panel’s seconds default for the field.

[`without_seconds` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateTimePicker.html#method.without_seconds)

### Visible seconds [#seconds]

Show seconds, overriding a panel default that omits them. Seconds appear by default unless the panel opts out.

[`seconds` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateTimePicker.html#method.seconds)

### Display time zone [#timezone]

Interpret and display instants in the supplied IANA zone while submitting UTC. Invalid names, repeated declarations and use on civil date or wall-time columns stop boot.

```rust,standalone_crate {preview="A Shipped at picker showing November 15, 2026 at 10:05 in Chicago time, with the GMT-6 offset beside it."}
# use app::*;
# use halogen::form::{DateTimePicker, Form};
# use crate::models::Order;
# fn form(form: Form<Order>) -> Form<Order> {
#     form.components((
// The warehouse hands parcels to the carrier on Chicago time.
DateTimePicker::new(Order::shipped_at).timezone("America/Chicago")
#     ,))
# }
# fn main() {}
```

[`timezone` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateTimePicker.html#method.timezone)

## Bounds

The server checks these limits when saving. Browser controls guide selection within the same limits.

### Earliest day [#min_date]

Reject dates before the supplied `civil::Date`. Instants use the picker’s zone; date-only instants use UTC. Repeated bounds retain the latest minimum.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
# use halogen::form::{DateTimePicker, Form};
# use laravel::time::civil;
# use crate::models::Order;
# fn form(form: Form<Order>) -> Form<Order> {
#     form.components((
// The shop opened on 1 March 2024; older orders came from its market stall.
DateTimePicker::new(Order::placed_at).min_date(civil::date(2024, 3, 1))
#     ,))
# }
# fn main() {}
```

[`min_date` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateTimePicker.html#method.min_date)

### Latest day [#max_date]

Reject dates after the supplied `civil::Date`. Repeated bounds retain the earliest maximum.

[`max_date` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateTimePicker.html#method.max_date)

### After the server clock [#after_date]

Require a value later than `Date::Now`, or a later calendar day than `Date::Today`, evaluated at validation time in the picker’s zone.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
# use halogen::form::{Date, DateTimePicker, Form};
# use crate::models::Product;
# fn form(form: Form<Product>) -> Form<Product> {
#     form.components((
DateTimePicker::new(Product::sale_starts_at).after_date(Date::Now)
#     ,))
# }
# fn main() {}
```

[`after_date` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateTimePicker.html#method.after_date)

### Before the server clock [#before_date]

Require a value earlier than `Date::Now`, or an earlier calendar day than `Date::Today`, using the server clock at validation time.

[`before_date` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateTimePicker.html#method.before_date)

### Later than another field [#after]

Require a date strictly later than another typed date field included in the form.

[`after` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateTimePicker.html#method.after)

### No earlier than another field [#after_or_equal]

Require a date equal to or later than another typed date field included in the form.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
# use halogen::form::{DateTimePicker, Form};
# use crate::models::Product;
# fn form(form: Form<Product>) -> Form<Product> {
#     form.components((
DateTimePicker::new(Product::sale_starts_at),
DateTimePicker::new(Product::sale_ends_at).after_or_equal(Product::sale_starts_at)
#     ,))
# }
# fn main() {}
```

[`after_or_equal` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateTimePicker.html#method.after_or_equal)

### Earlier than another field [#before]

Require a date strictly earlier than another typed date field included in the form.

[`before` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateTimePicker.html#method.before)

### No later than another field [#before_or_equal]

Require a date equal to or earlier than another typed date field included in the form.

[`before_or_equal` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateTimePicker.html#method.before_or_equal)

### Unavailable days [#disabled_dates]

Strike the supplied days from the calendar and reject them on save. Repeated calls accumulate excluded days.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
# use halogen::form::{DateTimePicker, Form};
# use laravel::time::civil;
# use crate::models::Order;
# fn form(form: Form<Order>) -> Form<Order> {
#     form.components((
// The carrier doesn't collect on public holidays.
DateTimePicker::new(Order::shipped_at)
    .disabled_dates([civil::date(2026, 12, 25), civil::date(2027, 1, 1)])
#     ,))
# }
# fn main() {}
```

[`disabled_dates` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateTimePicker.html#method.disabled_dates)

## Steps

Time steps constrain both the picker and server validation.

### Hour increments [#hours_step]

Require an hour divisible by a step from 1 to 23. Invalid steps stop boot. Without a seconds step, hour and minute steps require whole minutes.

[`hours_step` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateTimePicker.html#method.hours_step)

### Minute increments [#minutes_step]

Require a minute divisible by a step from 1 to 59. Invalid steps stop boot. The time control lists permitted whole-minute values.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
# use halogen::form::{DateTimePicker, Form};
# use crate::models::Product;
# fn form(form: Form<Product>) -> Form<Product> {
#     form.components((
// Sales start on the quarter hour, when the store's cache refreshes.
DateTimePicker::new(Product::sale_starts_at).minutes_step(15)
#     ,))
# }
# fn main() {}
```

[`minutes_step` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateTimePicker.html#method.minutes_step)

### Second increments [#seconds_step]

Show seconds and require them to be divisible by a step from 1 to 59. Invalid steps stop boot.

[`seconds_step` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateTimePicker.html#method.seconds_step)

## Calendar

Calendar options control navigation and selection. Date bounds still run on save.

### Starting weekday [#first_day_of_week]

Choose the calendar’s starting `Weekday` instead of the request locale’s default.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
# use halogen::form::{DateTimePicker, Form};
# use laravel::time::Weekday;
# use crate::models::Order;
# fn form(form: Form<Order>) -> Form<Order> {
#     form.components((
DateTimePicker::new(Order::shipped_at).first_day_of_week(Weekday::Monday)
#     ,))
# }
# fn main() {}
```

[`first_day_of_week` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateTimePicker.html#method.first_day_of_week)

### Empty calendar position [#default_focused_date]

Open an empty calendar on the supplied day instead of today. This does not set a submitted default value.

[`default_focused_date` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateTimePicker.html#method.default_focused_date)

### Calendar after selection [#without_closing_on_date_selection]

Keep the calendar open after choosing a day. Without this option, selecting a day closes it.

[`without_closing_on_date_selection` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateTimePicker.html#method.without_closing_on_date_selection)

### Browser-native input [#native]

Use the browser’s own date or time input. It receives bounds but does not draw the designed calendar options or stepped list; the server still checks rules.

[`native` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateTimePicker.html#method.native)

### Leading icon [#prefix_icon]

Draw an `Icon` before the input value, after any leading text.

[`prefix_icon` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateTimePicker.html#method.prefix_icon)

### Trailing icon [#suffix_icon]

Draw an `Icon` after the input value, before any trailing text.

[`suffix_icon` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateTimePicker.html#method.suffix_icon)

## Testing

Submit an accepted value and a rejected value, then reload the record to check what persisted. The [form testing guide](../testing/forms.md) covers typed data and field-error assertions.

```rust,no_run,test_harness {title="tests/orders.rs"}
use app::admin::resources::OrderResource;
use app::models::{Customer, Order, User};
use halogen::testing::prelude::*;
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;
use laravel::time::{Timestamp, ToSpan};

#[laravel::test]
async fn an_order_cant_be_placed_tomorrow(app: Application) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    let customer = Customer::factory().create().await?;
    let input = FormData::new()
        .set(Order::number, "10500")
        .set(Order::customer_id, customer.id)
        .set(Order::total, Decimal::from(120))
        .set(Order::shipping_country, "Canada")
        .set(Order::placed_at, Timestamp::now() + 24.hours());

    app.halogen()
        .store::<OrderResource>(input)
        .acting_as(&staff)
        .submitted_from(&app.halogen().create_url::<OrderResource>())
        .await
        .assert_redirect_back_with_errors(&["placed_at"]);
    Ok(())
}
```

## See also

- How-to: [Validate input](validation.md)
- Reference: [Field basics](field-basics.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- Testing: [Test forms](../testing/forms.md)
