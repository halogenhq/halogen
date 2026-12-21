---
title: Languages and time zones
description: Choose the interface language, translate application labels and display timestamps and amounts in the reader's conventions.
type: how-to
related:
  - shared/catalog
  - panels/navigation
  - forms/translatable-fields
  - forms/date-time-picker
filament: Localization
api:
  rust: halogen::Panel
  go: halogenhq.dev/halogen.Panel
---

Set the panel's language to `vi` for Vietnamese or supply a catalog for another language, such as Spanish.

::include[../../rust/examples/shop/docs/panels/src/languages.rs#panels/languages/1]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/languages/spanish/panel.go#panels/languages/1]{meta='title="admin/panel.go"'}

| Option | Rust | Go | Does |
|---|---|---|---|
| Interface | `locale`, `locale_with` | `Locale`, `LocaleFunc` | Chooses a default or resolves each request. |
| Messages | `translations` | `Translations` | Adds or overrides interface messages. |
| Menu | `locales` | `Locales` | Lists languages in display order. |
| Preference | `on_locale_changed` | `OnLocaleChanged` | Saves a signed-in user's choice. |
| Recipient | `preferred_locale_with` | `PreferredLocaleFunc` | Selects a recipient's notification language. |
| Application labels | `catalog`, `catalog_translations` | `Catalog`, `CatalogTranslations` | Registers typed labels and overrides. |
| Record content | `content_locale`, `translation_driver` | `ContentLocale`, `TranslationDriver` | Names editable languages and selects [translation storage](../rust/forms/translatable-fields.md). |
| Display zone | `timezone`, `timezone_with` | `Timezone`, `TimezoneFunc` | Chooses a fixed zone or a user's preference. |
| Number and date formats | `formatting_locale`, `formatting_locale_with` | `FormattingLocale`, `FormattingLocaleFunc` | Sets regional conventions independently of the interface. |

## Load an interface catalog

English is the default. Both `en` and `vi` ship with the panel. Use [catalog keys](../shared/catalog.md) and preserve placeholders such as `:count`. Supply the plural forms your language uses. Boot rejects an unknown key or a default language without messages. Missing translations fall back to English.

Set `layout.direction` to `rtl` for right-to-left text. Direction applies to the whole shell.

::include[../../rust/examples/shop/docs/panels/src/languages.rs#panels/languages/3]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/languages/arabic/panel.go#panels/languages/3]{meta='title="admin/panel.go"'}

### Override individual messages [#reword-english-messages]

Override only the keys whose wording changes.

::include[../../rust/examples/shop/docs/panels/src/languages.rs#panels/languages/4]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/languages/english/panel.go#panels/languages/4]{meta='title="admin/panel.go"'}

### Name your columns

Use `validation.attributes.<column>` to give a column the same label throughout the panel.

::include[../../rust/examples/shop/docs/panels/src/languages.rs#panels/languages/12]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/languages/columns/panel.go#panels/languages/12]{meta='title="admin/panel.go"'}

## Select the request language

The resolver receives the request and a user who may be absent. Try the saved preference before the browser header. Halogen looks for the exact tag, then the base language, then the panel default. For example, `vi-VN` can use `vi`.

::include[../../rust/examples/shop/docs/panels/src/languages.rs#panels/languages/6]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/languages/request/panel.go#panels/languages/6]{meta='title="admin/panel.go"'}

List at least two languages to show the switcher. Include the default and provide messages for every choice. Switching preserves unsaved input.

::include[../../rust/examples/shop/docs/panels/src/languages.rs#panels/languages/7]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/languages/choice/panel.go#panels/languages/7]{meta='title="admin/panel.go"'}

Without a resolver the panel reads its language cookie before the default. In your resolver, call :rust[`chosen_locale`]:go[`i18n.ChosenLocale`] where you want that choice to take precedence.

## Translate application labels [#label-your-own-fields-from-a-catalog]

Supply typed keys for words that belong to Shop. Pass labels to builders so the request can resolve their text.

:::rust
Use `Label::with` for substitutions or `Label::count` for a plural that resolves when the page renders.
:::

:::go
Use `Label`, `LabelWith` or `LabelCount` on the catalog to defer translation until the request.
:::

::include[../../rust/examples/shop/docs/panels/src/languages.rs#panels/languages/9]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/panels/languages/catalog/products.go#panels/languages/9]{meta='title="admin/products.go"'}

For a message in application code, use :rust[`message`, `message_with` or `message_count`]:go[`Message`, `MessageWith` or `MessageCount`] for plain text, substitutions or a plural.

::include[../../rust/examples/shop/docs/panels/src/languages.rs#panels/languages/10]{meta='title="src/admin/widgets/low_stock.rs"'}

::include[../../go/examples/shop/docs/panels/languages/catalog/low_stock.go#panels/languages/10]{meta='title="admin/widgets/low_stock.go"'}

### Register every used catalog

Register each catalog on the panel. Give a translated model label an explicit plural and navigation label with :rust[`plural_model_label` and `navigation_label`]:go[`PluralModelLabel` and `NavigationLabel`]. Boot checks the keys of each language a catalog supplies.

### Translate a plugin’s catalog [#translate-a-plugins-catalog]

A plugin needs English. Other languages can fall back to it. Use :rust[`catalog_translations`]:go[`CatalogTranslations`] to override the plugin’s wording.

::include[../../rust/examples/shop/docs/panels/src/languages.rs#panels/languages/11]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/languages/catalog/panel.go#panels/languages/11]{meta='title="admin/panel.go"'}

## Time zones

Timestamps use UTC unless you supply an IANA zone. Boot rejects an invalid fixed zone.

::include[../../rust/examples/shop/docs/panels/src/languages.rs#panels/languages/time-zones-1]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/languages/time-zones/admin/panel.go#panels/languages/time-zones-1]{meta='title="admin/panel.go"'}

A guest or a user without a valid preference gets the panel zone.

::include[../../rust/examples/shop/docs/panels/src/languages.rs#panels/languages/time-zones-2]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/languages/time-zones/preference/panel.go#panels/languages/time-zones-2]{meta='title="admin/panel.go"'}

Set the zone on a picker and its matching column when everyone should read the same store time. This leaves the stored instant unchanged. Date-only and time-only values keep their own types.

::include[../../rust/examples/shop/docs/panels/src/languages.rs#panels/languages/time-zones-3]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/panels/languages/time-zones/picker/orders.go#panels/languages/time-zones-3]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/panels/src/languages.rs#panels/languages/time-zones-4]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/panels/languages/time-zones/column/orders.go#panels/languages/time-zones-4]{meta='title="admin/orders.go"'}

Read the request’s zone with :rust[`halogen::i18n::timezone()`]:go[`i18n.Timezone(ctx)`] when grouping orders by local day.

::include[../../rust/examples/shop/docs/panels/src/languages.rs#panels/languages/time-zones-5]{meta='title="src/admin/widgets/orders_by_day.rs"'}

::include[../../go/examples/shop/docs/panels/languages/time-zones/widgets/orders_by_day.go#panels/languages/time-zones-5]{meta='title="widgets/orders_by_day.go"'}

## Format amounts [#write-numbers-in-the-readers-locale]

Use a BCP 47 tag such as `es-ES` for the formatting locale. An invalid or missing resolver result falls back to the fixed formatting locale, then the interface language. Read the result with :rust[`halogen::i18n::formatting_locale()`]:go[`i18n.FormattingLocale(ctx)`].

::include[../../rust/examples/shop/docs/panels/src/languages.rs#panels/languages/time-zones-6]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/languages/time-zones/formatting/panel.go#panels/languages/time-zones-6]{meta='title="admin/panel.go"'}

Keep the currency explicit. A Spanish number format can still display an order in US dollars.

::include[../../rust/examples/shop/docs/panels/src/languages.rs#panels/languages/time-zones-7]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/panels/languages/time-zones/money/orders.go#panels/languages/time-zones-7]{meta='title="admin/orders.go"'}
