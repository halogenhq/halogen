---
title: "Translate a panel"
description: Load translated interface messages and typed application labels, offer a choice of languages and pick a locale for each request.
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

Serve a [panel](index.md) in Spanish while keeping English for messages you haven't translated. Use interface translations for Halogen's messages and a typed catalog for your application's labels.

## Load an interface catalog

Pass a BCP 47 tag and a flat JSON object to `Panel::translations`. Shop's `panel()` sets Spanish as the default and supplies a creation message and two forms of the login throttle message.

::include[../../../rust/examples/shop/docs/panels/src/languages.rs#panels/languages/1]{meta='title="src/admin/mod.rs"'}

The crate embeds the English catalog from `packages/core/lang/en.json`. Omitted keys keep their English text. Copy its values to translate the full interface. Keep placeholders such as `:count` in each [plural form](../../shared/catalog.md).

Each locale's messages reach the browser as [one module](../../shared/catalog.md#the-catalogs-module) that it keeps until they change. A component of yours reads them with [`useTranslator`](../../shared/javascript-react.md#hooks), or core's `translator`.

Invalid tags, malformed JSON, non-string values and unknown message keys fail boot. A misspelled key produces this diagnostic.

```text
the `es` translations name messages that Halogen doesn't have: `resources.creado`
```

## Set the reading direction

Set `layout.direction` to `rtl` for right-to-left text or `ltr` for left-to-right text. This Arabic panel changes direction and leaves the remaining messages in English.

::include[../../../rust/examples/shop/docs/panels/src/languages.rs#panels/languages/3]{meta='title="src/admin/mod.rs"'}

The request locale sets the document's `lang` and `dir` attributes. Use logical spacing and start and end alignment in your components so they follow the same direction.

## Reword English messages

To show **Saved to the shop.** after creation, override `resources.created` for `en` on the panel builder.

::include[../../../rust/examples/shop/docs/panels/src/languages.rs#panels/languages/4]{meta='title="src/admin/mod.rs"'}

Other English messages keep their defaults. If you select a different fixed locale, register messages for it before boot.

```text
the panel's locale `es` has no messages: add them with `Panel::translations("es", ..)`
```

## Select the request's language

Use `Panel::locale_with` to prefer the user's stored locale. If it's missing, this resolver reads the first language in `Accept-Language`. It stops at the first comma or semicolon.

::include[../../../rust/examples/shop/docs/panels/src/languages.rs#panels/languages/6]{meta='title="src/admin/mod.rs"'}

The closure takes `&Request` and `Option<&User>` and returns `Option<String>`. A regional tag can use its language's catalog, so `es-MX` can use `es`. A missing result or unavailable language falls back to `Panel::locale`. Jobs dispatched by the request inherit its locale.

## Offer a choice of languages

List English and Spanish in menu order with `Panel::locales`. Import `chosen_locale` from `halogen::i18n` to read the browser's choice. This resolver prefers the saved user setting. The `on_locale_changed` callback updates the signed-in user's row by ID.

::include[../../../rust/examples/shop/docs/panels/src/languages.rs#panels/languages/7]{meta='title="src/admin/mod.rs"'}

The [user menu](user-menu.md) shows **English** and **Español**. Choosing Spanish sends `PUT {panel}/locale` with `{ "locale": "es" }`. The redirect back preserves scroll position and unsaved input. An unlisted language produces a validation error on `locale` and saves nothing.

The browser keeps `halogen_locale` for 400 days under the panel path. Without a resolver, the panel checks that cookie before its default. With a resolver, choose the order yourself. A saved user preference can follow the user across browsers.

One or zero listed locales leave out the menu choice and route. Include the panel's own locale in the list and supply messages for every listed language.

```text
the user menu's locale `fr` has no messages: add them with `Panel::translations("fr", ..)`
the panel's locales ["en", "fr"] leave out its own locale `es`: add it to `Panel::locales`
```

## Declare application labels [#label-your-own-fields-from-a-catalog]

Import `halogen::i18n::Catalog` and derive it on `ShopText`. The products resource's `table` function uses `ShopText::Stock` as the label for `Product::stock`.

::include[../../../rust/examples/shop/docs/panels/src/languages.rs#panels/languages/9]{meta='title="src/admin/resources/products.rs"'}

The derive converts `LowStock` to `low_stock`. The `key` attribute maps `Stock` to `in_stock`.

Every setter whose argument the panel shows takes `impl Into<Label>`: a `&str`, a `String` or a key of a catalog, which reads in the locale of each request. That covers:

- labels, headings, descriptions, placeholders, tooltips, prefixes and suffixes
- the texts of a modal, of an empty list and of a select's search
- validation messages and the names they give a field
- page titles, navigation labels and navigation groups

Helper text, hints and text slots also take Markdown. A constructor that names its component by its words, such as `Section::new("Shipping")` or `Tab::new("Details")`, takes words alone.

Halogen pluralizes and title-cases English words. If `model_label` uses a key, supply `plural_model_label` too. A translated plural also needs `navigation_label`. The resource macro identifies a missing label.

In the widget module, bring `ShopText` and the `Catalog` trait into scope. `low_stock` passes its count to `message_count`, which replaces `:count` and picks the form that the locale's [CLDR plural rules](../../shared/catalog.md) give the count, as the renderer does: `low_stock.one` or `low_stock.other` in English and Spanish, and `few` or `many` in a language that has them. A locale without the count's form reads its `other` form. `message_with` replaces the values of a message without a count.

::include[../../../rust/examples/shop/docs/panels/src/languages.rs#panels/languages/10]{meta='title="src/admin/widgets/low_stock.rs"'}

`Label::count` and `Label::with` give the same messages as a `Label`, for a setter that shows words, which reads them in the locale of each request that renders it.

## Register every used catalog

Import the same `ShopText` enum into each panel that uses its labels. Chain `catalog::<ShopText>()` alongside the Spanish interface translations.

::include[../../../rust/examples/shop/docs/panels/src/languages.rs#panels/languages/11]{meta='title="src/admin/mod.rs"'}

At boot, Halogen checks every declared key in English and every locale you registered, with the `other` form of a counted message. Extra keys also fail the check, though the forms of a declared key don't. A missing translation identifies the enum, locale and key.

```text
the `ShopText` catalog's `es` messages lack `low_stock`
```

You can translate the interface one message at a time. Supply the complete set of application labels for each language you add.

## See also

- **Reference** [User menu](user-menu.md)
- **How-to** [Configure time zones and formatting](time-zones.md)
- **Reference** [Catalog](../../shared/catalog.md)
- **Explanation** [The schema and renderers](../concepts/schema-and-renderers.md)
- **Testing** [Test pages and widgets](../testing/pages-and-widgets.md)
