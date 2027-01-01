---
title: Languages & Time Zones
description: Translate the panel, let users choose their language, and show dates and numbers the way they expect.
---

## Introduction

By default, a panel speaks :rust[English]:go[English]:php[your application's language]. You may choose another language using the :rust[`locale`]:go[`Locale`]:php[`locale`] method. Vietnamese is included as well, so you only have to name it:

::include[../../rust/examples/shop/docs/panels/src/languages.rs#panels/languages/vietnamese]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/languages/options/panel.go#panels/languages/vietnamese]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Languages/Snippets.php#panels/languages/vietnamese]{meta='title="app/Providers/AdminPanelProvider.php"'}

For any other language, you [add the translations](#translations) with a command. [Some languages](#community-languages) come filled in by the community. Each person on your team may also have a language, a time zone and a number format of their own.

Translating the panel is different from translating your records. If your store describes its products in several languages, read about [translatable fields](../forms/translatable-fields.md).

## Translating the panel [#translations]

To translate the panel into another language, run the [`halogen:lang`](../reference/commands.md#halogenlang) command with the code of the language, such as `es` or `pt_BR`:

:::rust
```sh
laravel halogen:lang es
```
:::

:::go
```sh
laravel halogen:lang es
```
:::

:::php
```sh
php artisan halogen:lang es
```
:::

It adds all of Halogen's messages to a file in your `lang` directory. The key is the English text, as in every language file of Laravel. Spanish comes filled in, because the community has translated it. In a language that nobody has translated, each message is empty:

:::rust
```json {title="lang/es.json"}
{
    ":count records": {
        "one": "1 registro",
        "many": ":count de registros",
        "other": ":count registros"
    },
    "Cancel": "Cancelar",
    "Save": "Guardar"
}
```
:::

:::go
```json {title="lang/es.json"}
{
    ":count records": {
        "one": "1 registro",
        "many": ":count de registros",
        "other": ":count registros"
    },
    "Cancel": "Cancelar",
    "Save": "Guardar"
}
```
:::

:::php
```json {title="lang/es.json"}
{
    "1 record": "1 registro",
    ":count records": ":count registros",
    "Cancel": "Cancelar",
    "Save": "Guardar"
}
```
:::

Fill in the empty messages, by hand or with a coding agent. Leave words that start with a colon, such as `:count`, as they are, because Halogen replaces them with a value. Then name the language with :rust[`locale`]:go[`Locale`]:php[`locale`], as you do for Vietnamese.

The file is yours. The command never changes a translation that it finds there, so you may run it again after an upgrade to add the messages that Halogen gained.

### Languages from the community [#community-languages]

Some languages have a translation that the community keeps. The command fills in its words, for the panel and for the official plugins that your application uses:

| Language | Code | Reviewed by |
|---|---|---|
| Brazilian Portuguese | `pt_BR` | Nobody |
| French | `fr` | Nobody |
| German | `de` | Nobody |
| Japanese | `ja` | Nobody |
| Spanish | `es` | Nobody |

Halogen's own languages are English and Vietnamese. Read a language that nobody has reviewed with care before your team uses it: a word may be wrong or sound odd in its place. A message that the translation lacks stays empty, and reads in English until you fill it in. For a language of one country, such as `es_MX`, you get the words of `es`.

:::rust
Run the command on the machine that builds your application. The words are in Halogen's source code, and your binary leaves them out.
:::

:::go
Run the command on the machine that builds your application. The words are in Halogen's source code, which the `go` command finds, and your binary leaves them out.
:::

### Correcting a word [#correct-a-word]

If a word is wrong, change it in your own file first. To correct it for everyone, open the language in [the `lang` directory](https://github.com/halogenhq/halogen/tree/main/lang) of Halogen's repository, edit the line on GitHub and propose the change as a pull request. Say where in the panel you saw it. A check makes sure that every placeholder and every plural form is still there.

If you read the language well and have been through the whole file, add your GitHub name to `reviewers.json` beside it, and to the table above. To bring a language that isn't in the list, send a file in the same form.

### Translating by key [#translations-by-key]

You may also pass messages to the panel itself, using the :rust[`translations`]:go[`Translations`]:php[`translations`] method. :rust[It takes the language and the messages as JSON:]:go[It takes the language and the messages as JSON:]:php[It takes the language and the path of a JSON file:]

::include[../../rust/examples/shop/docs/panels/src/languages.rs#panels/languages/1]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/languages/spanish/panel.go#panels/languages/1]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Languages/Snippets.php#panels/languages/1]{meta='title="app/Providers/AdminPanelProvider.php"'}

:::php
The file holds each message by its key:

```json {title="resources/messages/es.json"}
{
    "resources.created": "Creado",
    "auth.throttled.one": "Reinténtalo en :count segundo.",
    "auth.throttled.other": "Reinténtalo en :count segundos."
}
```
:::

Here each message has a key of its own, so two messages with the same English text may have different translations. The [list of messages](../shared/catalog-and-icons.md) shows all keys with their English text. If your file in `lang` has the message too, the one you pass to :rust[`translations`]:go[`Translations`]:php[`translations`] is used.

A message that contains a number has one form for each case of the language. English has `one` and `other`. Other languages may have more, or `other` alone.

:::php
The file in `lang` has the `one` and the `other` of a message, as English does. If your language has more cases, such as the `few` and `many` of Russian, write those in the file that you pass to `translations`.
:::

A coding agent can fill this file for you. Ask it to translate each key, and to keep the words that start with a colon as they are. Then let someone who speaks the language read the panel.

If a message is missing, the user sees it in English. If a key doesn't exist, :rust[the application doesn't start]:go[the application doesn't start]:php[the panel's test fails], so you notice a typing mistake.

If a language of the panel has no messages at all, the whole panel is in English. The [`halogen:doctor`](../production/health-checks.md#settings) command tells you. It also names each translation that lost a word such as `:count`.

### Languages written from right to left

For a language such as Arabic, set `layout.direction` to `rtl`. The whole panel then turns around, with the sidebar on the right. A color, a time, a code or a name in English still reads from left to right:

::include[../../rust/examples/shop/docs/panels/src/languages.rs#panels/languages/3]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/languages/arabic/panel.go#panels/languages/3]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Languages/Snippets.php#panels/languages/3]{meta='title="app/Providers/AdminPanelProvider.php"'}

:::php
The file has that one message:

```json {title="resources/messages/ar.json"}
{
    "layout.direction": "rtl"
}
```
:::

### Changing single messages [#reword-english-messages]

You may use the same method to change the wording of a language that the panel has already. Only list the messages you want to change:

::include[../../rust/examples/shop/docs/panels/src/languages.rs#panels/languages/4]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/languages/english/panel.go#panels/languages/4]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Languages/Snippets.php#panels/languages/4]{meta='title="app/Providers/AdminPanelProvider.php"'}

:::php
Here, one message has other words:

```json {title="resources/messages/en.json"}
{
    "resources.created": "Saved to the shop."
}
```
:::

### Naming your columns [#name-your-columns]

Halogen names a field after its column, such as **Stock** for `stock`. To translate these names, use the key `validation.attributes` followed by the column:

::include[../../rust/examples/shop/docs/panels/src/languages.rs#panels/languages/12]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/languages/columns/panel.go#panels/languages/12]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Languages/Snippets.php#panels/languages/12]{meta='title="app/Providers/AdminPanelProvider.php"'}

:::php
Write the names in the same file:

```json {title="resources/messages/es.json"}
{
    "validation.attributes.name": "nombre",
    "validation.attributes.price": "precio",
    "validation.attributes.stock": "existencias"
}
```
:::

The name then appears everywhere: on fields, in tables and filters, and in validation messages.

## Letting users choose their language [#choosing]

If your team speaks more than one language, list them using :rust[`locales`]:go[`Locales`]:php[`locales`]. The user menu then offers them in this order:

::include[../../rust/examples/shop/docs/panels/src/languages.rs#panels/languages/7]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/languages/choice/panel.go#panels/languages/7]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Languages/Snippets.php#panels/languages/7]{meta='title="app/Providers/AdminPanelProvider.php"'}

The choice appears when you list at least two. The panel's own language must be one of them. A user may switch at any time without losing what they typed.

By default, the browser remembers the choice in a cookie. If it should follow the user to another computer, save it in :rust[`on_locale_changed`]:go[`OnLocaleChanged`]:php[`onLocaleChanged`], as this example does.

### Deciding the language yourself

You may decide the language of each request using the :rust[`locale_with`]:go[`LocaleFunc`]:php[`localeUsing`] method. :rust[It receives the request and the user, who may be missing on the login page.]:go[It receives the request and the user, who may be missing on the login page.]:php[It receives the request, whose user may be missing on the login page.] In this example, a user's saved language comes first, and the language of their browser second:

::include[../../rust/examples/shop/docs/panels/src/languages.rs#panels/languages/6]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/languages/request/panel.go#panels/languages/6]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Languages/Snippets.php#panels/languages/6]{meta='title="app/Providers/AdminPanelProvider.php"'}

Halogen looks for the language you return. If the panel doesn't have `vi-VN`, it tries `vi`, and then the panel's own language. In your own code, read the language of the request from :rust[`halogen::i18n::locale()`]:go[`i18n.Locale(ctx)`]:php[`app()->getLocale()`].

Your function replaces the cookie. If the menu's choice should still count, read it with :rust[`chosen_locale`]:go[`i18n.ChosenLocale`]:php[`ChosenLocale::of`], as the first example does.

### Writing to a user in their language [#notifications]

A notification often goes to someone other than the person who caused it. You may write it in the language of the person who reads it:rust[ using `preferred_locale_with`]:go[ using `PreferredLocaleFunc`]:php[. Implement Laravel's `HasLocalePreference` on your user model]:

::include[../../rust/examples/shop/docs/panels/src/languages.rs#panels/languages/preferred-locale]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/languages/options/panel.go#panels/languages/preferred-locale]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Languages/User.php#panels/languages/preferred-locale]{meta='title="app/Models/User.php"'}

Halogen's own emails follow it too, such as a sign-in code, a password reset or a mention. If a user has no language, a mention or a reply is in the language of the panel. Everything else is in the language of the request that sent it.

:::rust
If you implement `Receives<Database>` for your user model yourself, you may give it a `preferred_locale` method instead. For an email, you may also set the language on its `Address` using `with_locale`.
:::

:::go
If your user model has a `PreferredLocale` method, as Laravel reads it for a mail, you may leave the option out.
:::

The texts of these emails are in the [list of messages](../shared/catalog-and-icons.md) under `mail`, so you may [change or translate them](#translations) like any other.

The emails for a password reset and for verifying an address are Laravel's own. Write their English text and your translation in your file in the `lang` directory.

## Translating your own texts

Your panel also has texts that you wrote, such as the label of a column. Write them in English, as in the rest of your panel:

::include[../../rust/examples/shop/docs/panels/src/languages.rs#panels/languages/9]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/panels/languages/texts/products.go#panels/languages/9]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/app/Languages/ProductResource.php#panels/languages/9]{meta='title="app/Admin/ProductResource.php"'}

Put their translations in Laravel's own language files, one JSON file for each language in the `lang` directory. The key is the English text:

:::rust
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
:::

:::go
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
:::

:::php
```json {title="lang/es.json"}
{
    "In stock": "En existencias",
    "SKU :code": "Referencia :code",
    ":count unit left|:count units left": "Queda :count unidad|Quedan :count unidades"
}
```
:::

That's all. Halogen looks up every label, heading, description and button that you give it, and shows the translation to a user who reads the panel in Spanish. A text without a translation appears in English.

A file in `lang` doesn't add a language to the panel by itself. The panel speaks the languages that you name with :rust[`locale`, `locales` or `translations`]:go[`Locale`, `Locales` or `Translations`]:php[`locale`, `locales` or `translations`].

:::rust
Laravel finds the `lang` directory at the root of your application.
:::

:::php
Laravel finds the `lang` directory at the root of your application. Run `php artisan lang:publish` if you don't have one.
:::

:::go
Pass the files to your application as `Translations` in `laravel.Options`, as [Laravel's guide](https://laravel.com/go/docs/0.x/localization) shows.
:::

You may translate the name of a model in the same way. Halogen makes "Products" out of "Product", and each of them has a translation of its own in the file.

### Finding what is missing

The [`halogen:doctor`](../reference/commands.md#halogendoctor) command lists every text that a language of your panel leaves in English. Run it before you deploy, and add what it finds to the file.

### Filling in a value

A text may contain a value or a number. :rust[You give them together with the text, using `Label::with` and `Label::count`. For a number, write the singular and the plural:]:go[You give them together with the text, using `LabelWith` and `LabelCount`. For a number, write the singular and the plural:]:php[Pass the text to a label with Laravel's `__` and `trans_choice` functions. For a number, write the singular and the plural:]

::include[../../rust/examples/shop/docs/panels/src/languages.rs#panels/languages/label-with]{meta='title="src/admin/texts.rs"'}

::include[../../go/examples/shop/docs/panels/languages/texts/labels.go#panels/languages/label-with]{meta='title="admin/texts.go"'}

::include[../../php/examples/shop/docs/app/Languages/Texts.php#panels/languages/label-with]{meta='title="app/Admin/ProductResource.php"'}

:rust[In the file, the plural is the key, and its value has one form for each case of the language.]:go[In the file, the plural is the key, and its value has one form for each case of the language.]:php[In the file, the whole text is the key, and its value separates the forms of the language with `|`.]

### Reading a text in your code

The labels above are translated when the page is shown. If you need the text itself, such as for a notification or a file, use Laravel's :rust[`lang::get!` and `lang::choice!`]:go[`lang.Get` and `lang.Choice`]:php[`__` and `trans_choice`]:

::include[../../rust/examples/shop/docs/panels/src/languages.rs#panels/languages/10]{meta='title="src/admin/widgets/low_stock.rs"'}

::include[../../go/examples/shop/docs/panels/languages/texts/low_stock.go#panels/languages/10]{meta='title="admin/widgets/low_stock.go"'}

::include[../../php/examples/shop/docs/app/Languages/Texts.php#panels/languages/10]{meta='title="app/Admin/Widgets/LowStock.php"'}

Within a panel, Laravel uses the panel's language too. :rust[This also applies to a mail that you send from an action, and to a job that you dispatch from one.]:go[This also applies to a mail that you send from an action, and to a job that you dispatch from one.]:php[This also applies to a mail that you send from an action. A queued job runs in your application's language, so give it the language if it writes a text.]

### Changing the texts of a plugin [#translate-a-plugins-catalog]

A plugin brings language files of its own, which often cover only a few languages. To add a language or change its wording, write the English text and your translation in your own file. Your file always comes first:

```json {title="lang/vi.json"}
{
    "Reorder at": "Nhập thêm khi còn"
}
```

## Naming the languages of your content

Your records may be in other languages than the panel. If you use [translatable fields](../forms/translatable-fields.md), name the languages that your team writes in using :rust[`content_locale`]:go[`ContentLocale`]:php[`contentLocale`]:

::include[../../rust/examples/shop/src/admin/mod.rs#forms/translatable-fields/panel]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/admin/panel.go#forms/translatable-fields/panel]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/app/Providers/AdminPanelProvider.php#forms/translatable-fields/panel]{meta='title="app/Providers/AdminPanelProvider.php"'}

The first one is the main language. A :rust[`translation_driver`]:go[`TranslationDriver`]:php[`translationDriver`] decides where the translations are stored, and the page about translatable fields explains how to write one.

## Setting the time zone [#time-zones]

Your database should store times in UTC. By default, Halogen shows them in :rust[UTC]:go[UTC]:php[the `timezone` of `config/app.php`]. You may set another zone for the whole panel using :rust[`timezone`]:go[`Timezone`]:php[`timezone`]. Write its IANA name, such as `Europe/Madrid`:

::include[../../rust/examples/shop/docs/panels/src/languages.rs#panels/languages/time-zones-1]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/languages/time-zones/admin/panel.go#panels/languages/time-zones-1]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Languages/Snippets.php#panels/languages/time-zones-1]{meta='title="app/Providers/AdminPanelProvider.php"'}

Tables, forms, filters, exports and the days of your charts then use this zone. What you store doesn't change. A date without a time, such as a birthday, isn't converted.

If your team works from several places, you may use the zone of each user with :rust[`timezone_with`]:go[`TimezoneFunc`]:php[`timezoneUsing`]:

::include[../../rust/examples/shop/docs/panels/src/languages.rs#panels/languages/time-zones-2]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/languages/time-zones/preference/panel.go#panels/languages/time-zones-2]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Languages/Snippets.php#panels/languages/time-zones-2]{meta='title="app/Providers/AdminPanelProvider.php"'}

A user without a zone, or with a name that doesn't exist, gets the panel's. If the panel's own zone doesn't exist, :rust[the application doesn't start]:go[the application doesn't start]:php[Halogen throws an exception].

### Using one zone for a field

Sometimes everyone should read the same time, wherever they are. For example, an order is placed at the time of the store. You may set the zone on the column:

::include[../../rust/examples/shop/docs/panels/src/languages.rs#panels/languages/time-zones-4]{meta='title="src/admin/resources/orders.rs" preview="A table of orders with a Placed at column, whose dates and times are those of New York."'}

::include[../../go/examples/shop/docs/panels/languages/time-zones/column/orders.go#panels/languages/time-zones-4]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/tables/languages.php#panels/languages/time-zones-4]{meta='title="app/Admin/OrderResource.php"'}

Do the same on the field, so that the form and the table agree:

::include[../../rust/examples/shop/docs/panels/src/languages.rs#panels/languages/time-zones-3]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/panels/languages/time-zones/picker/orders.go#panels/languages/time-zones-3]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/languages.php#panels/languages/time-zones-3]{meta='title="app/Admin/OrderResource.php"'}

### Reading the zone in your code

Your own code may need the zone too, such as to say on which day an order was placed. You get the zone of the current request from :rust[`halogen::i18n::timezone()`]:go[`i18n.Timezone(ctx)`]:php[`Timezone::current()`]:

::include[../../rust/examples/shop/docs/panels/src/languages.rs#panels/languages/time-zones-5]{meta='title="src/admin/widgets/orders_by_day.rs"'}

::include[../../go/examples/shop/docs/panels/languages/time-zones/widgets/orders_by_day.go#panels/languages/time-zones-5]{meta='title="widgets/orders_by_day.go"'}

::include[../../php/examples/shop/docs/app/Languages/Texts.php#panels/languages/time-zones-5]{meta='title="app/Admin/Widgets/OrdersByDay.php"'}

## Setting the number format [#write-numbers-in-the-readers-locale]

By default, numbers, prices and dates follow the language of the panel. English writes `1,234.50`, and Spanish writes `1.234,50`.

If your team reads the panel in English but writes numbers as in Spain, you may choose the format on its own using :rust[`formatting_locale`]:go[`FormattingLocale`]:php[`formattingLocale`]. It takes a language tag with a hyphen, such as `es-ES`:

::include[../../rust/examples/shop/docs/panels/src/languages.rs#panels/languages/time-zones-6]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/languages/time-zones/formatting/panel.go#panels/languages/time-zones-6]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Languages/Snippets.php#panels/languages/time-zones-6]{meta='title="app/Providers/AdminPanelProvider.php"'}

If your team is spread over several countries, you may choose a format for each request with :rust[`formatting_locale_with`]:go[`FormattingLocaleFunc`]:php[`formattingLocaleUsing`]. In this example, it follows the user's browser:

::include[../../rust/examples/shop/docs/panels/src/languages.rs#panels/languages/browser-format]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/languages/time-zones/formatting/panel.go#panels/languages/browser-format]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Languages/Snippets.php#panels/languages/browser-format]{meta='title="app/Providers/AdminPanelProvider.php"'}

If your function returns nothing, or something that isn't a language tag, Halogen uses the format of the panel, and then the language of the page. In your own code, read it from :rust[`halogen::i18n::formatting_locale()`]:go[`i18n.FormattingLocale(ctx)`]:php[`FormattingLocale::current()`].

The format never changes the currency. An order in dollars stays in dollars, because the field names its currency:

::include[../../rust/examples/shop/docs/panels/src/languages.rs#panels/languages/time-zones-7]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/panels/languages/time-zones/money/orders.go#panels/languages/time-zones-7]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/languages.php#panels/languages/time-zones-7]{meta='title="app/Admin/OrderResource.php"'}

## Available methods

These methods belong to the panel:

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Language | `locale`, `locale_with` | `Locale`, `LocaleFunc` | `locale`, `localeUsing` | Set the panel's language, or decide for each request. |
| Messages | `translations` | `Translations` | `translations` | Add a language or change its messages. |
| Choice | `locales`, `on_locale_changed` | `Locales`, `OnLocaleChanged` | `locales`, `onLocaleChanged` | Offer languages in the user menu and save the choice. |
| Notifications and emails | `preferred_locale_with` | `PreferredLocaleFunc` | `preferredLocale` on the user | Choose the language of the person who receives one. |
| Content | `content_locale`, `translation_driver` | `ContentLocale`, `TranslationDriver` | `contentLocale`, `translationDriver` | Name the languages of your records and where they are stored. |
| Time zone | `timezone`, `timezone_with` | `Timezone`, `TimezoneFunc` | `timezone`, `timezoneUsing` | Set the zone for everyone or for each user. |
| Number format | `formatting_locale`, `formatting_locale_with` | `FormattingLocale`, `FormattingLocaleFunc` | `formattingLocale`, `formattingLocaleUsing` | Set the format for everyone or for each user. |

These are for your own code:

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Labels | `Label::with`, `Label::count` | `LabelWith`, `LabelCount` | `__`, `trans_choice` | Give Halogen a text with a value or a number. |
| Texts | `lang::get!`, `lang::choice!` | `lang.Get`, `lang.Choice` | `__`, `trans_choice` | Translate a text at once. |
| Current values | `locale`, `timezone`, `formatting_locale`, `chosen_locale` | `Locale`, `Timezone`, `FormattingLocale`, `ChosenLocale` | `app()->getLocale()`, `Timezone::current`, `FormattingLocale::current`, `ChosenLocale::of` | Read what applies to the request. |
