---
title: "Translate a panel"
description: Load translated interface messages and application labels from catalogs, name your columns once, count messages by the locale's plural rules, offer languages and pick each request's locale.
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

Serve a [panel](index.md) in Spanish, with English for the messages that you haven't translated. Two kinds of catalog hold its words: Halogen's interface messages, which `Translations` loads with what you call your columns, and your application's labels, a catalog of `i18n.NewCatalog`. The boot checks both.

## Load an interface catalog

`Translations` takes a locale's BCP 47 tag and a flat JSON object from keys of Halogen's catalog to messages, as bytes, which an application usually embeds from a file of its own with `//go:embed`. This panel shows itself in Spanish, with a message for a created record and both forms of the login throttle's message.

::include[../../../go/examples/shop/docs/panels/languages/spanish/panel.go#panels/languages/1]{meta='title="admin/panel.go"'}

The Go module embeds the English catalog of `packages/core/lang/en.json`. A key that a locale leaves out shows its English message, so you can translate first the messages that your staff meet most. Copy the English catalog's values to translate the whole interface. Its `validation.*` keys word the validation messages of the fields and of the panel's own forms, such as the login, a saved view or a discussion's message. Their English is the framework's own, so a translation of them gives those errors in the locale too.

A message names its values as `:name`, which a translation keeps. A counted message has a form for each [CLDR plural category](../../shared/catalog.md#placeholders-and-plurals) of the locale, as `auth.throttled.one` and `auth.throttled.other`. A tag matches whatever its case, and `pt_BR` reads as `pt-BR`.

Each locale's messages reach the browser as [one module](../../shared/catalog.md#the-catalogs-module), which the browser keeps until they change. A component of yours reads them with [`useTranslator`](../../shared/javascript-react.md#hooks), or with core's `translator`.

An invalid tag, JSON that isn't an object of strings, and a key that Halogen has no message for each fail the boot. A misspelt key reads:

```text
halogen: the admin panel: the es translations name messages that Halogen doesn't have: "resources.creado"
```

## Set the reading direction

The `layout.direction` message sets the panel's direction: `rtl` for right-to-left text, or `ltr` for left-to-right text. This Arabic panel reads right to left and shows its other messages in English.

::include[../../../go/examples/shop/docs/panels/languages/arabic/panel.go#panels/languages/3]{meta='title="admin/panel.go"'}

The request's locale sets the document's `lang` and `dir` attributes. Give your components logical spacing and start and end alignment, so they follow the same direction.

## Reword English messages

Register `en` messages to replace some of Halogen's. This panel shows **Saved to the shop.** after a create.

::include[../../../go/examples/shop/docs/panels/languages/english/panel.go#panels/languages/4]{meta='title="admin/panel.go"'}

The other English messages keep their wording. A panel whose `Locale` names another language needs that language's messages, or the boot reports:

```text
halogen: the admin panel: the panel's locale "es" has no messages: add them with Translations("es", ...)
```

## Select the request's language

`LocaleFunc` picks each request's locale. This one takes the user's stored locale, or else the first language of the browser's `Accept-Language` header, up to its first comma or semicolon.

::include[../../../go/examples/shop/docs/panels/languages/request/panel.go#panels/languages/6]{meta='title="admin/panel.go"'}

The function takes the `*web.Request` and the user, `nil` for a guest, and returns a tag or an error. An empty tag, or a locale without messages, gives the panel's own `Locale`. A regional tag takes its language's messages, as `es-MX` reads `es`.

The jobs that a request dispatches keep its locale. Your code reads it with `i18n.Locale(ctx)`, which gives `en` outside a request. A user's own locale outside their requests comes from `PreferredLocaleFunc`, such as `PreferredLocaleFunc(func(ctx context.Context, user *models.User) string { return user.Locale })`, and a [notification](../notifications/database.md#send-a-notification-to-a-user) sent to them reads in it. Numbers and dates follow the request's locale too, unless the panel [picks another for them](time-zones.md#write-numbers-in-the-readers-locale).

The request's locale is the language of the panel's words. The languages in which a [translatable field](../forms/translatable-fields.md#name-the-panels-content-locales) keeps its values are the panel's content locales, a separate list. `ContentLocale` adds one with its label for the form's switcher, such as `ContentLocale("vi", "Tiếng Việt")`, so an editor can write Vietnamese in an English panel.

## Offer a choice of languages

`Locales` lists the languages that the [user menu](user-menu.md) offers, in their order, each named in its own language, as **English** and **Español**. `OnLocaleChanged` saves a logged-in user's choice with their settings, and [`i18n.ChosenLocale`](https://pkg.go.dev/halogenhq.dev/halogen/i18n#ChosenLocale) reads the browser's.

::include[../../../go/examples/shop/docs/panels/languages/choice/panel.go#panels/languages/7]{meta='title="admin/panel.go"'}

Choosing Spanish sends `PUT {panel}/locale` with `{"locale": "es"}`. The panel answers with a redirect back, which keeps the page, its scroll position and a form's unsaved input. A locale that the panel doesn't offer is invalid input on `locale`, and saves nothing. An error from `OnLocaleChanged` fails the request, so the browser keeps the choice only once it is saved.

The browser keeps the choice in the `halogen_locale` cookie for 400 days, under the panel's path. A panel without `LocaleFunc` reads that cookie before its own locale. With `LocaleFunc`, you choose the order: the user's saved setting, which follows them to another browser, or the browser's.

A panel that lists one locale, or none, shows no choice and has no such route. Include the panel's own locale in the list, and give every listed language its messages:

```text
halogen: the admin panel: the user menu's locale "fr" has no messages: add them with Translations("fr", ...)
halogen: the admin panel: the panel's locales ["en" "fr"] leave out its own locale "es": add it to Locales
```

## Declare application labels [#label-your-own-fields-from-a-catalog]

Your own labels are the keys of a catalog: constants of a string type of your own, with each locale's messages added by `Messages`. The catalog's name is its namespace, so its keys never meet Halogen's. The products table labels its stock column with `Text.Label(ShopTextInStock)`.

::include[../../../go/examples/shop/docs/panels/languages/catalog/products.go#panels/languages/9]{meta='title="admin/products.go"'}

The compiler checks each key that your code names. `Label` returns an `i18n.Label`, which reads in the locale of each request that shows it, or else in `en`. `Message(ctx, key)` reads the same message in your own code.

Every setter whose argument the panel shows takes `i18n.Words`: a `string` or an `i18n.Label`. That covers:

- labels, headings, descriptions, placeholders, tooltips, prefixes and suffixes
- the texts of a modal, of an empty list and of a select's search
- validation messages and the names they give a field
- page and cluster titles, navigation labels and navigation groups
- the labels of a column's, an entry's and a group's values, with `table.ValueLabel`, and the options that `EnumOptions` gives a choice field, a filter or a constraint, from an enum's `Label` method that returns an `i18n.Label`
- the headings of a select's option groups, from `form.NewOptionGroup`

Helper text, hints and text slots also take Markdown, as `form.Markdown`, whose source may be an `i18n.Label`, as `form.Markdown(Text.Label(ShopTextImportedHint))`, which renders in the request's locale. A layout's heading or label, such as `form.NewSection(Text.Label(ShopTextShipping))` or `form.NewTab(Text.Label(ShopTextDetails))`, takes an `i18n.Label` too, and a tab's or a step's key in the URL comes from its words in `en`.

Halogen pluralizes and title-cases English words alone. A model label from a catalog needs its `PluralModelLabel`, and a plural from a catalog its `NavigationLabel`, or the boot fails:

```text
its model label from a catalog derives no plural: give PluralModelLabel too
```

A counted message has a form for each of the locale's plural categories, as `low_stock.one` and `low_stock.other`. `MessageCount` replaces `:count` and picks the form that the locale's rules give the count, as the renderer does, or else the `other` form. `MessageWith` replaces the values of a message without a count.

::include[../../../go/examples/shop/docs/panels/languages/catalog/low_stock.go#panels/languages/10]{meta='title="admin/widgets/low_stock.go"'}

`LabelCount` and `LabelWith` give the same messages as an `i18n.Label`, for a setter that shows words, and read in the locale of each request that shows them.

## Name your columns [#name-your-columns]

A field, a column, an entry or a filter that sets no label reads its column's name, as `first_name` reads **First name**. Give the panel's translations a `validation.attributes.<column>` message, as Laravel's attribute map names it, and the label reads that instead, with its first letter in upper case, in the locale of each request. The field's validation messages name it as the map writes it. This Spanish panel names the products' name, price and stock:

::include[../../../go/examples/shop/docs/panels/languages/columns/panel.go#panels/languages/12]{meta='title="admin/panel.go"'}

The products' form shows **Nombre**, **Precio** and **Existencias**, and an empty name reads "The nombre field is required." until the Spanish messages give `validation.required` too. A label of the field's own wins over the map, and a column that the map leaves out keeps its words. The same message names the column in a table's header, an entry, a filter, a query builder's rule, a group, an export's and an import's columns and the search's placeholder, and a job that the request dispatches reads it as the request does.

The boot accepts any `validation.attributes.*` key, since the columns are yours to name. A key that names no column changes nothing.

## Register every used catalog

Each panel that shows the catalog's labels registers it with `Catalog`, beside the Spanish interface translations.

::include[../../../go/examples/shop/docs/panels/languages/catalog/panel.go#panels/languages/11]{meta='title="admin/panel.go"'}

The boot checks every declared key in English, in each locale that `Translations` adds and in each locale that the catalog holds, a counted message by its `other` form. It refuses a message whose key the catalog doesn't declare, though the plural forms of a declared key are its own. A missing message names the catalog, the locale and the key:

```text
halogen: the admin panel: the shop catalog's es messages lack "low_stock"
```

You can translate the interface one message at a time, since each falls back to English. The catalog of your own labels needs all of its messages in every language that the panel adds.

A catalog that a [plugin](../plugins/build.md#give-the-elements-words-in-each-locale) registers from its `Register` is checked in `en` alone, since the plugin can't know the locales of the panels that install it. In a locale that the plugin doesn't ship, its keys read in `en`.

#### Translate a plugin's catalog

The application gives a plugin's catalog another language in the panel that shows it, as Laravel keeps a package's translations in `lang/vendor/<package>/<locale>.json`. Embed that file and pass it to `CatalogTranslations` with the plugin's catalog and the locale, as `CatalogTranslations(backup.Catalog, "vi", backupVi)`. A translation may also reword some of the catalog's English.

These messages come before the catalog's own, in its labels, its counted messages and the plugin's own `Message` calls. They hold in that panel's requests and in the jobs that those queue, and in no other panel. The boot checks them with the catalog's messages. It refuses JSON that isn't an object of messages, a key that the catalog doesn't declare, and a translation of a catalog that the panel doesn't register:

```text
halogen: the admin panel: the panel's vi translations of the backup catalog name keys that it doesn't declare: "backup_now"
```

## See also

- How-to: [Customize the user menu](user-menu.md)
- How-to: [Configure time zones and formatting](time-zones.md)
- Reference: [Catalog](../../shared/catalog.md)
- Explanation: [Declarations, the schema and the renderer](../concepts/schema-and-renderers.md)
- Testing: [Test pages and widgets](../testing/pages-and-widgets.md)
