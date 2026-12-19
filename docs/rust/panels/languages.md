---
title: "Translate a panel"
description: Select English or Vietnamese, offer a language menu, override interface messages and translate your application's labels.
type: how-to
related:
  - panels/user-menu
  - panels/time-zones
  - forms/field-basics
  - shared/catalog
prerequisites:
  - panels
filament: Localization
---

Set `.locale("vi")` on the panel to show the interface in Vietnamese. After a save, the confirmation reads **Đã lưu.** English (`en`) is the default and the fallback.

Halogen embeds the [English](https://github.com/halogenhq/halogen/blob/main/packages/core/lang/en.json) and [Vietnamese](https://github.com/halogenhq/halogen/blob/main/packages/core/lang/vi.json) catalogs. Official plugins supply both languages too. To let readers switch between them, add `.locales(["en", "vi"])`. Neither interface language requires a translation file from your application.

## Load an interface catalog

For another language, pass a BCP 47 tag and a flat JSON object to `Panel::translations`. Pass a string or embed a file with `include_str!`. Shop adds Spanish and selects it with `Panel::locale`. A create shows **Creado.** and a login that hits the rate limit shows the wait time in Spanish.

::include[../../../rust/examples/shop/docs/panels/src/languages.rs#panels/languages/1]{meta='title="src/admin/mod.rs"'}

Use the [English keys](../../shared/catalog.md#format) and keep placeholders such as `:count`. Supply the [plural forms](../../shared/catalog.md#placeholders-and-plurals) your language uses. Spanish distinguishes `.one` and `.other`. Vietnamese uses `.other` for every count.

Translate the interface in stages if you like. Missing messages fall back to English. Include `validation.*` for field errors and forms such as login, saved views and discussions. Laravel for Rust supplies password requirements such as minimum length in English.

Tags ignore case and accept `pt_BR` for `pt-BR`. The boot check rejects malformed tags, invalid catalogs and unknown keys. In this example, replace `resources.creado` with `resources.created`.

```text
the `es` translations name messages that Halogen doesn't have: `resources.creado`
```

## Set the reading direction

Set `layout.direction` to `rtl` for right-to-left text. Both built-in catalogs use `ltr`. This panel selects Arabic and changes direction while keeping English for the other messages.

::include[../../../rust/examples/shop/docs/panels/src/languages.rs#panels/languages/3]{meta='title="src/admin/mod.rs"'}

Halogen writes `lang` and `dir` on the document for each request. Use logical spacing and align components to the start or end so they follow that direction.

## Override individual messages [#reword-english-messages]

Pass only the keys you want to change. For example, supply this object to `translations("vi", json)` to change the create confirmation. The save confirmation stays **Đã lưu.**

```json
{
  "resources.created": "Đã thêm."
}
```

Shop overrides the English confirmation with **Saved to the shop.** The same text appears in languages that fall back to English for this key.

::include[../../../rust/examples/shop/docs/panels/src/languages.rs#panels/languages/4]{meta='title="src/admin/mod.rs"'}

The browser caches [one module per locale](../../shared/catalog.md#the-catalogs-module). Its URL changes with its messages. Read the merged text with [`useTranslator`](../../shared/javascript-react.md#hooks) in a component or core's `translator` in a layout.

## Select the request's language

Use `Panel::locale` for a fixed default. Selecting Spanish without supplying its messages stops the panel at boot.

```text
the panel's locale `es` has no messages: add them with `Panel::translations("es", ..)`
```

Use `Panel::locale_with` to decide for each request. Shop checks the user's preference first. For a guest or a user without a preference, it reads the first language in `Accept-Language`.

::include[../../../rust/examples/shop/docs/panels/src/languages.rs#panels/languages/6]{meta='title="src/admin/mod.rs"'}

The closure takes a `&Request` and an optional user. Return `Some(tag)` to select a language or `None` for the default. Halogen tries the exact tag, then its language, then the panel default. For example, `vi-VN` resolves to `vi`.

Read the active language with `halogen::i18n::locale()`. Jobs inherit it from the request. Without a locale the result is `en`. Use `Panel::preferred_locale_with` for a [notification sent outside the recipient's request](../notifications/database.md#send-a-notification-to-a-user).

[Number and date formatting](time-zones.md#write-numbers-in-the-readers-locale) follows the request language unless you override it. A [translatable field](../forms/translatable-fields.md#name-the-panels-content-locales) has its own content locales. For example, `content_locale("vi", "Tiếng Việt")` lets an editor write Vietnamese in an English panel.

## Offer a choice of languages

List the languages in menu order with `Panel::locales`. The [user menu](user-menu.md) shows each name in its own language. Shop offers **English** and **Español**.

::include[../../../rust/examples/shop/docs/panels/src/languages.rs#panels/languages/7]{meta='title="src/admin/mod.rs"'}

Selecting **Español** sends `PUT {panel}/locale` with `{"locale": "es"}`. The redirect preserves scroll position and unsaved form input. An unlisted language gives a validation error on `locale`.

Use `on_locale_changed` to save a signed-in user's preference across browsers. A failed save leaves the browser's choice intact. On success, the browser keeps `halogen_locale` under the panel's path for 400 days.

Without a resolver the panel reads that cookie before using its default. In a resolver, read `halogen::i18n::chosen_locale` where the browser's choice should take precedence.

With fewer than two languages Halogen omits the switcher and its route. Include the default in the list and supply messages for each additional language. Here the default is Spanish and French has no catalog.

```text
the user menu's locale `fr` has no messages: add them with `Panel::translations("fr", ..)`
the panel's locales ["en", "fr"] leave out its own locale `es`: add it to `Panel::locales`
```

## Declare application labels [#label-your-own-fields-from-a-catalog]

Keep labels such as **In stock** in an application catalog. Derive `halogen::i18n::Catalog` on an enum of unit variants. In `#[catalog(..)]` supply JSON for each language. The derive maps `LowStock` to `low_stock`. Use `#[key("in_stock")]` when the variant name differs from the key.

Shop passes `ShopText::Stock` to the stock column. A setter that takes `impl Into<Label>` accepts the typed key or a string.

::include[../../../rust/examples/shop/docs/panels/src/languages.rs#panels/languages/9]{meta='title="src/admin/resources/products.rs"'}

The panel resolves labels when it builds the page for a request. Use catalog keys for field names, validation messages, headings, tooltips, modal text, empty states and search prompts.

- Translate values and option groups with `HasLabel` and `#[label(ShopText::LowStock)]` on enum variants.
- Give pages, clusters and navigation groups translated titles. A tab or step keeps its English label as its URL key.
- Pass `Text::markdown(ShopText::ImportedHint)` for Markdown in helper text, hints and text slots.

Halogen derives plurals and title case from English words. When a model label comes from a catalog, supply `plural_model_label` and `navigation_label` too. Omitting the plural gives this compiler error.

```text
a model label from a catalog derives no plural: give `plural_model_label` too
```

Bring the `Catalog` trait into scope. Use `message_count` for a quantity or `message_with` for replacements without a count. Shop selects the stock warning and fills `:count` with the quantity.

::include[../../../rust/examples/shop/docs/panels/src/languages.rs#panels/languages/10]{meta='title="src/admin/widgets/low_stock.rs"'}

To defer translation until the request, pass `Label::count` or `Label::with` to a setter.

## Name your columns [#name-your-columns]

A column such as `first_name` reads **First name** by default. Set `validation.attributes.<column>` in the interface translations to name it throughout the panel. Shop gives its Spanish product fields the labels **Nombre**, **Precio** and **Existencias**.

::include[../../../rust/examples/shop/docs/panels/src/languages.rs#panels/languages/12]{meta='title="src/admin/mod.rs"'}

Halogen capitalizes the first letter for labels. Validation uses the name as written. Until you translate `validation.required`, leaving the name empty gives “The nombre field is required.”

An explicit label wins. The map also supplies names for table headers, entries, filters, query rules, groups, exports, imports and search prompts. Jobs use the same names. The boot check accepts any `validation.attributes.*` key. Unused names have no effect.

## Register every used catalog

Register the application catalog on each panel that uses its labels. Shop calls `catalog::<ShopText>()` on its English and Spanish panel.

::include[../../../rust/examples/shop/docs/panels/src/languages.rs#panels/languages/11]{meta='title="src/admin/mod.rs"'}

Supply English and each language you configure with `Panel::locale`, `Panel::locales` or `Panel::translations`, in the catalog or with `catalog_translations`. Shop can leave Vietnamese out of its application catalog until it configures that language.

At boot Halogen checks every language the catalog supplies, including those the panel never offers. Each declared key needs a message or a counted message's `.other` form. An undeclared key also fails the check. A missing message identifies the catalog, language and key.

```text
the `ShopText` catalog's `es` messages lack `low_stock`
```

The same check covers each language a [plugin](../plugins/build.md#give-the-elements-words-in-each-locale) supplies. Third-party plugins must include English and may omit other languages. A missing language falls back to English.

#### Translate a plugin's catalog

To supply Spanish for a plugin, embed its translations from a file such as `lang/vendor/stock-alerts/es.json` with `include_str!`. Call `catalog_translations::<StockAlertsText>("es", json)` on the panel, which names the plugin's exported catalog enum. You can also reword individual messages in a language the plugin supplies.

The panel uses your wording first for labels, counts and `message` calls. Its requests, its HTTP API and MCP calls, and the jobs they queue share these overrides. Another panel keeps the plugin's own words. A misspelt key in an override, or an override of a catalog that no plugin or call of yours registers, stops boot.

```text
the `stock-alerts` plugin: the panel's `es` translations of the `StockAlertsText` catalog name keys that it doesn't declare: `downlod`
```

## See also

- [Customize the user menu](user-menu.md) (how-to)
- [Configure time zones and formatting](time-zones.md) (how-to)
- [Message catalog and translation keys](../../shared/catalog.md) (reference)
- [Test pages and widgets](../testing/pages-and-widgets.md) (testing)
