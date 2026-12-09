---
title: Translate a panel
description: Serve a panel in other languages, per panel or per user, reword Halogen's messages, and label your fields from a catalog the boot checks.
type: how-to
related:
  - reference/translation-keys
  - panels/time-zones
  - panels/accessibility
  - panels/multiple-panels
  - forms/field-basics
prerequisites:
  - panels
filament: Localization
---

Show the panel to each member of the team in their language, with Halogen's own words and yours translated, and the boot checking that every locale has every message.

Before you start: read [Panels](index.md) for the panel builder that these options join.

## Add a language

Halogen's interface speaks English, from its `en` catalog, a flat JSON object from keys to messages, such as `"resources.created": "Created."`. `translations(locale, json)` teaches the panel another locale, with the messages of the keys it translates. Shop's warehouse team in Madrid reads Spanish:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use halogen::Panel;
use halogen_react::React;

use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .translations(
            "es",
            r#"{
                "resources.created": "Creado.",
                "auth.throttled.one": "Demasiados intentos. Inténtalo de nuevo en :count segundo.",
                "auth.throttled.other": "Demasiados intentos. Inténtalo de nuevo en :count segundos."
            }"#,
        )
        .locale("es")
}
# fn main() {}
```

The messages usually live in a file beside your code, as `.translations("es", include_str!("../../lang/halogen/es.json"))`, so the binary embeds them. Copy [Halogen's `en.json`](https://github.com/halogenhq/halogen/blob/main/crates/halogen/resources/lang/en.json) and translate it. [Translation keys](../reference/translation-keys.md) lists every key.

- **A key that the JSON leaves out** falls back to English, key by key, so a partial translation still renders.
- **A message names its values** as `:name`, as `:count` above, which the panel fills in.
- **A message that depends on a count** has a form for each of the locale's CLDR plural categories, under `key.one`, `key.other` and so on, which the renderer picks with `Intl.PluralRules`.
- **`layout.direction`** is `ltr` or `rtl`, and sets `<html dir>`. A right-to-left locale, such as Arabic with `"layout.direction": "rtl"`, mirrors the layout: the sidebar sits at the right, menus align to their trigger's start, and directional icons such as chevrons point the other way.

The panel fails to boot when the locale isn't a language tag, when the JSON isn't an object of strings, and when it names a key that Halogen doesn't have, as a misspelt one does:

```text
the `es` translations name messages that Halogen doesn't have: `resources.creado`
```

## Reword Halogen's English

`translations("en", ..)` rewords some of Halogen's English messages, key by key, and leaves the rest:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
# use halogen::Panel;
# use halogen_react::React;
# use crate::models::User;
# use crate::policies::AdminPolicy;
# pub fn panel() -> Panel<User> {
Panel::new(AdminPolicy::view_panel)
    .renderer::<React>()
    .translations("en", r#"{ "resources.created": "Saved to the shop." }"#)
# }
# fn main() {}
```

The same keys hold the tenant menu's words, the error pages' and the account pages', such as `tenancy.waiting`, which a member of no tenant reads, and `errors.descriptions.forbidden` (see [Error pages and breadcrumbs](errors-and-breadcrumbs.md)).

## Choose the locale per request

`locale("es")` sets the panel's locale, `en` unless set. It needs messages, from Halogen or from `translations`, or the panel fails to boot:

```text
the panel's locale `es` has no messages: add them with `Panel::translations("es", ..)`
```

Each panel has its own locale, so a [second panel](multiple-panels.md) for the warehouse may speak Spanish beside an admin panel in English. `locale_using(|request, user| ..)` chooses a locale for each request instead. Shop keeps each member's language in `User::locale`, and serves a guest, such as on the login page, in the browser's first language:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use halogen::Panel;
use halogen_react::React;
use laravel::http::Request;

