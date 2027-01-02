---
title: Text Entry
description: Show a record's text, dates, amounts and lists, or a value from related records and other services.
---

## Introduction

A text entry shows a value of the record as text. For example, to show a customer's name, pass its field to :rust[`TextEntry::new`]:go[`entries.NewTextEntry`]:php[`TextEntry::make`]:

::include[../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/1]{meta='title="src/admin/resources/customers.rs" preview="An entry labelled Name showing Ethan Carter."'}

::include[../../go/examples/shop/docs/infolists/text-entry/admin/resource.go#infolists/text-entry/1]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/app/Infolists/TextEntry/CustomerResource.php#infolists/text-entry/1]{meta='title="app/Admin/CustomerResource.php"'}

You may change how a value looks without changing what you store. For example, a status may appear as a badge and a total as an amount in dollars.

For labels, placeholders, links and access, see [entries](entries.md). If you know the [text column](../tables/text-column.md) of a table, most of its methods work the same way here.

## Adding text before or after a value

You may put a number sign before an order number using :rust[`prefix`]:go[`Prefix`]:php[`prefix`]:

::include[../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/4]{meta='title="src/admin/resources/orders.rs" preview="An order number showing as #10263."'}

::include[../../go/examples/shop/docs/infolists/text-entry/admin/orders.go#infolists/text-entry/4]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/infolists/text-entry.php#infolists/text-entry/4]{meta='title="app/Admin/OrderResource.php"'}

To name the unit of a quantity, use :rust[`suffix`]:go[`Suffix`]:php[`suffix`]. Halogen adds no space, so start the text with one:

::include[../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/5]{meta='title="src/admin/resources/products.rs" preview="A stock of 25 units."'}

::include[../../go/examples/shop/docs/infolists/text-entry/admin/products.go#infolists/text-entry/5]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/infolists/text-entry.php#infolists/text-entry/5]{meta='title="app/Admin/ProductResource.php"'}

## Showing a badge

You may put a value in a badge using :rust[`badge`]:go[`Badge`]:php[`badge`]. Give each stored value a name using :rust[`labels`]:go[`Labels`]:php[`labels`] and a color using :rust[`colors`]:go[`Colors`]:php[`colors`], or let an [enum](../resources/enums.md) bring both:

::include[../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/14]{meta='title="src/admin/resources/orders.rs" preview="A Shipped badge in the primary color."'}

::include[../../go/examples/shop/docs/infolists/text-entry/admin/orders.go#infolists/text-entry/14]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/infolists/text-entry.php#infolists/text-entry/14]{meta='title="app/Admin/OrderResource.php"'}

:::rust
Here, `enum_labels` and `enum_colors` read the label and the color of each `OrderStatus`. You may also name a single value, such as `(OrderStatus::Shipped, "On its way")`, with `labels`.
:::

:::go
Here, `EnumLabels` and `EnumColors` read the label and the color of each `OrderStatus`. You may also name a single value, such as `table.ValueLabel(models.OrderStatusShipped, "On its way")`.
:::

:::php
Here, `TextEntry::enum` reads the label and the color of each `OrderStatus`, and it reads the icon if the enum has one. To leave the icons out, call `withoutIcons`. For other values, use `TextEntry::make` and pass an array with the stored values as keys, such as `['shipped' => 'On its way']`.
:::

A badge is gray unless you give its value a color. If you name the same value twice, Halogen uses the last name.

To put an icon in the badge of each value, use :rust[`enum_icons`, or `icons` with pairs of a value and its icon]:go[`EnumIcons`, or `Icons` with pairs from `table.ValueIcon`]:php[`icons`]:

::include[../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/badge-icon]{meta='title="src/admin/resources/orders.rs" preview="A Shipped badge with a truck before its name."'}

::include[../../go/examples/shop/docs/infolists/text-entry/admin/orders.go#infolists/text-entry/badge-icon]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/infolists/text-entry.php#infolists/text-entry/badge-icon]{meta='title="app/Admin/OrderResource.php"'}

If every value should have the same color, use :rust[`color`]:go[`Color`]:php[`color`]. It also works on text without a badge:

::include[../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/15]{meta='title="src/admin/resources/products.rs" preview="The name Aria Wireless Headphones in green."'}

::include[../../go/examples/shop/docs/infolists/text-entry/admin/products.go#infolists/text-entry/15]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/infolists/text-entry.php#infolists/text-entry/15]{meta='title="app/Admin/ProductResource.php"'}

A color from :rust[`colors`]:go[`Colors`]:php[`colors`] takes precedence over this one.

If the color depends on more than the value, return it from :rust[`color_with`]:go[`ColorFunc`]:php[`colorUsing`], which receives the whole record. In this example, zero appears in red and quantities from one to nine appear in amber:

::include[../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/color-of-record]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/infolists/text-entry/admin/products.go#infolists/text-entry/color-of-record]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/infolists/text-entry.php#infolists/text-entry/color-of-record]{meta='title="app/Admin/ProductResource.php"'}

## Showing a person's avatar

If an entry names a person, you may show their initials before the name using :rust[`avatar`]:go[`Avatar`]:php[`avatar`]:

::include[../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/avatar]{meta='title="src/admin/resources/customers.rs" preview="The initials EC before Ethan Carter."'}

::include[../../go/examples/shop/docs/infolists/text-entry/admin/customers.go#infolists/text-entry/avatar]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/infolists/text-entry.php#infolists/text-entry/avatar]{meta='title="app/Admin/CustomerResource.php"'}

Halogen picks the avatar's color from the name, so a person has the same color everywhere in the panel.

## Adding an icon

You may show an icon before the value using :rust[`icon`]:go[`Icon`]:php[`icon`]:

::include[../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/11]{meta='title="src/admin/resources/orders.rs" preview="A map pin before United States."'}

::include[../../go/examples/shop/docs/infolists/text-entry/admin/orders.go#infolists/text-entry/11]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/infolists/text-entry.php#infolists/text-entry/11]{meta='title="app/Admin/OrderResource.php"'}

The icon is muted by default. To give it a color, use :rust[`icon_color`]:go[`IconColor`]:php[`iconColor`]:

::include[../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/12]{meta='title="src/admin/resources/orders.rs" preview="A green map pin before United States."'}

::include[../../go/examples/shop/docs/infolists/text-entry/admin/orders.go#infolists/text-entry/12]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/infolists/text-entry.php#infolists/text-entry/12]{meta='title="app/Admin/OrderResource.php"'}

To put it after the value, use :rust[`icon_position`]:go[`IconPosition`]:php[`iconPosition`]:

::include[../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/13]{meta='title="src/admin/resources/orders.rs" preview="United States followed by a map pin."'}

::include[../../go/examples/shop/docs/infolists/text-entry/admin/orders.go#infolists/text-entry/13]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/infolists/text-entry.php#infolists/text-entry/13]{meta='title="app/Admin/OrderResource.php"'}

If the icon depends on the record, return it from :rust[`icon_with`]:go[`IconFunc`]:php[`iconUsing`]. Here, a speech bubble marks an order that has a note:

::include[../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/icon-of-record]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/infolists/text-entry/admin/orders.go#infolists/text-entry/icon-of-record]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/infolists/text-entry.php#infolists/text-entry/icon-of-record]{meta='title="app/Admin/OrderResource.php"'}

If the icon should replace the text, use an [icon entry](icon-entry.md).

## Formatting numbers and prices

You may group the digits of a number using :rust[`numeric`]:go[`Numeric`]:php[`numeric`]. Pass the number of decimal places to show:

::include[../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/24]{meta='title="src/admin/resources/products.rs" preview="A price of 249.00 without a currency sign."'}

::include[../../go/examples/shop/docs/infolists/text-entry/admin/products.go#infolists/text-entry/24]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/infolists/text-entry.php#infolists/text-entry/24]{meta='title="app/Admin/ProductResource.php"'}

If your column counts in a smaller unit than your team does, divide the number using :rust[`divide_by`]:go[`DivideBy`]:php[`divideBy`]. Here, the shop counts its stock by the dozen:

::include[../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/divided]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/infolists/text-entry/admin/products.go#infolists/text-entry/divided]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/infolists/text-entry.php#infolists/text-entry/divided]{meta='title="app/Admin/ProductResource.php"'}

To shorten a large number, add :rust[`compact`]:go[`Compact`]:php[`compact`]. Then `12000` reads 12K.

For money, pass a three-letter ISO 4217 currency code to :rust[`money`]:go[`Money`]:php[`money`]:

::include[../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/25]{meta='title="src/admin/resources/orders.rs" preview="A total of $378.00."'}

::include[../../go/examples/shop/docs/infolists/text-entry/admin/orders.go#infolists/text-entry/25]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/infolists/text-entry.php#infolists/text-entry/25]{meta='title="app/Admin/OrderResource.php"'}

If your records are in several currencies, pass a function to :rust[`money_with`]:go[`MoneyFunc`]:php[`moneyUsing`] and return the code for the record. If your model keeps the code in a column, return that column. Here, an order is charged in the currency of the country it ships to:

::include[../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/money-with]{meta='title="src/admin/resources/orders.rs" preview="A total of £129.00 for an order to the United Kingdom."'}

::include[../../go/examples/shop/docs/infolists/text-entry/admin/orders.go#infolists/text-entry/money-with]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/infolists/text-entry.php#infolists/text-entry/money-with]{meta='title="app/Admin/OrderResource.php"'}

If the function returns :rust[`None`]:go[an empty string]:php[`null`], the amount uses the currency you passed to :rust[`money`]:go[`Money`]:php[`money`]. Without one, it shows as a plain number.

If your column stores amounts in cents, or in the smallest unit of another currency, add :rust[`minor_units`]:go[`MinorUnits`]:php[`minorUnits`]. Then `500` is $5.00 in dollars and ¥500 in yen. This replaces the divisor, so an entry can't have both.

By default, Halogen uses the currency's own decimal places. A price in yen or dong has none. You may change them by adding :rust[`numeric`]:go[`Numeric`]:php[`numeric`]:

::include[../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/whole-money]{meta='title="src/admin/resources/orders.rs" preview="A total of $378 without the cents."'}

::include[../../go/examples/shop/docs/infolists/text-entry/admin/orders.go#infolists/text-entry/whole-money]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/infolists/text-entry.php#infolists/text-entry/whole-money]{meta='title="app/Admin/OrderResource.php"'}

### Choosing a locale

By default, a number follows the [language of the viewer](../panels/languages.md). If its format should stay the same for everyone, pass a BCP 47 language tag to :rust[`locale`]:go[`Locale`]:php[`locale`]. Here, the total is in euros and uses German punctuation:

::include[../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/26]{meta='title="src/admin/resources/orders.rs" preview="A total of 378,00 € in the German format."'}

::include[../../go/examples/shop/docs/infolists/text-entry/admin/orders.go#infolists/text-entry/26]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/infolists/text-entry.php#infolists/text-entry/26]{meta='title="app/Admin/OrderResource.php"'}

A currency or a locale only changes how the number looks. Halogen doesn't convert the amount.

## Formatting dates and times

By default, a timestamp shows its date and time. To show the date alone, use :rust[`date`]:go[`Date`]:php[`date`]:

::include[../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/16]{meta='title="src/admin/resources/orders.rs" preview="Placed at showing Nov 14, 2026."'}

::include[../../go/examples/shop/docs/infolists/text-entry/admin/orders.go#infolists/text-entry/16]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/infolists/text-entry.php#infolists/text-entry/16]{meta='title="app/Admin/OrderResource.php"'}

To ask for both parts explicitly, use :rust[`date_time`]:go[`DateTime`]:php[`dateTime`]:

::include[../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/17]{meta='title="src/admin/resources/orders.rs" preview="Shipped at showing Nov 15, 2026, 4:05 PM."'}

::include[../../go/examples/shop/docs/infolists/text-entry/admin/orders.go#infolists/text-entry/17]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/infolists/text-entry.php#infolists/text-entry/17]{meta='title="app/Admin/OrderResource.php"'}

To show the time of a timestamp alone, use :rust[`time`]:go[`Time`]:php[`time`]:

::include[../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/18]{meta='title="src/admin/resources/orders.rs" preview="Placed at showing 9:30 AM."'}

::include[../../go/examples/shop/docs/infolists/text-entry/admin/orders.go#infolists/text-entry/18]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/infolists/text-entry.php#infolists/text-entry/18]{meta='title="app/Admin/OrderResource.php"'}

The same method shows a time of day that has no date. The field holds it as :rust[a `civil::Time`]:go[text, such as `18:30:00`]:php[text, such as `18:30:00`]. For example, a customer may ask the courier to come after 6:30 PM:

::include[../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/clock-time]{meta='title="src/admin/resources/orders.rs" preview="Deliver after showing 6:30 PM."'}

::include[../../go/examples/shop/docs/infolists/text-entry/admin/orders.go#infolists/text-entry/clock-time]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/infolists/text-entry.php#infolists/text-entry/clock-time]{meta='title="app/Admin/OrderResource.php"'}

:rust[The field must hold the right kind of value. An order number is text, so you can't show it as a date:]:go[The field must hold the right kind of value. An order number is text, so you can't show it as a date:]:php[Use these methods on a column that holds a date or a time. An order number is text, so it stays as it is.]

:::rust
::include[../../rust/examples/shop/tests/compile_fail/infolists/text_entry/usage_2.rs#infolists/text-entry/2]{lang="rust,compile_fail" meta='title="src/admin/resources/orders.rs"'}

The compiler reports:

```text
error[E0277]: a date component can't show a column of type `String`
```
:::

:::go
::include[../../go/examples/shop/docs/infolists/text-entry/admin/orders.go#infolists/text-entry/2]{meta='title="admin/orders.go"'}

When the panel registers, Halogen reports:

```text
laravel: the package *halogen.Panel[shop/models.User]: admin/orders.go:18: halogen: the admin panel's orders resource: its infolist: the number entry, whose type is string, shows a date, which only a time.Time or a date.Date column holds
```
:::

### Choosing how much detail to show

By default, dates use the medium style and times use the short style. To spell out the month, pass the long style to :rust[`date_style`]:go[`DateStyle`]:php[`dateStyle`]:

::include[../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/19]{meta='title="src/admin/resources/orders.rs" preview="Placed at showing November 14, 2026."'}

::include[../../go/examples/shop/docs/infolists/text-entry/admin/orders.go#infolists/text-entry/19]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/infolists/text-entry.php#infolists/text-entry/19]{meta='title="app/Admin/OrderResource.php"'}

To include the seconds, pass the medium style to :rust[`time_style`]:go[`TimeStyle`]:php[`timeStyle`]:

::include[../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/20]{meta='title="src/admin/resources/orders.rs" preview="Placed at showing 9:30:00 AM."'}

::include[../../go/examples/shop/docs/infolists/text-entry/admin/orders.go#infolists/text-entry/20]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/infolists/text-entry.php#infolists/text-entry/20]{meta='title="app/Admin/OrderResource.php"'}

### Showing how long ago something happened

If the age of an order matters more than its date, use :rust[`since`]:go[`Since`]:php[`since`]. It shows a relative time such as **3 days ago**. If the moment is more than 30 days away, it shows the day, such as **Nov 11**, and adds the year if it isn't this one:

::include[../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/since]{meta='title="src/admin/resources/orders.rs" preview="Placed at showing when the order came in."'}

::include[../../go/examples/shop/docs/infolists/text-entry/admin/orders.go#infolists/text-entry/since]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/infolists/text-entry.php#infolists/text-entry/since]{meta='title="app/Admin/OrderResource.php"'}

You may keep the exact moment within reach using :rust[`date_time_tooltip`]:go[`DateTimeTooltip`]:php[`dateTooltip`]. It appears when someone hovers over the value or focuses it:

::include[../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/21]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/infolists/text-entry/admin/orders.go#infolists/text-entry/21]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/infolists/text-entry.php#infolists/text-entry/21]{meta='title="app/Admin/OrderResource.php"'}

:::rust
You may also show the date alone using `date_tooltip` or the time alone using `time_tooltip`. If the entry shows the date itself, `since_tooltip` adds the relative time:
:::

:::go
You may also show the date alone using `DateTooltip` or the time alone using `TimeTooltip`. If the entry shows the date itself, `SinceTooltip` adds the relative time:
:::

:::php
You may choose another format, such as `DateFormat::Date` for the date alone or `DateFormat::Time` for the time alone. If the entry shows the date itself, `DateFormat::Since` adds the relative time:
:::

::include[../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/date-tooltips]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/infolists/text-entry/admin/orders.go#infolists/text-entry/date-tooltips]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/infolists/text-entry.php#infolists/text-entry/date-tooltips]{meta='title="app/Admin/OrderResource.php"'}

### Choosing a time zone

By default, a timestamp uses the [panel's time zone](../panels/languages.md#time-zones), :rust[which is UTC until you set another.]:go[which is UTC until you set another.]:php[which is your application's unless you change it.] You may also let each user have their own.

If the time at the warehouse matters, pass an IANA time zone name to :rust[`timezone`]:go[`Timezone`]:php[`timezone`]:

::include[../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/22]{meta='title="src/admin/resources/orders.rs" preview="Shipped, warehouse time showing Nov 15, 2026, 10:05 AM."'}

::include[../../go/examples/shop/docs/infolists/text-entry/admin/orders.go#infolists/text-entry/22]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/infolists/text-entry.php#infolists/text-entry/22]{meta='title="app/Admin/OrderResource.php"'}

A calendar date or a time of day has no time zone to convert, so Halogen rejects a time zone on either kind of field.

## Showing phone numbers

If your team enters phone numbers with a [phone input](../forms/phone-input.md), use :rust[`phone`]:go[`Phone`]:php[`phone`] to group the digits and to call the number with a click:

::include[../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/phone]{meta='title="src/admin/resources/customers.rs" preview="A customer’s Phone showing +1 415 555 0142 as a link."'}

::include[../../go/examples/shop/docs/infolists/text-entry/admin/customers.go#infolists/text-entry/phone]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/infolists/text-entry.php#infolists/text-entry/phone]{meta='title="app/Admin/CustomerResource.php"'}

The :rust[`PhoneFormat::National`]:go[`PhoneFormatNational`]:php[`PhoneFormat::National`] format leaves out the calling code, as in `(415) 555-0142`. If the entry has a link or a tooltip of its own, it keeps that in place of the call. Text that isn't a phone number stays as it is.

## Showing names in place of codes

If you store a two-letter country code such as `US`, you may show the country's name in the viewer's language using :rust[`country_name`]:go[`CountryName`]:php[`countryName`]:

::include[../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/country-name]{meta='title="src/admin/resources/customers.rs" preview="A customer’s country showing United States for the code US."'}

::include[../../go/examples/shop/docs/infolists/text-entry/admin/customers.go#infolists/text-entry/country-name]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/infolists/text-entry.php#infolists/text-entry/country-name]{meta='title="app/Admin/CustomerResource.php"'}

For a currency code, :rust[`currency_name`]:go[`CurrencyName`]:php[`currencyName`] shows the currency's name and its code:

::include[../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/currency-name]{meta='title="src/admin/resources/orders.rs" preview="US Dollar (USD) for the code USD."'}

::include[../../go/examples/shop/docs/infolists/text-entry/admin/orders.go#infolists/text-entry/currency-name]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/infolists/text-entry.php#infolists/text-entry/currency-name]{meta='title="app/Admin/OrderResource.php"'}

You may also name a language using :rust[`language_name`]:go[`LanguageName`]:php[`languageName`] and a time zone using :rust[`time_zone_name`]:go[`TimeZoneName`]:php[`timeZoneName`]. A time zone also shows its offset from UTC:

::include[../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/language-and-time-zone]{meta='title="src/admin/resources/team.rs" preview="Spanish as the locale and Europe/Madrid with its offset as the time zone."'}

::include[../../go/examples/shop/docs/infolists/text-entry/admin/team.go#infolists/text-entry/language-and-time-zone]{meta='title="admin/team.go"'}

::include[../../php/examples/shop/docs/infolists/text-entry.php#infolists/text-entry/language-and-time-zone]{meta='title="app/Admin/TeamResource.php"'}

If the browser doesn't know a code, the entry shows the stored value.

## Fitting long text

By default, long text continues on another line and keeps its own line breaks. You may cut it after a number of characters using :rust[`limit`]:go[`Limit`]:php[`limit`]:

::include[../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/6]{meta='title="src/admin/resources/products.rs" preview="The name cut to Aria Wirel and an ellipsis."'}

::include[../../go/examples/shop/docs/infolists/text-entry/admin/products.go#infolists/text-entry/6]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/infolists/text-entry.php#infolists/text-entry/6]{meta='title="app/Admin/ProductResource.php"'}

To cut it at the end of a word, use :rust[`words`]:go[`Words`]:php[`words`]. In both cases, hovering over the text shows the full value:

::include[../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/7]{meta='title="src/admin/resources/products.rs" preview="The name cut to Aria Wireless and an ellipsis."'}

::include[../../go/examples/shop/docs/infolists/text-entry/admin/products.go#infolists/text-entry/7]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/infolists/text-entry.php#infolists/text-entry/7]{meta='title="app/Admin/ProductResource.php"'}

If you'd rather limit the height, pass the number of lines to :rust[`line_clamp`]:go[`LineClamp`]:php[`lineClamp`]:

::include[../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/8]{meta='title="src/admin/resources/orders.rs" preview="The first line of a delivery note, ending in an ellipsis."'}

::include[../../go/examples/shop/docs/infolists/text-entry/admin/orders.go#infolists/text-entry/8]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/infolists/text-entry.php#infolists/text-entry/8]{meta='title="app/Admin/OrderResource.php"'}

To keep a value on one line, use :rust[`without_wrap`]:go[`WithoutWrap`]:php[`withoutWrap`]. If the text is too long, it ends in an ellipsis:

::include[../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/without-wrap]{meta='title="src/admin/resources/orders.rs" preview="A delivery note on one line, ending in an ellipsis."'}

::include[../../go/examples/shop/docs/infolists/text-entry/admin/orders.go#infolists/text-entry/without-wrap]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/infolists/text-entry.php#infolists/text-entry/without-wrap]{meta='title="app/Admin/OrderResource.php"'}

Each limit must be at least one.

### Changing the size, weight and font

By default, an entry uses small text at a normal weight. You may make a value stand out like a heading using :rust[`size`]:go[`Size`]:php[`size`] and :rust[`weight`]:go[`Weight`]:php[`weight`]:

::include[../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/9]{meta='title="src/admin/resources/products.rs" preview="The name Aria Wireless Headphones in large, semibold text."'}

::include[../../go/examples/shop/docs/infolists/text-entry/admin/products.go#infolists/text-entry/9]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/infolists/text-entry.php#infolists/text-entry/9]{meta='title="app/Admin/ProductResource.php"'}

A monospace font helps your team tell similar codes apart. Choose one using :rust[`font_family`]:go[`FontFamily`]:php[`fontFamily`], and add a copy button using :rust[`copyable`]:go[`Copyable`]:php[`copyable`]:

::include[../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/10]{meta='title="src/admin/resources/products.rs" preview="The SKU AUD-1001 in a monospace font beside a copy button."'}

::include[../../go/examples/shop/docs/infolists/text-entry/admin/products.go#infolists/text-entry/10]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/infolists/text-entry.php#infolists/text-entry/10]{meta='title="app/Admin/ProductResource.php"'}

## Showing a list

If the field holds a list, the entry separates its items with commas. To give each item its own line, use :rust[`list`]:go[`List`]:php[`list`]:

::include[../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/27]{meta='title="src/admin/resources/customers.rs" preview="Tags showing wholesale and vip on two lines."'}

::include[../../go/examples/shop/docs/infolists/text-entry/admin/customers.go#infolists/text-entry/27]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/infolists/text-entry.php#infolists/text-entry/27]{meta='title="app/Admin/CustomerResource.php"'}

To put a bullet before each item, use :rust[`bulleted`]:go[`Bulleted`]:php[`bulleted`]:

::include[../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/28]{meta='title="src/admin/resources/customers.rs" preview="Tags showing wholesale and vip as two bullet points."'}

::include[../../go/examples/shop/docs/infolists/text-entry/admin/customers.go#infolists/text-entry/28]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/infolists/text-entry.php#infolists/text-entry/28]{meta='title="app/Admin/CustomerResource.php"'}

If you store the items in one string, pass the text between them to :rust[`separator`]:go[`Separator`]:php[`separator`]. Here, each keyword gets a badge:

::include[../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/30]{meta='title="src/admin/resources/products.rs" preview="Four gray badges for over-ear, noise cancelling, bluetooth and travel."'}

::include[../../go/examples/shop/docs/infolists/text-entry/admin/products.go#infolists/text-entry/30]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/infolists/text-entry.php#infolists/text-entry/30]{meta='title="app/Admin/ProductResource.php"'}

### Limiting the number of items

To show the first few items and count the others, pass a number to :rust[`limit_list`]:go[`LimitList`]:php[`limitList`]:

::include[../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/limit-list]{meta='title="src/admin/resources/customers.rs" preview="Two tags, wholesale and vip, followed by a count of two more."'}

::include[../../go/examples/shop/docs/infolists/text-entry/admin/customers.go#infolists/text-entry/limit-list]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/infolists/text-entry.php#infolists/text-entry/limit-list]{meta='title="app/Admin/CustomerResource.php"'}

You may let your team reveal the other items and hide them again using :rust[`expandable_limited_list`]:go[`ExpandableLimitedList`]:php[`expandableLimitedList`]:

::include[../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/29]{meta='title="src/admin/resources/customers.rs" preview="Five order numbers in badges above a button that shows two more."'}

::include[../../go/examples/shop/docs/infolists/text-entry/admin/customers.go#infolists/text-entry/29]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/infolists/text-entry.php#infolists/text-entry/29]{meta='title="app/Admin/CustomerResource.php"'}

:::rust
These methods need a list column, a list that you calculate or a relationship. The compiler rejects them on a single value.
:::

:::go
`Bulleted` and `ExpandableLimitedList` need a list field, a list that you calculate or a relationship to many records. The panel fails to start if you use them on a single value. On text with a separator, use `List` and `LimitList`.
:::

:::php
The `list` and `bulleted` methods need a JSON column, a list that you calculate or a relationship to many records. The panel doesn't start if you use them on a column of text. `expandableLimitedList` needs `limitList`, and `separator` needs text.
:::

## Showing formatted text

If your notes are written in Markdown, you may show them with their formatting using :rust[`markdown`]:go[`Markdown`]:php[`markdown`]:

::include[../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/31]{meta='title="src/admin/resources/orders.rs" preview="A delivery note with front desk in bold above two bullet points."'}

::include[../../go/examples/shop/docs/infolists/text-entry/admin/orders.go#infolists/text-entry/31]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/infolists/text-entry.php#infolists/text-entry/31]{meta='title="app/Admin/OrderResource.php"'}

If the field already holds HTML, use :rust[`html`]:go[`HTML`]:php[`html`]:

::include[../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/32]{meta='title="src/admin/resources/products.rs" preview="A description with active noise cancelling in bold above two bullet points."'}

::include[../../go/examples/shop/docs/infolists/text-entry/admin/products.go#infolists/text-entry/32]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/infolists/text-entry.php#infolists/text-entry/32]{meta='title="app/Admin/ProductResource.php"'}

In both cases, the server removes any HTML that the [rich editor](../forms/rich-editor.md) doesn't allow before it sends the text.

You may also place the entry [in a form](entries.md#using-an-entry-in-a-form), beside the field that edits the same text. It shows the text that is saved, so it follows your changes after you save them. If the field is [translatable](../forms/translatable-fields.md), the entry doesn't format the text.

### Showing images from a disk

A rich editor saves its images on a disk and keeps their paths in the HTML. To show them, pass the editor's disk to :rust[`file_attachments_disk`]:go[`FileAttachmentsDisk`]:php[`fileAttachmentsDisk`]:

::include[../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/attachments]{meta='title="src/admin/resources/products.rs" preview="A description with a drawing of the headphones between two paragraphs."'}

::include[../../go/examples/shop/docs/infolists/text-entry/admin/products.go#infolists/text-entry/attachments]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/infolists/text-entry.php#infolists/text-entry/attachments]{meta='title="app/Admin/ProductResource.php"'}

:rust[By default, images on the `public` disk have public URLs.]:go[By default, images on the `public` disk have public URLs.]:php[By default, images on a disk whose `visibility` is `public` in `config/filesystems.php` have public URLs.] On other disks, Halogen signs URLs that last 30 minutes. A private disk doesn't work with a column of a related record:php[, nor with a value that you calculate].

In this example, anyone may read the bucket, so :rust[`file_attachments_visibility`]:go[`FileAttachmentsVisibility`]:php[`fileAttachmentsVisibility`] asks for public URLs. If you set the visibility without naming a disk, Halogen uses the default disk. Both methods need :rust[`html`]:go[`HTML`]:php[`html`], and the panel fails to start without it.

### Showing custom blocks

If the rich editor has [custom blocks](../forms/rich-editor.md#showing-blocks-on-the-view-page), :rust[name each one on the entry using `custom_block`]:go[name each one on the entry using `CustomBlock`]:php[pass their classes to `customBlocks`]. The entry leaves out any block that you don't name. This method needs :rust[`html`]:go[`HTML`]:php[`html`] too.

## Showing translated text

Your team chooses a content language on the page. To show a [translated field](../forms/translatable-fields.md) in that language, use :rust[`translatable`]:go[`Translatable`]:php[`translatable`]:

::include[../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/translated]{meta='title="src/admin/resources/products.rs" preview="A product summary in Spanish."'}

::include[../../go/examples/shop/docs/infolists/text-entry/admin/products.go#infolists/text-entry/translated]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/infolists/text-entry.php#infolists/text-entry/translated]{meta='title="app/Admin/ProductResource.php"'}

The panel needs its content languages and a translation driver that handles the field. Halogen checks both :rust[when the panel registers]:go[when the panel registers]:php[in the panel's test]. If a translation is missing and the driver falls back to another language, the entry names that language.

## Reading related records

You may show a field of a related record using :rust[`TextEntry::relationship`]:go[`entries.NewTextEntry`]:php[`TextEntry::relationship`]. :rust[Pass the relationship and the field to read. ]:go[Point at the field through the relationship. For a relationship to several records, `entries.NewRelationshipTextEntry` takes the relationship and a function that returns the field. ]:php[Reach the field through the relationship. ]Here, the product shows its category's name:

::include[../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/33]{meta='title="src/admin/resources/products.rs" preview="A category of Headphones."'}

::include[../../go/examples/shop/docs/infolists/text-entry/admin/products.go#infolists/text-entry/33]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/infolists/text-entry.php#infolists/text-entry/33]{meta='title="app/Admin/ProductResource.php"'}

If the relationship holds many records, the entry shows a list. The [methods for lists](#showing-a-list) work on it too.

This entry only works in an infolist, because a form doesn't load related records.

:::rust
Write the relationship as a path, such as `Product::category`, inside the resource's own `infolist` method. The resource reads the relationship's name from there.
:::

:::go
Pass a pointer to the relationship and the name of the column. Halogen checks the column when the panel registers.
:::

:::php
`$product->category` names the relationship and `->name` the column of the related record. When the panel starts, Halogen checks both.
:::

### Peeking at the related record

While your team looks at an order, they may need the customer's phone number. You may show more of the related record in a small card using :rust[`peek`]:go[`Peek`]:php[`peek`], so nobody has to leave the page:

::include[../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/peek]{meta='title="src/admin/resources/orders.rs" preview="A card open below Ethan Carter that shows the name, email, phone and country of the customer, and the date they joined."'}

::include[../../go/examples/shop/docs/infolists/text-entry/admin/orders.go#infolists/text-entry/peek]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/infolists/text-entry.php#infolists/text-entry/peek]{meta='title="app/Admin/OrderResource.php"'}

The name has a dotted line below it. The card opens when someone rests the pointer on the name, focuses it or presses it. If the entry also has a link or a tooltip, a button beside the name opens the card.

The card shows the infolist of the customer's own resource, without its actions and the sections that [load later](entries.md#loading-a-section-later). Someone who may not view the customer sees the name alone.

To show only a few values, choose them with the :rust[`peek_with`]:go[`PeekFunc`]:php[`peekUsing`] method. They appear in the order you name them:

::include[../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/peek-with]{meta='title="src/admin/resources/orders.rs" preview="The same card with the email and phone of the customer alone."'}

::include[../../go/examples/shop/docs/infolists/text-entry/admin/orders.go#infolists/text-entry/peek-with]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/infolists/text-entry.php#infolists/text-entry/peek-with]{meta='title="app/Admin/OrderResource.php"'}

Each value must be an entry of the customer's infolist, and it keeps the label and the format it has there. You may also choose a related, calculated or counted value, as with the [peek of a column](../tables/relationship-columns.md#peeking-at-the-related-record).

A peek needs a relationship to one record, whose model has a resource with an infolist. Halogen checks this when the panel starts.

### Counting and adding up records

You may also show a summary of the related records. :rust[Each method takes the relationship. All but the count and the check also take the field to use:]:go[Each method takes the relationship. All but the count and the check also take a function that returns the field to use:]:php[The count and the check take the relationship, and the others take the field to use:]

- :rust[`TextEntry::count`]:go[`entries.NewCountTextEntry`]:php[`TextEntry::count`] shows how many records there are.
- :rust[`TextEntry::sum`]:go[`entries.NewSumTextEntry`]:php[`TextEntry::sum`] adds up a field.
- :rust[`TextEntry::avg`]:go[`entries.NewAvgTextEntry`]:php[`TextEntry::avg`] shows the average of a field.
- :rust[`TextEntry::max`]:go[`entries.NewMaxTextEntry`]:php[`TextEntry::max`] shows the largest value of a field, such as the last date.
- :rust[`TextEntry::min`]:go[`entries.NewMinTextEntry`]:php[`TextEntry::min`] shows the smallest.
- :rust[`TextEntry::exists`]:go[`entries.NewExistsTextEntry`]:php[`TextEntry::exists`] shows whether there are any records.

Here, an order shows a summary of its lines:

::include[../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/36]{meta='title="src/admin/resources/orders.rs" preview="Two order lines, two units, an average line price of $189.00 and Yes for Has items."'}

::include[../../go/examples/shop/docs/infolists/text-entry/admin/orders.go#infolists/text-entry/36]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/infolists/text-entry.php#infolists/text-entry/36]{meta='title="app/Admin/OrderResource.php"'}

If there are no records, the sum is zero, and the average, the largest and the smallest value show their placeholder.

:::go
The model needs a field for each result. Name it after the relationship, the calculation and the field, then add the tag that Halogen fills it from:

| Field | Type | Tag |
|---|---|---|
| `ItemsCount` | `*int64` | `model:"count"` |
| `ItemsSumQuantity` | `*int64` | `model:"sum=items.quantity"` |
| `ItemsAvgUnitPrice` | `*float64` | `model:"avg=items.unit_price"` |
| `ItemsMaxUnitPrice` | A pointer to the field's type | `model:"max=items.unit_price"` |
| `ItemsMinUnitPrice` | A pointer to the field's type | `model:"min=items.unit_price"` |
| `ItemsExists` | `*bool` | `model:"exists=items"` |
:::

If the panel has a resource for the related records, Halogen only counts those the user may list. Someone who can't list them receives no number at all.

## Calculating a value

You may work out a value from the record using :rust[`TextEntry::computed`]:go[`entries.NewComputedTextEntry`]:php[`TextEntry::computed`]. Give the entry a name, then a function that returns the value. Here, the margin is the price without the cost:

::include[../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/35]{meta='title="src/admin/resources/products.rs" preview="A margin of $130.50."'}

::include[../../go/examples/shop/docs/infolists/text-entry/admin/products.go#infolists/text-entry/35]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/infolists/text-entry.php#infolists/text-entry/35]{meta='title="app/Admin/ProductResource.php"'}

The function runs on the server. To show the placeholder, return :rust[`None`]:go[nil]:php[`null`]. A margin gives away the cost, so it uses [the same ability](entries.md#deciding-who-sees-a-value).

## Loading a value from another service

If the value comes from another service, use :rust[`TextEntry::loaded`]:go[`entries.NewLoadedTextEntry`]:php[`TextEntry::loaded`]. :rust[The first function returns the key to look up, and the second one loads the values.]:go[The first function returns the key to look up, and the second one loads the values.]:php[Its function loads the values, as `Tracking::deliveries` does on [Relationship Columns](../tables/relationship-columns.md).] Here, the carrier knows where the parcel is:

::include[../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/delivery]{meta='title="src/admin/resources/orders.rs" preview="Order 10263 beside a delivery that reads Out for delivery."'}

::include[../../go/examples/shop/docs/infolists/text-entry/admin/deliveries.go#infolists/text-entry/delivery]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/infolists/text-entry.php#infolists/text-entry/delivery]{meta='title="app/Admin/OrderResource.php"'}

:rust[The second function, `deliveries`, receives a list of keys and returns a value for each.]:go[The second function, `deliveries`, receives a list of keys and returns a value for each.]:php[The function receives a list of records and returns their values by ID.] You may share it with a [column that loads a page of values](../tables/relationship-columns.md) at once. On the View page, the list holds one :rust[key]:go[key]:php[record]. If the answer leaves the :rust[key]:go[key]:php[record] out, the entry shows its placeholder.

If a [plugin](../plugins/index.md) stores a value in its own table, you may show it using :rust[`TextEntry::related`]:go[`entries.NewRelatedTextEntry`]:php[`TextEntry::loaded`]. :rust[Pass the plugin's related value as the type and its name as the argument.]:go[Pass a pointer to the model's field that the plugin fills.]:php[Pass the `load` method of the plugin's related value.] Here, the products show the reorder point of a stock plugin in both a column and an entry:

::include[../../rust/examples/shop/docs/extending/src/custom_components.rs#extending/custom-components/related-columns]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/extending/custom-components/admin/reorder_points.go#extending/custom-components/related-columns]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/app/RelatedValues/ReorderedProductResource.php#extending/custom-components/related-columns]{meta='title="app/Admin/ProductResource.php"'}

:rust[The entry gets its value through the plugin's form field, so the resource's form needs that field. A user who can't see the field doesn't see the value here either.]:go[The entry gets its value through the plugin's form field, so the resource's form needs that field. A user who can't see the field doesn't see the value here either.]:php[The entry doesn't know about the plugin's form field. If only some users may see the field, give the entry the same `visibleFor`.]

## Available methods

A text entry also has the [methods that entries share](entries.md).

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Value | `TextEntry::new` | `NewTextEntry` | `TextEntry::make`, `TextEntry::enum` | Read a field from the record. |
| Affixes | `prefix`, `suffix` | `Prefix`, `Suffix` | `prefix`, `suffix` | Put text before or after the value. |
| Badge | `badge` | `Badge` | `badge` | Put each value in a badge. |
| Names and colors | `labels`, `enum_labels`, `colors`, `enum_colors`, `color` | `Labels`, `EnumLabels`, `Colors`, `EnumColors`, `Color` | `labels`, `colors`, `color` | Name and color each value, or color them all. |
| Icon of each value | `icons`, `enum_icons` | `Icons`, `EnumIcons` | `icons`, `withoutIcons` | Show an icon in each value's badge. |
| Look by record | `color_with`, `icon_with` | `ColorFunc`, `IconFunc` | `colorUsing`, `iconUsing` | Choose the color or the icon with a function. |
| Avatar | `avatar` | `Avatar` | `avatar` | Show a person's initials before the name. |
| Icon | `icon`, `icon_color`, `icon_position` | `Icon`, `IconColor`, `IconPosition` | `icon`, `iconColor`, `iconPosition` | Show an icon on either side. |
| Numbers | `numeric`, `money`, `money_with`, `locale` | `Numeric`, `Money`, `MoneyFunc`, `Locale` | `numeric`, `money`, `moneyUsing`, `locale` | Set decimal places, one currency, a currency for each record or a language tag. |
| Scale | `divide_by`, `minor_units`, `compact` | `DivideBy`, `MinorUnits`, `Compact` | `divideBy`, `minorUnits`, `compact` | Change units, read amounts stored in cents or shorten large numbers. |
| Dates | `date`, `date_time`, `time`, `since` | `Date`, `DateTime`, `Time`, `Since` | `date`, `dateTime`, `time`, `since` | Show a date, a time, both or the age. |
| Detail | `date_style`, `time_style` | `DateStyle`, `TimeStyle` | `dateStyle`, `timeStyle` | Set the length of the date and the time. |
| Hover | `date_tooltip`, `date_time_tooltip`, `time_tooltip`, `since_tooltip` | `DateTooltip`, `DateTimeTooltip`, `TimeTooltip`, `SinceTooltip` | `dateTooltip` | Show another format on hover and focus. |
| Time zone | `timezone` | `Timezone` | `timezone` | Show a timestamp in one place's time. |
| Phone numbers | `phone` | `Phone` | `phone` | Group a phone number and link it to a call. |
| Codes | `country_name`, `currency_name`, `language_name`, `time_zone_name` | `CountryName`, `CurrencyName`, `LanguageName`, `TimeZoneName` | `countryName`, `currencyName`, `languageName`, `timeZoneName` | Show the name of a code. |
| Length | `limit`, `words`, `line_clamp`, `without_wrap` | `Limit`, `Words`, `LineClamp`, `WithoutWrap` | `limit`, `words`, `lineClamp`, `withoutWrap` | Limit characters, words or lines. |
| Text style | `size`, `weight`, `font_family` | `Size`, `Weight`, `FontFamily` | `size`, `weight`, `fontFamily` | Change the size, weight or font. |
| Copy | `copyable` | `Copyable` | `copyable` | Add a copy button. |
| Lists | `list`, `bulleted`, `separator` | `List`, `Bulleted`, `Separator` | `list`, `bulleted`, `separator` | Give each item a line, add bullets or split a string. |
| Long lists | `limit_list`, `expandable_limited_list` | `LimitList`, `ExpandableLimitedList` | `limitList`, `expandableLimitedList` | Count the other items or let users reveal them. |
| Formatted text | `markdown`, `html` | `Markdown`, `HTML` | `markdown`, `html` | Show Markdown or HTML. |
| Images in HTML | `file_attachments_disk`, `file_attachments_visibility` | `FileAttachmentsDisk`, `FileAttachmentsVisibility` | `fileAttachmentsDisk`, `fileAttachmentsVisibility` | Choose the disk and public or signed URLs. |
| Blocks in HTML | `custom_block` | `CustomBlock` | `customBlocks` | Show a rich editor's custom blocks. |
| Translation | `translatable` | `Translatable` | `translatable` | Follow the content language. |
| Related field | `TextEntry::relationship` | `NewTextEntry`, `NewRelationshipTextEntry` | `TextEntry::relationship` | Read a field from related records. |
| Related card | `peek`, `peek_with` | `Peek`, `PeekFunc` | `peek`, `peekUsing` | Show more of the related record in a card. |
| Summary | `TextEntry::count`, `sum`, `avg`, `max`, `min`, `exists` | `NewCountTextEntry`, `NewSumTextEntry`, `NewAvgTextEntry`, `NewMaxTextEntry`, `NewMinTextEntry`, `NewExistsTextEntry` | `TextEntry::count`, `sum`, `avg`, `max`, `min`, `exists` | Count, add up, average or check related records, or show their largest or smallest value. |
| Calculation | `TextEntry::computed` | `NewComputedTextEntry` | `TextEntry::computed` | Work out a value from the record. |
| Loading | `TextEntry::loaded`, `TextEntry::related` | `NewLoadedTextEntry`, `NewRelatedTextEntry` | `TextEntry::loaded` | Load a value by key or from a plugin's table. |
