---
title: "Configure time zones and formatting"
description: Resolve IANA time zones and formatting locales for panel dates, amounts, inputs and application queries.
type: how-to
related:
  - panels/languages
  - forms/date-time-picker
  - tables/text-column
  - resources/exports
  - widgets/charts
prerequisites:
  - panels
filament: Timezones
---

Show an order in the store's time zone and format its total using the reader's conventions. You can choose both settings independently of the [interface language](languages.md).

## Set the panel’s time zone

Use `Panel::timezone` to replace the UTC default. Shop's `panel()` selects `America/New_York` even when the browser uses a different zone.

::include[../../../rust/examples/shop/docs/panels/src/time_zones.rs#panels/time-zones/1]{meta='title="src/admin/mod.rs"'}

The zone applies to timestamp columns and entries, date filters, exports and pickers without an override. An invalid fixed IANA zone fails boot.

## Respect a user preference

Chain `timezone_with` after the store's zone. Its callback takes `&User` and returns the stored `Option<String>`.

::include[../../../rust/examples/shop/docs/panels/src/time_zones.rs#panels/time-zones/2]{meta='title="src/admin/mod.rs"'}

Guests and users with a missing or invalid preference get the fixed zone.

## Override one control or column

In the orders resource, use `placed_at()` to build a required `DateTimePicker<Order, laravel::time::Timestamp>`. It binds to `Order::placed_at` and always uses the store's zone.

::include[../../../rust/examples/shop/docs/panels/src/time_zones.rs#panels/time-zones/3]{meta='title="src/admin/resources/orders.rs"'}

For the list, `placed()` returns a `TextColumn` over the same timestamp. Call `date_time()` and give the column the same zone as the picker.

::include[../../../rust/examples/shop/docs/panels/src/time_zones.rs#panels/time-zones/4]{meta='title="src/admin/resources/orders.rs"'}

The zone changes how users read the instant. It leaves the stored instant intact. [Date-only and time-only fields](../forms/date-time-picker.md) keep their own types.

## Read the zone in application code

Import `halogen::i18n::timezone` in the widget. The `placed_on(&Order) -> String` helper converts the timestamp to the request's zone before formatting the calendar day.

::include[../../../rust/examples/shop/docs/panels/src/time_zones.rs#panels/time-zones/5]{meta='title="src/admin/widgets/orders_by_day.rs"'}

This format uses English weekday and month names even on a translated page. Outside a panel request, `timezone()` returns UTC. For daily reports, find the boundaries of the local calendar day before querying the corresponding instants.

## Use the shared formatting helpers

The server supplies the resolved formatting locale and time zone in shared props. In a custom component, use the [renderer hooks and formatters](../../shared/javascript-react.md) to match the surrounding panel.

## Choose a number and date locale [#write-numbers-in-the-readers-locale]

Set `Panel::formatting_locale` to `es-ES` and let signed-in users override it with their saved locale. The resolver receives the request and an optional user.

::include[../../../rust/examples/shop/docs/panels/src/time_zones.rs#panels/time-zones/6]{meta='title="src/admin/mod.rs"'}

A missing or invalid result falls back to the fixed formatting locale, then to the request language. Invalid fixed BCP 47 tags fail boot. Read the resolved value with `halogen::i18n::formatting_locale()`.

The order resource's `form` takes and returns a `Form<Order>`. Its required `TextInput` binds to `Order::total` and specifies USD. The formatting locale controls how the field reads typed numbers.

::include[../../../rust/examples/shop/docs/panels/src/time_zones.rs#panels/time-zones/7]{meta='title="src/admin/resources/orders.rs"'}

Keep the amount numeric. Let the formatter place the currency and separators. A column, entry, stat or chart can choose its own locale with `locale`.

## See also

- **Reference** [Date and time fields](../forms/date-time-picker.md)
- **How-to** [Filter dates](../../tables/filters.md#date-filter)
- **Testing** [Test tables](../testing/tables.md)
