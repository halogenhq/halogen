---
title: "Translate a panel"
description: Use English or Vietnamese, add a language with Panel::translations, translate application labels and let users choose their language.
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

Halogen ships and maintains two official interface locales, **English** (`en`) and **Vietnamese** (`vi`). Core and every official plugin must cover every message in both. English is the default and the fallback.

To add another language, supply your own [interface catalog](../../shared/catalog.md) with `Panel::translations`. Shop adds Spanish this way. Keep application labels such as **In stock** in a separate catalog.

## Load an interface catalog

The crate embeds the [English messages](https://github.com/halogenhq/halogen/blob/main/packages/core/lang/en.json). To use Vietnamese, register the [Vietnamese messages](https://github.com/halogenhq/halogen/blob/main/rust/examples/demo/resources/lang/halogen/vi.json) with `translations("vi", vi)` and select `locale("vi")`. The file includes The Forge's wording and column names. Adapt the `validation.attributes.*` entries to your models.

`Panel::translations` takes a BCP 47 tag and a flat JSON object of string messages. Pass a string or load a file with `include_str!`. Shop translates the confirmation after a create and the wait time after too many login attempts.

::include[../../../rust/examples/shop/docs/panels/src/languages.rs#panels/languages/1]{meta='title="src/admin/mod.rs"'}

You can translate a few interface messages at a time. Omitted keys keep their English text. The `validation.*` keys cover field errors and panel forms such as login, saved views and discussions. The framework supplies password requirements such as minimum length in English.

Keep placeholders such as `:count`. Supply the [plural forms](../../shared/catalog.md#placeholders-and-plurals) your language uses. Spanish needs `.one` and `.other`. Vietnamese uses `.other` for every count.

Tags ignore case and treat `pt_BR` as `pt-BR`. The panel rejects invalid tags, malformed catalogs and unknown keys at boot. Use `resources.created` to fix this error.

```text
the `es` translations name messages that Halogen doesn't have: `resources.creado`
```

The browser caches [one module per locale](../../shared/catalog.md#the-catalogs-module) until its messages change. Read them in a component with [`useTranslator`](../../shared/javascript-react.md#hooks) or in a layout with core's `translator`.

## Set the reading direction

Set `layout.direction` to `rtl` for right-to-left text or `ltr` for left-to-right text. This Arabic panel changes direction and keeps the English fallback for its other messages.

::include[../../../rust/examples/shop/docs/panels/src/languages.rs#panels/languages/3]{meta='title="src/admin/mod.rs"'}

The panel sets the document's `lang` and `dir` for each request. Use logical spacing and start and end alignment so your components follow the document.

## Reword English messages

Pass `en` to `Panel::translations` to change selected messages. Shop shows **Saved to the shop.** after a create and keeps the rest of the English catalog.

::include[../../../rust/examples/shop/docs/panels/src/languages.rs#panels/languages/4]{meta='title="src/admin/mod.rs"'}

Register messages for the locale you select with `Panel::locale`. Choosing Spanish without its catalog fails at boot.

```text
the panel's locale `es` has no messages: add them with `Panel::translations("es", ..)`
```

## Select the request's language

With `Panel::locale_with`, Shop checks the user's saved preference first. For a guest or a user without a preference, it takes the first language in `Accept-Language`.

::include[../../../rust/examples/shop/docs/panels/src/languages.rs#panels/languages/6]{meta='title="src/admin/mod.rs"'}

The closure receives a `&Request` and an optional user and returns an `Option<String>`. Return `None` to use the panel's default. A regional tag such as `es-MX` can use `es`. If neither has messages, the panel uses `Panel::locale`.

Read the locale with `halogen::i18n::locale()`. Jobs inherit it from the request. Without a locale the result is `en`. Set `Panel::preferred_locale_with` to choose the recipient's language for a [notification](../notifications/database.md#send-a-notification-to-a-user) sent outside their request.

[Number and date formatting](time-zones.md#write-numbers-in-the-readers-locale) follows the request's locale unless you override it. A [translatable field](../forms/translatable-fields.md#name-the-panels-content-locales) has a separate list of content locales. Add `content_locale("vi", "Tiếng Việt")` so an editor can write Vietnamese in an English panel.

## Offer a choice of languages

`Panel::locales` lists the languages in the [user menu](user-menu.md) in the order you give them. Each appears in its own language. Shop offers **English** and **Español**.

::include[../../../rust/examples/shop/docs/panels/src/languages.rs#panels/languages/7]{meta='title="src/admin/mod.rs"'}

Choosing Spanish sends `PUT {panel}/locale` with `{"locale": "es"}`. The redirect back preserves the scroll position and unsaved form input. An unlisted language gives a validation error on `locale`.

`on_locale_changed` saves a signed-in user's preference across browsers. If the save fails, the browser keeps its prior choice. On success it stores `halogen_locale` under the panel's path for 400 days.

Without `Panel::locale_with`, the panel reads the cookie before using its default. In a resolver, use `halogen::i18n::chosen_locale` to decide when the browser's choice takes precedence.

With fewer than two locales, the panel omits the switcher and its route. Include the default in any list you give and register messages for each language to avoid these boot errors.

```text
the user menu's locale `fr` has no messages: add them with `Panel::translations("fr", ..)`
the panel's locales ["en", "fr"] leave out its own locale `es`: add it to `Panel::locales`
```

## Declare application labels [#label-your-own-fields-from-a-catalog]

Derive `halogen::i18n::Catalog` on an enum of unit variants. Give each locale its messages in `#[catalog(..)]`. A variant such as `LowStock` maps to `low_stock`. Use `#[key("in_stock")]` to name the key for `Stock` explicitly. Shop labels the stock column with `ShopText::Stock`.

::include[../../../rust/examples/shop/docs/panels/src/languages.rs#panels/languages/9]{meta='title="src/admin/resources/products.rs"'}

The compiler checks the key's type. Setters that accept `impl Into<Label>` take a string or a catalog key. The panel resolves labels in the request's language.

- Use labels for field names, validation messages, headings, descriptions, placeholders, tooltips, prefixes and suffixes.
- Translate modal text, empty states, search prompts, option groups and the labels of values and options with `HasLabel` and `#[label(ShopText::LowStock)]` for enum variants.
- Give pages, clusters and navigation groups translated titles. A tab or step uses its English label for its URL key.
- Use `Text::markdown(ShopText::ImportedHint)` for translated Markdown in helper text, hints and text slots.

Halogen derives plurals and title case from English words. With a translated model label, supply `plural_model_label` and `navigation_label` explicitly. Omitting the plural gives this compiler error.

```text
a model label from a catalog derives no plural: give `plural_model_label` too
```

Use `message_count` to select a plural form and replace `:count`. For replacements without a count use `message_with`. Bring the `Catalog` trait into scope.

::include[../../../rust/examples/shop/docs/panels/src/languages.rs#panels/languages/10]{meta='title="src/admin/widgets/low_stock.rs"'}

Pass `Label::count` or `Label::with` to a setter to defer translation until the request.

## Name your columns [#name-your-columns]

By default, `first_name` reads **First name**. Set `validation.attributes.<column>` once to name a column wherever it appears. Shop gives its product fields the Spanish labels **Nombre**, **Precio** and **Existencias**.

::include[../../../rust/examples/shop/docs/panels/src/languages.rs#panels/languages/12]{meta='title="src/admin/mod.rs"'}

The panel capitalizes the first letter for a label. Validation uses the name as written. Until you translate `validation.required`, an empty name gives “The nombre field is required.”

An explicit label takes precedence. Otherwise the map applies to fields, table headers, entries, filters, query rules, groups, exports, imports and search prompts. Jobs read the same map. The boot check accepts any `validation.attributes.*` key. An unused column name has no effect.

## Register every used catalog

Register your application catalog on each panel that uses its labels. Shop registers `catalog::<ShopText>()` alongside the Spanish interface messages.

::include[../../../rust/examples/shop/docs/panels/src/languages.rs#panels/languages/11]{meta='title="src/admin/mod.rs"'}

Application catalogs need English and every locale you add with `Panel::translations`. At boot Halogen checks every locale the catalog contains, even if the panel never offers it. Each declared key needs a message or, for counts, an `.other` form. Undeclared keys fail the check. A missing translation names the catalog, locale and key.

```text
the `ShopText` catalog's `es` messages lack `low_stock`
```

The same check covers each locale a [plugin](../plugins/build.md#give-the-elements-words-in-each-locale) supplies. Official plugins ship both `en` and `vi`. Third-party plugins must include `en` and can omit other locales. A missing locale falls back to English.

## See also

- [Customize the user menu](user-menu.md) (how-to)
- [Configure time zones and formatting](time-zones.md) (how-to)
- [Message catalog and translation keys](../../shared/catalog.md) (reference)
- [Declarations, the schema and the renderer](../concepts/schema-and-renderers.md) (explanation)
- [Test pages and widgets](../testing/pages-and-widgets.md) (testing)
