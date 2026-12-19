---
title: "Translate a panel"
description: Load translated interface messages and typed application labels, name your columns once, count messages by the locale's plural rules, offer languages and pick each request's locale.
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

Serve a [panel](index.md) in Spanish, with English for the messages that you haven't translated. Two kinds of catalog hold its words: Halogen's interface messages, which `Panel::translations` loads with what you call your columns, and your application's labels, a typed `Catalog`. The boot checks both.

## Load an interface catalog

`Panel::translations` takes a locale's BCP 47 tag and a flat JSON object from keys of Halogen's catalog to messages. This `panel()` shows the panel in Spanish, with a message for a created record and both forms of the login throttle's message.

::include[../../../rust/examples/shop/docs/panels/src/languages.rs#panels/languages/1]{meta='title="src/admin/mod.rs"'}

The crate embeds the English catalog of `packages/core/lang/en.json`. A key that a locale leaves out shows its English message, so you can translate first the messages that your staff meet most. Copy the English catalog's values to translate the whole interface. Its `validation.*` keys word the validation messages of the fields and of the panel's own forms, such as the login, a saved view or a discussion's message. Their English is the framework's own, so a translation of them gives those errors in the locale too. A password's requirements, such as its length, keep the framework's English, which has no message of its own for each.

A message names its values as `:name`, which a translation keeps. A counted message has a form for each [CLDR plural category](../../shared/catalog.md#placeholders-and-plurals) of the locale, as `auth.throttled.one` and `auth.throttled.other`. A tag matches whatever its case, and `pt_BR` reads as `pt-BR`.

Each locale's messages reach the browser as [one module](../../shared/catalog.md#the-catalogs-module), which the browser keeps until they change. A component of yours reads them with [`useTranslator`](../../shared/javascript-react.md#hooks), or with core's `translator`.

An invalid tag, JSON that isn't an object of strings, and a key that Halogen has no message for each fail the boot. A misspelt key reads:

```text
the `es` translations name messages that Halogen doesn't have: `resources.creado`
```

## Set the reading direction

The `layout.direction` message sets the panel's direction: `rtl` for right-to-left text, or `ltr` for left-to-right text. This Arabic panel reads right to left and shows its other messages in English.

::include[../../../rust/examples/shop/docs/panels/src/languages.rs#panels/languages/3]{meta='title="src/admin/mod.rs"'}

The request's locale sets the document's `lang` and `dir` attributes. Give your components logical spacing and start and end alignment, so they follow the same direction.

## Reword English messages

Register `en` messages to replace some of Halogen's. This panel shows **Saved to the shop.** after a create.

::include[../../../rust/examples/shop/docs/panels/src/languages.rs#panels/languages/4]{meta='title="src/admin/mod.rs"'}

The other English messages keep their wording. A panel whose `Panel::locale` names another language needs that language's messages, or the boot reports:

```text
the panel's locale `es` has no messages: add them with `Panel::translations("es", ..)`
```

## Select the request's language

`Panel::locale_with` picks each request's locale. This one takes the user's stored locale, or else the first language of the browser's `Accept-Language` header, up to its first comma or semicolon.

::include[../../../rust/examples/shop/docs/panels/src/languages.rs#panels/languages/6]{meta='title="src/admin/mod.rs"'}

The closure takes the `&Request` and the user, `None` for a guest, and returns an `Option<String>`. `None`, or a locale without messages, gives the panel's own `Panel::locale`. A regional tag takes its language's messages, as `es-MX` reads `es`.

The jobs that a request dispatches keep its locale. Your code reads it with `halogen::i18n::locale()`, which gives `en` outside a request. A user's own locale outside their requests comes from `Panel::preferred_locale_with`, such as `.preferred_locale_with(|user: &User| Some(user.locale.clone()))`, and a [notification](../notifications/database.md#send-a-notification-to-a-user) sent to them reads in it. Numbers and dates follow the request's locale too, unless the panel [picks another for them](time-zones.md#write-numbers-in-the-readers-locale).

The request's locale is the language of the panel's words. The languages in which a [translatable field](../forms/translatable-fields.md#name-the-panels-content-locales) keeps its values are the panel's content locales, a separate list. `Panel::content_locale` adds one with its label for the form's switcher, such as `content_locale("vi", "Tiếng Việt")`, so an editor can write Vietnamese in an English panel.

## Offer a choice of languages

`Panel::locales` lists the languages that the [user menu](user-menu.md) offers, in their order, each named in its own language, as **English** and **Español**. `on_locale_changed` saves a logged-in user's choice with their settings, and `chosen_locale` from `halogen::i18n` reads the browser's.

::include[../../../rust/examples/shop/docs/panels/src/languages.rs#panels/languages/7]{meta='title="src/admin/mod.rs"'}

Choosing Spanish sends `PUT {panel}/locale` with `{ "locale": "es" }`. The panel answers with a redirect back, which keeps the page, its scroll position and a form's unsaved input. A locale that the panel doesn't offer is invalid input on `locale`, and saves nothing. An error from `on_locale_changed` fails the request, so the browser keeps the choice only once it is saved.

The browser keeps the choice in the `halogen_locale` cookie for 400 days, under the panel's path. A panel without `locale_with` reads that cookie before its own locale. With `locale_with`, you choose the order: the user's saved setting, which follows them to another browser, or the browser's.

A panel that lists one locale, or none, shows no choice and has no such route. Include the panel's own locale in the list, and give every listed language its messages:

```text
the user menu's locale `fr` has no messages: add them with `Panel::translations("fr", ..)`
the panel's locales ["en", "fr"] leave out its own locale `es`: add it to `Panel::locales`
```

## Declare application labels [#label-your-own-fields-from-a-catalog]

Your own labels are the keys of a catalog: a unit-only enum that derives `halogen::i18n::Catalog`, with each locale's messages in `#[catalog(..)]`. A variant's key is its name in snake case, so `LowStock` is `low_stock`, and `#[key("..")]` names another, as `in_stock` for `Stock`. The products table labels `Product::stock` with `ShopText::Stock`.

::include[../../../rust/examples/shop/docs/panels/src/languages.rs#panels/languages/9]{meta='title="src/admin/resources/products.rs"'}

The compiler checks each key that your code names. A key reads in the locale of each request that shows it, or else in `en`.

Every setter whose argument the panel shows takes `impl Into<Label>`: a `&str`, a `String` or a catalog's key. That covers:

- labels, headings, descriptions, placeholders, tooltips, prefixes and suffixes
- the texts of a modal, of an empty list and of a select's search
- validation messages and the names they give a field
- page and cluster titles, navigation labels and navigation groups
- the labels of a column's, an entry's and a group's values, and of a select's, a radio's and a filter's options, with an enum's `#[label(ShopText::LowStock)]`, which `HasLabel` derives
- the headings of a select's option groups

Helper text, hints and text slots also take Markdown, whose source may be a catalog's key, as `Text::markdown(ShopText::ImportedHint)`, which renders in the request's locale. A layout's heading or label, such as `Section::new(ShopText::Shipping)` or `Tab::new(ShopText::Details)`, takes a catalog's key too, and a tab's or a step's key in the URL comes from its words in `en`.

Halogen pluralizes and title-cases English words alone. A `model_label` from a catalog needs its `plural_model_label`, and a plural from a catalog its `navigation_label`, or the resource fails to compile:

```text
a model label from a catalog derives no plural: give `plural_model_label` too
```

A counted message has a form for each of the locale's plural categories, as `low_stock.one` and `low_stock.other`. `message_count` replaces `:count` and picks the form that the locale's rules give the count, as the renderer does, or else the `other` form. `message_with` replaces the values of a message without a count. Both need the `Catalog` trait in scope.

::include[../../../rust/examples/shop/docs/panels/src/languages.rs#panels/languages/10]{meta='title="src/admin/widgets/low_stock.rs"'}

`Label::count` and `Label::with` give the same messages as a `Label`, for a setter that shows words, and read in the locale of each request that shows them.

## Name your columns [#name-your-columns]

A field, a column, an entry or a filter that sets no label reads its column's name, as `first_name` reads **First name**. Give the panel's translations a `validation.attributes.<column>` message, as Laravel's attribute map names it, and the label reads that instead, with its first letter in upper case, in the locale of each request. The field's validation messages name it as the map writes it. This Spanish panel names the products' name, price and stock:

::include[../../../rust/examples/shop/docs/panels/src/languages.rs#panels/languages/12]{meta='title="src/admin/mod.rs"'}

The products' form shows **Nombre**, **Precio** and **Existencias**, and an empty name reads "The nombre field is required." until the Spanish messages give `validation.required` too. A label of the field's own wins over the map, and a column that the map leaves out keeps its words. The same message names the column in a table's header, an entry, a filter, a query builder's rule, a group, an export's and an import's columns and the search's placeholder, and a job that the request dispatches reads it as the request does.

The boot accepts any `validation.attributes.*` key, since the columns are yours to name. A key that names no column changes nothing.

## Register every used catalog

Each panel that shows the catalog's labels registers it with `catalog::<ShopText>()`, beside the Spanish interface translations.

::include[../../../rust/examples/shop/docs/panels/src/languages.rs#panels/languages/11]{meta='title="src/admin/mod.rs"'}

The boot checks every declared key in English, in each locale that `Panel::translations` adds and in each locale that the catalog holds, a counted message by its `other` form. It refuses a message whose key the catalog doesn't declare, though the plural forms of a declared key are its own. A missing message names the catalog, the locale and the key:

```text
the `ShopText` catalog's `es` messages lack `low_stock`
```

You can translate the interface one message at a time, since each falls back to English. The catalog of your own labels needs all of its messages in every language that the panel adds.

A catalog that a [plugin](../plugins/build.md#give-the-elements-words-in-each-locale) registers from its `register` is checked in `en` alone, since the plugin can't know the locales of the panels that install it. In a locale that the plugin doesn't ship, its keys read in `en`.

## See also

- How-to: [Customize the user menu](user-menu.md)
- How-to: [Configure time zones and formatting](time-zones.md)
- Reference: [Catalog](../../shared/catalog.md)
- Explanation: [Declarations, the schema and the renderer](../concepts/schema-and-renderers.md)
- Testing: [Test pages and widgets](../testing/pages-and-widgets.md)