use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .translations("es", r#"{ "resources.created": "Creado." }"#)
        .locale_using(|request: &Request, user: Option<&User>| {
            if let Some(locale) = user.and_then(|user| user.locale.clone()) {
                return Some(locale);
            }
            let language = request.header("accept-language")?.split([',', ';']).next()?;
            Some(language.trim().to_owned())
        })
}
# fn main() {}
```

When the closure returns `None`, or a locale without messages, the request gets the panel's locale. A regional tag without messages of its own reads its language's, so `es-MX` reads `es`. The locale is a hidden context value of the request, so the jobs that the request dispatches, such as a queued export, run in it too.

The request's locale also formats the panel's numbers and dates, the buckets of a chart's trend included (see [Time zones and formatting](time-zones.md)).

## Label your own fields from a catalog

Halogen's catalog holds Halogen's own words. The labels in your builders are yours, and a label given as text, such as `label("In stock")`, reads the same in every locale. A panel in several languages keeps your words in a catalog of your own: an enum that derives `halogen::i18n::Catalog`, with a variant for each key, and each locale's messages as a flat JSON object:

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::i18n::Catalog;
use halogen::table::{Table, TextColumn};

use crate::models::Product;

/// The words that Shop's pages show beside Halogen's messages.
#[derive(Clone, Copy, Catalog)]
#[catalog(
    en = r#"{ "in_stock": "In stock", "low_stock": ":count left" }"#,
    es = r#"{ "in_stock": "En existencias", "low_stock": "Quedan :count" }"#,
)]
pub enum ShopText {
    #[key("in_stock")]
    Stock,
    LowStock,
}

fn table(table: Table<Product>) -> Table<Product> {
    table.columns((TextColumn::new(Product::stock).label(ShopText::Stock),))
}
# fn main() {}
```

A variant's key is its name in snake case, `low_stock` for `LowStock`, unless `#[key("..")]` names another. The builders take a variant wherever they take a label, so the compiler checks every key, and the panel renders the message in the request's locale, falling back to `en`. The messages usually live in files, as `en = include_str!("../../lang/shop/en.json")`.

Fields, columns, filters, table tabs, entries, export columns and actions all take a catalog key as their label. Your own code reaches the same messages in the request's locale through a key's `Display` or its `message()`, and `message_with` fills in the `:name` placeholders:

```rust,standalone_crate {title="src/admin/widgets/low_stock.rs"}
# use app::*;
# use halogen::i18n::Catalog;
# #[derive(Clone, Copy, Catalog)]
# #[catalog(en = r#"{ "low_stock": ":count left" }"#)]
# pub enum ShopText {
#     LowStock,
# }
/// "3 left" in English, "Quedan 3" in Spanish.
pub fn low_stock(units: i32) -> String {
    ShopText::LowStock.message_with(&[("count", &units)])
}
# fn main() {}
```

## Register the catalog

`.catalog::<ShopText>()` registers the catalog on the panel, and the boot checks it against the panel's locales, `en` and those that `translations` adds:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
# use halogen::i18n::Catalog;
# use halogen::Panel;
# use halogen_react::React;
# use crate::models::User;
# use crate::policies::AdminPolicy;
# #[derive(Clone, Copy, Catalog)]
# #[catalog(en = r#"{ "in_stock": "In stock" }"#, es = r#"{ "in_stock": "En existencias" }"#)]
# pub enum ShopText {
#     #[key("in_stock")]
#     Stock,
# }
# pub fn panel() -> Panel<User> {
Panel::new(AdminPolicy::view_panel)
    .renderer::<React>()
    .translations("es", r#"{ "resources.created": "Creado." }"#)
    .catalog::<ShopText>()
# }
# fn main() {}
```

The boot fails, naming the catalog and the locale, when the catalog has no messages for one of the panel's locales, when a locale lacks a key's message, and when the messages hold a key that the enum doesn't declare:

```text
the `ShopText` catalog's `es` messages lack `low_stock`
```

## What stays as written

- **Constant labels.** Labels that macros and pages take as constants read the same in every locale: a resource's `model_label`, a cluster's `title`, a dashboard's `TITLE`, a custom page's `TITLE`, and a page's `navigation_label` in another panel.
- **Your data.** Records show what they store. A product's name is the name the team typed.
- **Validation messages.** They come from Laravel for Rust's validation, which has no translations, so they read in English in every locale.
- **Your policies' messages**, such as "Only an admin changes the catalog.", and the messages of your own errors, pass through as you wrote them.

## See also

- Reference: [Translation keys](../reference/translation-keys.md)
- How-to: [Time zones and formatting](time-zones.md)
- Concept: [Accessibility](accessibility.md)
- Reference: [Field basics](../forms/field-basics.md)
