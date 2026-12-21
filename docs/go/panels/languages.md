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

Set `.Locale("vi")` on the panel to show the interface in Vietnamese. After a save, the confirmation reads **Đã lưu.** English (`en`) is the default and the fallback.

Halogen embeds the [English](https://github.com/halogenhq/halogen/blob/main/packages/core/lang/en.json) and [Vietnamese](https://github.com/halogenhq/halogen/blob/main/packages/core/lang/vi.json) catalogs. Official plugins supply both languages too. To let readers switch between them, add `.Locales("en", "vi")`. Neither interface language requires a translation file from your application.

## Load an interface catalog

For another language, pass a BCP 47 tag and a flat JSON object to `Translations`. Pass a byte slice or embed a file with `//go:embed`. Shop adds Spanish and selects it with `Locale`. A create shows **Creado.** and a login that hits the rate limit shows the wait time in Spanish.

::include[../../../go/examples/shop/docs/panels/languages/spanish/panel.go#panels/languages/1]{meta='title="admin/panel.go"'}

Use the [English keys](../../shared/catalog.md#format) and keep placeholders such as `:count`. Supply the [plural forms](../../shared/catalog.md#placeholders-and-plurals) your language uses. Spanish distinguishes `.one` and `.other`. Vietnamese uses `.other` for every count.

Translate the interface in stages if you like. Missing messages fall back to English. Include `validation.*` for field errors and forms such as login, saved views and discussions.

Tags ignore case and accept `pt_BR` for `pt-BR`. The boot check rejects malformed tags, invalid catalogs and unknown keys. In this example, replace `resources.creado` with `resources.created`.

```text
halogen: the admin panel: the es translations name messages that Halogen doesn't have: "resources.creado"
```

## Set the reading direction

Set `layout.direction` to `rtl` for right-to-left text. Both built-in catalogs use `ltr`. This panel selects Arabic and changes direction while keeping English for the other messages.

::include[../../../go/examples/shop/docs/panels/languages/arabic/panel.go#panels/languages/3]{meta='title="admin/panel.go"'}

Halogen writes `lang` and `dir` on the document for each request. Use logical spacing and align components to the start or end so they follow that direction.

## Override individual messages [#reword-english-messages]

Pass only the keys you want to change. For example, supply this object to `Translations("vi", data)` to change the create confirmation. The save confirmation stays **Đã lưu.**

```json
{
  "resources.created": "Đã thêm."
}
```

Shop overrides the English confirmation with **Saved to the shop.** The same text appears in languages that fall back to English for this key.

::include[../../../go/examples/shop/docs/panels/languages/english/panel.go#panels/languages/4]{meta='title="admin/panel.go"'}

The browser caches [one module per locale](../../shared/catalog.md#the-catalogs-module). Its URL changes with its messages. Read the merged text with [`useTranslator`](../../shared/javascript-react.md#hooks) in a component or core's `translator` in a layout.

## Select the request's language

Use `Locale` for a fixed default. Selecting Spanish without supplying its messages stops the panel at boot.

```text
halogen: the admin panel: the panel's locale "es" has no messages: add them with Translations("es", ...)
```

Use `LocaleFunc` to decide for each request. Shop checks the user's preference first. For a guest or a user without a preference, it reads the first language in `Accept-Language`.

::include[../../../go/examples/shop/docs/panels/languages/request/panel.go#panels/languages/6]{meta='title="admin/panel.go"'}

The function takes a `*web.Request` and a user, or `nil` for a guest. Return a tag and an error. An empty tag with `nil` selects the default. Halogen tries the exact tag, then its language, then the panel default. For example, `vi-VN` resolves to `vi`.

Read the active language with `i18n.Locale(ctx)`. Jobs inherit it from the request. Without a locale the result is `en`. Use `PreferredLocaleFunc` for a [notification sent outside the recipient's request](../notifications/database.md#send-a-notification-to-a-user).

[Number and date formatting](time-zones.md#write-numbers-in-the-readers-locale) follows the request language unless you override it. A [translatable field](../../forms/translatable-fields.md#name-the-panels-content-locales) has its own content locales. For example, `ContentLocale("vi", "Tiếng Việt")` lets an editor write Vietnamese in an English panel.

## Offer a choice of languages

List the languages in menu order with `Locales`. The [user menu](user-menu.md) shows each name in its own language. Shop offers **English** and **Español**.

::include[../../../go/examples/shop/docs/panels/languages/choice/panel.go#panels/languages/7]{meta='title="admin/panel.go"'}

Selecting **Español** sends `PUT {panel}/locale` with `{"locale": "es"}`. The redirect preserves scroll position and unsaved form input. An unlisted language gives a validation error on `locale`.

Use `OnLocaleChanged` to save a signed-in user's preference across browsers. A failed save leaves the browser's choice intact. On success, the browser keeps `halogen_locale` under the panel's path for 400 days.

Without a resolver the panel reads that cookie before using its default. In a resolver, read `i18n.ChosenLocale` where the browser's choice should take precedence.

With fewer than two languages Halogen omits the switcher and its route. Include the default in the list and supply messages for each additional language. Here the default is Spanish and French has no catalog.

```text
halogen: the admin panel: the user menu's locale "fr" has no messages: add them with Translations("fr", ...)
halogen: the admin panel: the panel's locales ["en" "fr"] leave out its own locale "es": add it to Locales
```

## Declare application labels [#label-your-own-fields-from-a-catalog]

Keep labels such as **In stock** in an application catalog. Define a string type for the keys and pass its constants to `i18n.NewCatalog`. The catalog name separates Shop's keys from Halogen's. Call `Messages` once for each language.

Shop passes `Text.Label(ShopTextInStock)` to the stock column. A setter that takes `i18n.Words` accepts an `i18n.Label` or a string. Read a key directly with `Text.Message(ctx, key)`.

::include[../../../go/examples/shop/docs/panels/languages/catalog/products.go#panels/languages/9]{meta='title="admin/products.go"'}

The panel resolves labels when it builds the page for a request. Use catalog keys for field names, validation messages, headings, tooltips, modal text, empty states and search prompts.

- Translate values and option groups with `table.ValueLabel`, `EnumOptions` and `form.NewOptionGroup`.
- Give pages, clusters and navigation groups translated titles. A tab or step keeps its English label as its URL key.
- Pass `form.Markdown(Text.Label(ShopTextImportedHint))` for Markdown in helper text, hints and text slots.

Halogen derives plurals and title case from English words. When a model label comes from a catalog, supply `PluralModelLabel` and `NavigationLabel` too. Omitting the plural gives this boot error.

```text
its model label from a catalog derives no plural: give PluralModelLabel too
```

Use `MessageCount` for a quantity or `MessageWith` for replacements without a count. Shop selects the stock warning and fills `:count` with the quantity.

::include[../../../go/examples/shop/docs/panels/languages/catalog/low_stock.go#panels/languages/10]{meta='title="admin/widgets/low_stock.go"'}

To defer translation until the request, pass `LabelCount` or `LabelWith` to a setter.

## Name your columns [#name-your-columns]

A column such as `first_name` reads **First name** by default. Set `validation.attributes.<column>` in the interface translations to name it throughout the panel. Shop gives its Spanish product fields the labels **Nombre**, **Precio** and **Existencias**.

::include[../../../go/examples/shop/docs/panels/languages/columns/panel.go#panels/languages/12]{meta='title="admin/panel.go"'}

Halogen capitalizes the first letter for labels. Validation uses the name as written. Until you translate `validation.required`, leaving the name empty gives “The nombre field is required.”

An explicit label wins. The map also supplies names for table headers, entries, filters, query rules, groups, exports, imports and search prompts. Jobs use the same names. The boot check accepts any `validation.attributes.*` key. Unused names have no effect.

## Register every used catalog

Register the application catalog on each panel that uses its labels. Shop calls `Catalog(Text)` on its English and Spanish panel.

::include[../../../go/examples/shop/docs/panels/languages/catalog/panel.go#panels/languages/11]{meta='title="admin/panel.go"'}

Supply English and each language you configure with `Locale`, `Locales` or `Translations`. Shop can leave Vietnamese out of its application catalog until it configures that language.

At boot Halogen checks every language the catalog supplies, including those the panel never offers. Each declared key needs a message or a counted message's `.other` form. An undeclared key also fails the check. A missing message identifies the catalog, language and key.

```text
halogen: the admin panel: the shop catalog's es messages lack "low_stock"
```

The same check covers each language a [plugin](../plugins/build.md#give-the-elements-words-in-each-locale) supplies. Third-party plugins must include English and may omit other languages. A missing language falls back to English.

#### Translate a plugin's catalog

To supply Spanish for a plugin, embed its translations from a file such as `lang/vendor/backup/es.json`. Register the catalog and call `CatalogTranslations(backup.Catalog, "es", backupEs)`. You can also reword individual messages in a language the plugin supplies.

The panel uses your wording first for labels, counts and `Message` calls. Requests and queued jobs share these overrides within the panel. A misspelt key in an override stops boot.

```text
halogen: the admin panel: the panel's vi translations of the backup catalog name keys that it doesn't declare: "backup_now"
```

## See also

- [Customize the user menu](user-menu.md) (how-to)
- [Configure time zones and formatting](time-zones.md) (how-to)
- [Message catalog and translation keys](../../shared/catalog.md) (reference)
- [Test pages and widgets](../testing/pages-and-widgets.md) (testing)
