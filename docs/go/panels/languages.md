---
title: "Translate a panel"
description: Load translated interface messages and application labels from catalogs, offer a choice of languages and pick a locale for each request.
type: how-to
related:
  - panels/user-menu
  - panels/time-zones
  - forms/field-basics
  - panels/multiple-panels
prerequisites:
  - panels
filament: Localization
---

Serve a [panel](index.md) in Spanish while keeping English for the messages you haven't translated. Use interface translations for Halogen's messages and a typed catalog for your application's labels. The boot checks both as the application starts.

## Load an interface catalog

`Translations` takes a locale's BCP 47 tag and a flat JSON object from keys of Halogen's catalog to messages, as bytes, which an application usually embeds from a file of its own with `//go:embed`.

::include[../../../go/examples/shop/docs/panels/languages/spanish/panel.go#panels/languages/1]{meta='title="admin/panel.go"'}

The Go module embeds the English catalog from `packages/core/lang/en.json`. A key that a locale leaves out shows its English message, so you can translate the messages your staff meet first. Copy the English catalog's values to translate the full interface. Keep placeholders such as `:count` in each [plural form](../../shared/catalog.md).

Each locale's messages reach the browser as [one module](../../shared/catalog.md#the-catalogs-module) that it keeps until they change. A component of yours reads them with [`useTranslator`](../../shared/javascript-react.md#hooks), or core's `translator`.

An invalid locale tag, a value that isn't a string and a key that Halogen has no message for each fail the boot. A misspelled key produces this diagnostic:

```text
halogen: the admin panel: the es translations name messages that Halogen doesn't have: "resources.creado"
```

## Set the reading direction

The `layout.direction` message sets the panel's direction, `rtl` for right-to-left text or `ltr` for left-to-right text. This Arabic panel changes direction and leaves the remaining messages in English.

::include[../../../go/examples/shop/docs/panels/languages/arabic/panel.go#panels/languages/3]{meta='title="admin/panel.go"'}

The request's locale sets the document's `lang` and `dir` attributes. Use logical spacing and start and end alignment in your components so they follow the same direction.

## Reword English messages

Register `en` messages to replace some of Halogen's.

::include[../../../go/examples/shop/docs/panels/languages/english/panel.go#panels/languages/4]{meta='title="admin/panel.go"'}

Other English messages keep their defaults. If you select a different fixed locale, register messages for it, or the boot reports:

```text
halogen: the admin panel: the panel's locale "es" has no messages: add them with Translations("es", ...)
```

## Select the request's language

`LocaleFunc` picks each request's locale, such as from the user's stored preference or the browser's `Accept-Language` header.

::include[../../../go/examples/shop/docs/panels/languages/request/panel.go#panels/languages/6]{meta='title="admin/panel.go"'}

The function takes the `*web.Request` and the user, nil for a guest, and returns a tag or an error. An empty tag, or a locale without messages, gives the panel's own `Locale`. A regional tag takes its language's messages, as `es-MX` reads `es`.

## Offer a choice of languages

`Locales` lists the languages that the [user menu](user-menu.md) offers, in their order, each named in its own language, as **English** and **Español**. `OnLocaleChanged` saves a logged-in user's choice with their settings.

::include[../../../go/examples/shop/docs/panels/languages/choice/panel.go#panels/languages/7]{meta='title="admin/panel.go"'}

Choosing Spanish sends `PUT {panel}/locale` with `{"locale": "es"}`. The panel answers with a redirect back, which keeps the page, its scroll position and a form's unsaved input. A locale that the panel doesn't offer is invalid input on `locale`, and saves nothing. An error from `OnLocaleChanged` fails the request, and the browser keeps the choice only once it is saved.

The browser keeps `halogen_locale` for 400 days under the panel's path. A panel without `LocaleFunc` reads that cookie before its own locale. With `LocaleFunc`, you choose the order: the user's saved setting, which follows them to another browser, or the browser's, which [`i18n.ChosenLocale`](https://pkg.go.dev/halogenhq.dev/halogen/i18n#ChosenLocale) reads.

A panel with one locale, or none listed, shows no choice and has no such route. Include the panel's own locale in the list and supply messages for every listed language:

```text
halogen: the admin panel: the user menu's locale "fr" has no messages: add them with Translations("fr", ...)
halogen: the admin panel: the panel's locales ["en" "fr"] leave out its own locale "es": add it to Locales
```

## Declare application labels [#label-your-own-fields-from-a-catalog]

Give your own labels a key type of their own, and their messages a catalog of `i18n.NewCatalog`.

::include[../../../go/examples/shop/docs/panels/languages/catalog/products.go#panels/languages/9]{meta='title="admin/products.go"'}

The keys are constants of `ShopText`, so your code names a key that the compiler checks in place of a string. The catalog's name is their namespace, which never meets Halogen's keys. `Text.Label(ShopTextInStock)` returns an `i18n.Label`, which reads in the locale of each request that shows it.

Every setter whose argument the panel shows takes `i18n.Words`: a `string` or an `i18n.Label`. That covers:

- labels, headings, descriptions, placeholders, tooltips, prefixes and suffixes
- the texts of a modal, of an empty list and of a select's search
- validation messages and the names they give a field
- page and cluster titles, navigation labels and navigation groups

Helper text, hints and text slots also take Markdown, as `form.Markdown`. A constructor that names its component by its words, such as `form.NewSection("Shipping")` or `form.NewTab("Details")`, takes a `string` alone.

Halogen pluralizes and title-cases English words alone, so a model label from a catalog needs its plural, and a plural from one its navigation label.

A counted message has a form for each of the locale's [CLDR plural categories](../../shared/catalog.md), as `low_stock.one` and `low_stock.other`. `MessageCount` replaces `:count` and picks the form that the locale's rules give the count, as the renderer does, or else its `other` form, and `MessageWith` replaces the values of a message without a count:

::include[../../../go/examples/shop/docs/panels/languages/catalog/low_stock.go#panels/languages/10]{meta='title="admin/widgets/low_stock.go"'}

`LabelCount` and `LabelWith` give the same messages as an `i18n.Label`, for a setter that shows words, which reads them in the locale of each request that shows it.

## Register every used catalog

Each panel that shows these labels registers the catalog with `Catalog`, beside the Spanish interface translations.

::include[../../../go/examples/shop/docs/panels/languages/catalog/panel.go#panels/languages/11]{meta='title="admin/panel.go"'}

The boot checks every declared key in English and in each of the panel's locales, with the `other` form of a counted message, and refuses messages for keys the catalog doesn't declare, though the forms of a declared key are its own. A missing message names the catalog, the locale and the key:

```text
halogen: the admin panel: the shop catalog's es messages lack "low_stock"
```

You can translate the interface one message at a time. Supply the complete set of application labels for each language you add.

#### Translate a plugin's catalog

A plugin ships its catalog's English, and the application gives it another language in the panel that shows it, as Laravel keeps a package's translations in `lang/vendor/<package>/<locale>.json`. Embed that file, and pass it to `CatalogTranslations` with the plugin's catalog and the locale, as `CatalogTranslations(backup.Catalog, "vi", backupVi)`. A translation may also reword some of the catalog's English.

The translations come before the catalog's own messages, in its labels, its counted messages and the plugin's own `Message` calls, in the panel's requests and the jobs that they queue, and in that panel alone. The boot counts them as the catalog's for the panel's locales, and refuses JSON that isn't an object of messages, a key that the catalog doesn't declare, and a translation of a catalog that the panel doesn't register:

```text
halogen: the admin panel: the panel's vi translations of the backup catalog name keys that it doesn't declare: "backup_now"
```

## See also

- How-to: [Customize the user menu](user-menu.md)
- How-to: [Configure time zones and formatting](time-zones.md)
- Reference: [Catalog](../../shared/catalog.md)
- Explanation: [Declarations, the schema and the renderer](../concepts/schema-and-renderers.md)
- Testing: [Test pages and widgets](../testing/pages-and-widgets.md)
