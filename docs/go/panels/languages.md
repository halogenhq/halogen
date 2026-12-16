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

Serve the store's panel in its staff's languages, with Halogen's interface messages and Shop's own labels checked as the app starts. Configure a [panel](index.md) before you register its translations.

## Load an interface catalog

`Panel.Translations` takes a locale's BCP 47 tag and a flat JSON object from keys of Halogen's catalog to messages, as bytes, which an application usually embeds from a file of its own with `//go:embed`:

::include[../../../go/examples/shop/docs/panels/languages/spanish/panel.go#panels/languages/1]{meta='title="admin/panel.go"'}

Halogen's English catalog is `packages/core/lang/en.json`, which the Go module embeds. A key that a locale leaves out shows its English message, so you can translate the messages your staff meet first. To translate every message, copy the English catalog and translate its values. The [catalog reference](../../shared/catalog.md) describes placeholders and plural categories.

Each locale's messages reach the browser as [one module](../../shared/catalog.md#the-catalogs-module) that it keeps until they change. A component of yours reads them with [`useTranslator`](../../shared/javascript-react.md#hooks), or core's `translator`.

An invalid locale tag, a value that isn't a string and a key that Halogen has no message for each fail the boot:

```text
halogen: the admin panel: the es translations name messages that Halogen doesn't have: "resources.creado"
```

## Set the reading direction

The `layout.direction` message sets the panel's direction, `ltr` or `rtl`:

::include[../../../go/examples/shop/docs/panels/languages/arabic/panel.go#panels/languages/3]{meta='title="admin/panel.go"'}

This panel reads right to left while its other messages fall back to English. Each page sets `<html lang dir>` from its request's locale. Your own components follow the same layout when they use logical spacing and start and end alignment.

## Reword English messages

Register `en` messages to replace some of Halogen's:

::include[../../../go/examples/shop/docs/panels/languages/english/panel.go#panels/languages/4]{meta='title="admin/panel.go"'}

The messages you leave out keep their defaults. A panel's fixed locale needs messages of its own, or the boot reports:

```text
halogen: the admin panel: the panel's locale "es" has no messages: add them with Translations("es", ...)
```

## Select the request's language

`LocaleFunc` picks each request's locale, such as from the user's stored preference or the browser's `Accept-Language` header:

::include[../../../go/examples/shop/docs/panels/languages/request/panel.go#panels/languages/6]{meta='title="admin/panel.go"'}

The function takes the `*web.Request` and the user, nil for a guest, and returns a tag. An empty tag, or a locale without messages, gives the panel's own `Locale`. A regional tag takes its language's messages, as `es-MX` reads `es`.

## Offer a choice of languages

`Panel.Locales` lists the languages that the [user menu](user-menu.md) offers, in their order, each named in its own language, as **English** and **Español**. Choosing one switches the page in place: the visit keeps the page, its scroll position and a form's unsaved input. The browser keeps the choice for 400 days in the `halogen_locale` cookie, scoped to the panel's path, and a logged-in user's choice goes to `OnLocaleChanged`, which saves it with their settings:

::include[../../../go/examples/shop/docs/panels/languages/choice/panel.go#panels/languages/7]{meta='title="admin/panel.go"'}

The choice is read back through `LocaleFunc`, so your function decides which wins: the user's saved setting, which follows them to another browser, or the browser's, which [`i18n.ChosenLocale`](https://pkg.go.dev/halogenhq.dev/halogen/i18n#ChosenLocale) reads. A panel without `LocaleFunc` reads the cookie, then falls back to its own locale. An error from `OnLocaleChanged` fails the request, and the browser keeps the choice only once it is saved.

The menu sends `PUT {panel}/locale` with `{"locale": "es"}`, and the panel answers with a redirect back to the page. A locale that the panel doesn't offer is invalid input on `locale`, and saves nothing. A panel with one locale, or none listed, shows no choice and has no such route.

Each listed locale is a BCP 47 tag with messages, and the list holds the panel's own locale, so that the menu always marks one. The boot reports a locale without messages and a list that leaves out the panel's own:

```text
halogen: the admin panel: the user menu's locale "fr" has no messages: add them with Translations("fr", ...)
halogen: the admin panel: the panel's locales ["en" "fr"] leave out its own locale "es": add it to Locales
```

## Declare application labels [#label-your-own-fields-from-a-catalog]

Give your own labels a key type of their own, and their messages a catalog of `i18n.NewCatalog`:

::include[../../../go/examples/shop/docs/panels/languages/catalog/products.go#panels/languages/9]{meta='title="admin/products.go"'}

The keys are constants of `ShopText`, so your code names a key that the compiler checks rather than a string, and the catalog's name is their namespace, which never meets Halogen's keys. `Text.Label(ShopTextInStock)` returns an `i18n.Label`, which reads in the locale of each request that shows it.

Every setter whose argument the panel shows takes `i18n.Words`, a `string` or an `i18n.Label`. That covers:

- labels, headings, descriptions, placeholders, tooltips, prefixes and suffixes
- the texts of a modal, of an empty list and of a select's search
- validation messages and the names they give a field
- page and cluster titles, navigation labels and navigation groups

Helper text, hints and text slots also take Markdown, as `form.Markdown`. A constructor that names its component by its words, such as `form.NewSection("Shipping")` or `form.NewTab("Details")`, takes a `string` alone.

Halogen pluralizes and title-cases English words alone, so a model label from a catalog needs its plural, and a plural from one its navigation label.

A message with a value takes it as a placeholder:

::include[../../../go/examples/shop/docs/panels/languages/catalog/low_stock.go#panels/languages/10]{meta='title="admin/widgets/low_stock.go"'}

## Register every used catalog

Each panel that shows these labels registers the catalog with `Catalog`:

::include[../../../go/examples/shop/docs/panels/languages/catalog/panel.go#panels/languages/11]{meta='title="admin/panel.go"'}

The boot requires a message for every declared key in English and in each of the panel's locales, and refuses messages for keys the catalog doesn't declare. A missing message names the catalog, the locale and the key:

```text
halogen: the admin panel: the shop catalog's es messages lack "low_stock"
```

Halogen's interface messages fall back to English key by key, while your registered catalog is complete for every key it declares. So a locale you add to `Locales` may have partial interface messages, and needs every catalog message.

## See also

- How-to: [Customize the user menu](user-menu.md)
- How-to: [Configure time zones and formatting](time-zones.md)
- Reference: [Catalog](../../shared/catalog.md)
- Explanation: [Declarations, the schema and the renderer](../concepts/schema-and-renderers.md)
- Explanation: [Testing a panel](../testing/index.md)
