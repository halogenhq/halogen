---
title: "Configure time zones and formatting"
description: Resolve IANA time zones and formatting locales for panel dates, amounts, inputs and application code.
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

Show dates and amounts using the store team's chosen conventions. Message language, formatting locale and time zone are independent settings, which the panel resolves for each request before its handler runs.

## Set the panel’s time zone

The default is UTC. Choose an IANA zone with the panel's `Timezone`:

::include[../../../go/examples/shop/docs/panels/time-zones/admin/panel.go#panels/time-zones/1]{meta='title="admin/panel.go"'}

The zone applies to date and time columns, and to pickers that set no zone of their own. The browser's own zone doesn't replace the panel setting. A zone outside the IANA database fails the boot check, and the application doesn't start:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel: the panel's time zone: "Mars/Olympus" isn't a time zone of the IANA database, such as "Asia/Ho_Chi_Minh": unknown time zone Mars/Olympus
```

Laravel for Go embeds the IANA database in every application, so a zone loads on a server that has none installed.

## Respect a user preference

Return a stored zone with `TimezoneFunc`:

::include[../../../go/examples/shop/docs/panels/time-zones/preference/panel.go#panels/time-zones/2]{meta='title="admin/panel.go"'}

The function takes the signed-in `*models.User` and returns the zone's name. Shop keeps it in a nullable column, so a member without one returns `""`. A guest, an empty name and a name outside the IANA database get the panel's `Timezone`.

## Override one control or column

A picker can show another zone with its own `Timezone`:

::include[../../../go/examples/shop/docs/panels/time-zones/picker/orders.go#panels/time-zones/3]{meta='title="admin/orders.go"'}

A displayed timestamp can also pin its zone:

::include[../../../go/examples/shop/docs/panels/time-zones/column/orders.go#panels/time-zones/4]{meta='title="admin/orders.go"'}

Timestamp values represent instants; changing the display zone doesn't change those instants, and the picker still sends its instant in UTC. A date alone has no zone to shift, so a `TextColumn` over a date with a `Timezone` fails the boot check, as a picker's or a column's zone outside the IANA database does.

## Read the zone in application code

Use the request's zone when formatting a timestamp in application code:

::include[../../../go/examples/shop/docs/panels/time-zones/widgets/orders_by_day.go#panels/time-zones/5]{meta='title="widgets/orders_by_day.go"'}

`i18n.Timezone(ctx)` returns the `*time.Location` that the panel's `Timezone` or `TimezoneFunc` chose for the request. Outside a panel request, as in a console command, it returns UTC. Go's `time.Format` writes English weekday and month names, so translating the panel doesn't translate that output. For daily reports, take the local calendar day with Laravel for Go's `date.Of(t.In(zone))`, and the day's first instant with its `In(zone)`, before querying the corresponding instants.

## Use the shared formatting helpers

The renderer's components read the panel's formatting context rather than the browser's defaults. The server supplies the resolved locale and zone in the shared props, as `panel.formattingLocale` and `panel.timezone`, and the hooks and formatting calls that read them are in [the shared frontend reference](../../shared/javascript-react.md#hooks).

## Choose a number and date locale [#write-numbers-in-the-readers-locale]

A fixed formatting locale, or a function per request, can differ from the interface language:

::include[../../../go/examples/shop/docs/panels/time-zones/formatting/panel.go#panels/time-zones/6]{meta='title="admin/panel.go"'}

`FormattingLocaleFunc` takes the request and the signed-in user, `nil` for a guest, and returns a BCP 47 tag and an error. An empty tag, or one that isn't BCP 47, falls back to the panel's `FormattingLocale`, then to the request's locale, and an error fails the request. A fixed tag that isn't BCP 47, such as `es_ES`, fails the boot check. Server code reads the request's with `i18n.FormattingLocale(ctx)`.

Numeric text inputs parse the same conventions:

::include[../../../go/examples/shop/docs/panels/time-zones/money/orders.go#panels/time-zones/7]{meta='title="admin/orders.go"'}

The input reads what the user types as the formatting locale writes it, groups it once the input loses focus and submits the number. Keep data numeric and let formatting supply separators and currency placement.

## See also

- Reference: [Page components and shared props](../../shared/pages.md)
- Reference: [Message catalog and translation keys](../../shared/catalog.md#locale-and-direction)
- Reference: [@halogenhq/core](../../shared/javascript-core.md)
- Explanation: [How a panel handles a request](../concepts/request-lifecycle.md)
