---
title: Languages & Time Zones
description: Translate the panel, let users choose their language, and show dates and numbers the way they expect.
type: how-to
related:
  - forms/translatable-fields
  - panels/navigation
  - panels/notifications
  - shared/catalog-and-icons
filament: Panel
api:
  rust: halogen::i18n
  go: halogenhq.dev/halogen/i18n
---

## Introduction

A panel speaks English unless you choose another language using the :rust[`locale`]:go[`Locale`] method. Vietnamese is included as well, so you only have to name it:

::include[../../rust/examples/shop/docs/panels/src/languages.rs#panels/languages/vietnamese]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/languages/options/panel.go#panels/languages/vietnamese]{meta='title="admin/panel.go"'}

For any other language, you [supply the translations](#translations). Each person on your team may also have a language, a time zone and a number format of their own. This page explains how to set each of them.

Translating the panel is different from translating your records. If your store describes its products in several languages, read about [translatable fields](../forms/translatable-fields.md).

## Translating the panel [#translations]

You may add a language using the :rust[`translations`]:go[`Translations`] method. It takes the language and the messages as JSON:

::include[../../rust/examples/shop/docs/panels/src/languages.rs#panels/languages/1]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/languages/spanish/panel.go#panels/languages/1]{meta='title="admin/panel.go"'}

Each message has a key. The [list of messages](../shared/catalog-and-icons.md) shows all keys with their English text. Words that start with a colon, such as `:count`, stay as they are, because Halogen replaces them with a value.

A message that contains a number has one form for each case of the language. English and Spanish have `one` and `other`. Other languages may have more.

If you'd rather translate the whole panel in one file, use the [`halogen:lang`](../reference/commands.md#halogenlang) command. It adds all of Halogen's messages to a file in your `lang` directory, with an empty translation for each:

```sh
laravel halogen:lang es
```

There the key is the English text, as in every language file of Laravel. Messages that you translated already stay as they are. What you pass to :rust[`translations`]:go[`Translations`] comes first when both have a message.

If a message is missing, the user sees it in English. If a key doesn't exist, the application doesn't start, so a typing mistake never goes unnoticed.

:::rust
The application also doesn't start if a language of the panel has no messages at all.
:::

:::go
If a language of the panel has no messages at all, `halogen:doctor` tells you.
:::

### Languages written from right to left

For a language such as Arabic, set `layout.direction` to `rtl`. The whole panel then turns around, with the sidebar on the right:

::include[../../rust/examples/shop/docs/panels/src/languages.rs#panels/languages/3]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/languages/arabic/panel.go#panels/languages/3]{meta='title="admin/panel.go"'}

### Changing single messages [#reword-english-messages]

You may use the same method to change the wording of a language that the panel has already. Only list the messages you want to change:

::include[../../rust/examples/shop/docs/panels/src/languages.rs#panels/languages/4]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/languages/english/panel.go#panels/languages/4]{meta='title="admin/panel.go"'}

### Naming your columns [#name-your-columns]

Halogen names a field after its column, such as **Stock** for `stock`. To translate these names, use the key `validation.attributes` followed by the column:

::include[../../rust/examples/shop/docs/panels/src/languages.rs#panels/languages/12]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/languages/columns/panel.go#panels/languages/12]{meta='title="admin/panel.go"'}

The name then appears everywhere: on fields, in tables and filters, and in validation messages.

## Letting users choose their language [#choosing]

If your team speaks more than one language, list them using :rust[`locales`]:go[`Locales`]. The user menu then offers them in this order:

::include[../../rust/examples/shop/docs/panels/src/languages.rs#panels/languages/7]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/languages/choice/panel.go#panels/languages/7]{meta='title="admin/panel.go"'}

The choice appears when you list at least two. The panel's own language must be one of them. A user may switch at any time without losing what they typed.

The browser remembers the choice in a cookie. To keep it with the user instead, so that it follows them to another computer, save it in :rust[`on_locale_changed`]:go[`OnLocaleChanged`] as this example does.

### Deciding the language yourself

The :rust[`locale_with`]:go[`LocaleFunc`] method decides the language of each request. It receives the request and the user, who may be missing on the login page. In this example, a user's saved language comes first, and the language of their browser second:

::include[../../rust/examples/shop/docs/panels/src/languages.rs#panels/languages/6]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/languages/request/panel.go#panels/languages/6]{meta='title="admin/panel.go"'}

Halogen looks for the language you return. If the panel doesn't have `vi-VN`, it tries `vi`, and then the panel's own language. In your own code, read the language of the request from :rust[`halogen::i18n::locale()`]:go[`i18n.Locale(ctx)`].

Your function replaces the cookie. If the menu's choice should still count, read it with :rust[`chosen_locale`]:go[`i18n.ChosenLocale`], as the first example does.

### Writing to a user in their language [#notifications]

A notification often goes to someone other than the person who caused it. You may write it in the language of the person who reads it using :rust[`preferred_locale_with`]:go[`PreferredLocaleFunc`]:

::include[../../rust/examples/shop/docs/panels/src/languages.rs#panels/languages/preferred-locale]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/languages/options/panel.go#panels/languages/preferred-locale]{meta='title="admin/panel.go"'}

Halogen's own emails follow it too, such as a sign-in code, a password reset or a mention. If a user has no language, a mention or a reply is in the language of the panel. Everything else is in the language of the request that sent it.

:::rust
If you implement `Receives<Database>` for your user model yourself, you may give it a `preferred_locale` method instead. For an email, you may also set the language on its `Address` using `with_locale`.
:::

:::go
If your user model has a `PreferredLocale` method, as Laravel reads it for a mail, you may leave the option out.
:::

The texts of these emails are in the [list of messages](../shared/catalog-and-icons.md) under `mail`, so you may [change or translate them](#translations) like any other. The emails for a password reset and for verifying an address are Laravel's own. Write their English text and your translation in your file in the `lang` directory.

## Translating your own texts

Your panel also has texts that you wrote, such as the label of a column. Write them in English, as in the rest of your panel:

::include[../../rust/examples/shop/docs/panels/src/languages.rs#panels/languages/9]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/panels/languages/texts/products.go#panels/languages/9]{meta='title="admin/products.go"'}

Their translations live in Laravel's own language files, one JSON file for each language in the `lang` directory. The key is the English text:

```json {title="lang/es.json"}
{
    "In stock": "En existencias",
    "SKU :code": "Referencia :code",
    ":count units left": {
        "one": "Queda :count unidad",
        "other": "Quedan :count unidades"
    }
}
```

That's all. Halogen looks up every label, heading, description and button that you give it, and shows the translation to a user who reads the panel in Spanish. A text without a translation appears in English.

The panel speaks the languages that you name with :rust[`locale`, `locales` or `translations`]:go[`Locale`, `Locales` or `Translations`]. A file in `lang` doesn't add a language to the panel by itself.

:::rust
Laravel finds the `lang` directory at the root of your application.
:::

:::go
Pass the files to your application as `Translations` in `laravel.Options`, as [Laravel's guide](https://laravel.com/go/docs/0.x/localization) shows.
:::

The name of a model works the same way. Halogen makes "Products" out of "Product", and each of them has a translation of its own in the file.

### Finding what is missing

The [`halogen:doctor`](../reference/commands.md#halogendoctor) command lists every text that a language of your panel leaves in English. Run it before you deploy, and add what it finds to the file.

### Filling in a value

A text may contain a value or a number. You give them together with the text, using :rust[`Label::with`]:go[`LabelWith`] and :rust[`Label::count`]:go[`LabelCount`]. For a number, write the singular and the plural:

::include[../../rust/examples/shop/docs/panels/src/languages.rs#panels/languages/label-with]{meta='title="src/admin/texts.rs"'}

::include[../../go/examples/shop/docs/panels/languages/texts/labels.go#panels/languages/label-with]{meta='title="admin/texts.go"'}

In the file, the plural is the key, and its value has one form for each case of the language.

### Reading a text in your code

The labels above are translated when the page is shown. If you need the text itself, such as for a notification or a file, use Laravel's :rust[`lang::get!` and `lang::choice!`]:go[`lang.Get` and `lang.Choice`]:

::include[../../rust/examples/shop/docs/panels/src/languages.rs#panels/languages/10]{meta='title="src/admin/widgets/low_stock.rs"'}

::include[../../go/examples/shop/docs/panels/languages/texts/low_stock.go#panels/languages/10]{meta='title="admin/widgets/low_stock.go"'}

Within a panel, Laravel uses the panel's language too. This also applies to a mail that you send from an action, and to a job that you dispatch from one.

### Changing the texts of a plugin [#translate-a-plugins-catalog]

A plugin brings language files of its own, which often cover only a few languages. To add a language or change its wording, write the English text and your translation in your own file. Your file always comes first:

```json {title="lang/vi.json"}
{
    "Reorder at": "Nhập thêm khi còn"
}
```

## Naming the languages of your content

Your records may be in other languages than the panel. If you use [translatable fields](../forms/translatable-fields.md), name the languages that your team writes in using :rust[`content_locale`]:go[`ContentLocale`]:

::include[../../rust/examples/shop/src/admin/mod.rs#forms/translatable-fields/panel]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/admin/panel.go#forms/translatable-fields/panel]{meta='title="admin/panel.go"'}

The first one is the main language. A :rust[`translation_driver`]:go[`TranslationDriver`] decides where the translations are stored, and the page about translatable fields explains how to write one.

## Setting the time zone [#time-zones]

Your database should store times in UTC, and Halogen shows them in UTC unless you choose a zone. You may set one for the whole panel using :rust[`timezone`]:go[`Timezone`]. Write its IANA name, such as `Europe/Madrid`:

::include[../../rust/examples/shop/docs/panels/src/languages.rs#panels/languages/time-zones-1]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/languages/time-zones/admin/panel.go#panels/languages/time-zones-1]{meta='title="admin/panel.go"'}

Tables, forms, filters and exports then use this zone. What you store doesn't change. A date without a time, such as a birthday, isn't converted.

If your team works from several places, you may use the zone of each user with :rust[`timezone_with`]:go[`TimezoneFunc`]:

::include[../../rust/examples/shop/docs/panels/src/languages.rs#panels/languages/time-zones-2]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/languages/time-zones/preference/panel.go#panels/languages/time-zones-2]{meta='title="admin/panel.go"'}

A user without a zone, or with a name that doesn't exist, gets the panel's. If the panel's own zone doesn't exist, the application doesn't start.

### Using one zone for a field

Sometimes everyone should read the same time, wherever they are. For example, an order is placed at the time of the store. You may set the zone on the column:

::include[../../rust/examples/shop/docs/panels/src/languages.rs#panels/languages/time-zones-4]{meta='title="src/admin/resources/orders.rs" preview="A table of orders with a Placed at column, whose dates and times are those of New York."'}

::include[../../go/examples/shop/docs/panels/languages/time-zones/column/orders.go#panels/languages/time-zones-4]{meta='title="admin/orders.go"'}

Do the same on the field, so that the form and the table agree:

::include[../../rust/examples/shop/docs/panels/src/languages.rs#panels/languages/time-zones-3]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/panels/languages/time-zones/picker/orders.go#panels/languages/time-zones-3]{meta='title="admin/orders.go"'}

### Reading the zone in your code

Your own code may need the zone too, such as to say on which day an order was placed. You get the zone of the current request from :rust[`halogen::i18n::timezone()`]:go[`i18n.Timezone(ctx)`]:

::include[../../rust/examples/shop/docs/panels/src/languages.rs#panels/languages/time-zones-5]{meta='title="src/admin/widgets/orders_by_day.rs"'}

::include[../../go/examples/shop/docs/panels/languages/time-zones/widgets/orders_by_day.go#panels/languages/time-zones-5]{meta='title="widgets/orders_by_day.go"'}

## Setting the number format [#write-numbers-in-the-readers-locale]

Numbers, prices and dates follow the language of the panel. English writes `1,234.50`, and Spanish writes `1.234,50`. If your team reads the panel in English but writes numbers as in Spain, you may choose the format on its own using :rust[`formatting_locale`]:go[`FormattingLocale`]. It takes a language tag with a hyphen, such as `es-ES`:

::include[../../rust/examples/shop/docs/panels/src/languages.rs#panels/languages/time-zones-6]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/languages/time-zones/formatting/panel.go#panels/languages/time-zones-6]{meta='title="admin/panel.go"'}

If your team is spread over several countries, you may choose a format for each request with :rust[`formatting_locale_with`]:go[`FormattingLocaleFunc`]. In this example, it follows the user's browser:

::include[../../rust/examples/shop/docs/panels/src/languages.rs#panels/languages/browser-format]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/languages/time-zones/formatting/panel.go#panels/languages/browser-format]{meta='title="admin/panel.go"'}

If your function returns nothing, or something that isn't a language tag, Halogen uses the format of the panel, and then the language of the page. In your own code, read it from :rust[`halogen::i18n::formatting_locale()`]:go[`i18n.FormattingLocale(ctx)`].

The format never changes the currency. An order in dollars stays in dollars, because the field names its currency:

::include[../../rust/examples/shop/docs/panels/src/languages.rs#panels/languages/time-zones-7]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/panels/languages/time-zones/money/orders.go#panels/languages/time-zones-7]{meta='title="admin/orders.go"'}

## Available methods

These methods belong to the panel:

| Option | Rust | Go | Does |
|---|---|---|---|
| Language | `locale`, `locale_with` | `Locale`, `LocaleFunc` | Set the panel's language, or decide for each request. |
| Messages | `translations` | `Translations` | Add a language or change its messages. |
| Choice | `locales`, `on_locale_changed` | `Locales`, `OnLocaleChanged` | Offer languages in the user menu and save the choice. |
| Notifications and emails | `preferred_locale_with` | `PreferredLocaleFunc` | Choose the language of the person who receives one. |
| Content | `content_locale`, `translation_driver` | `ContentLocale`, `TranslationDriver` | Name the languages of your records and where they are stored. |
| Time zone | `timezone`, `timezone_with` | `Timezone`, `TimezoneFunc` | Set the zone for everyone or for each user. |
| Number format | `formatting_locale`, `formatting_locale_with` | `FormattingLocale`, `FormattingLocaleFunc` | Set the format for everyone or for each user. |

These are for your own code:

| Option | Rust | Go | Does |
|---|---|---|---|
| Labels | `Label::with`, `Label::count` | `LabelWith`, `LabelCount` | Give Halogen a text with a value or a number. |
| Texts | `lang::get!`, `lang::choice!` | `lang.Get`, `lang.Choice` | Translate a text at once. |
| Current values | `locale`, `timezone`, `formatting_locale`, `chosen_locale` | `Locale`, `Timezone`, `FormattingLocale`, `ChosenLocale` | Read what applies to the request. |
