---
title: Translate a panel
description: Choose panel and per-user languages, translate interface messages, and label fields with typed catalogs checked at boot.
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

Translate the interface and your application's labels for each member of your team.

Before you start: configure a panel as described in [Panels](index.md).

## Add a language

Add interface messages with `Panel::translations(locale, json)` and select a default locale:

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
                "auth.throttled.one": "Reinténtalo en :count segundo.",
                "auth.throttled.other": "Reinténtalo en :count segundos."
            }"#,
        )
        .locale("es")
}
# fn main() {}
```

Halogen embeds English under `en`. A catalog is a flat JSON object of message keys and strings. Each key missing from a translation falls back to English on its own, so a partial catalog renders. For a full translation, copy [Halogen's English catalog](https://github.com/halogenhq/halogen/blob/main/rust/halogen/resources/lang/en.json), translate its values and load the result with `.translations("es", include_str!("../../lang/halogen/es.json"))`.

Messages interpolate named values such as `:count`. Messages that depend on a count use the locale's CLDR plural categories, such as `.one` and `.other`, and the renderer selects between them with `Intl.PluralRules`. [Translation keys](../reference/translation-keys.md) lists the interface messages.

An invalid locale tag, JSON that isn't an object of strings, and an unknown key each fail boot. A misspelled key reports:

```text
the `es` translations name messages that Halogen doesn't have: `resources.creado`
```

## Lay out the panel right to left

Set `layout.direction` to `rtl` in the language's catalog:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use halogen::Panel;
use halogen_react::React;
use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .translations("ar", r#"{ "layout.direction": "rtl" }"#)
        .locale("ar")
}
# fn main() {}
```

The example changes the direction and keeps the English fallbacks; translate the rest of the catalog for an Arabic interface. Each request sets `<html lang dir>` from its chosen locale.

The sidebar moves to the inline start, menus align with their triggers, directional icons mirror, and sliders, toasts and page content follow the same direction. Use logical spacing and positioning, such as `ms`, `me`, `ps`, `pe`, `start` and `end`, in custom components and [themes](../extending/themes.md).

## Reword Halogen's English

Override chosen English messages with the same method:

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

Every other message keeps its default, tenant, account and error messages included; `tenancy.waiting`, for example, describes an account without a tenant. [Error pages and breadcrumbs](errors-and-breadcrumbs.md) covers error wording.

## Choose the locale per request

`locale` defaults to `en`. A chosen default needs a registered message catalog:

```text
the panel's locale `es` has no messages: add them with `Panel::translations("es", ..)`
```

Use `locale_using` to prefer a user's stored language, then a request header:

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

The resolver returns `Option<String>`. `None` or a locale with no catalog falls back to the panel's default. A regional tag can use its language's catalog, so `es-MX` reads `es`.

Each panel has its own catalogs and default; [Run several panels](multiple-panels.md) describes separate audiences. The request's locale enters the hidden context and follows dispatched jobs, queued exports included. It also drives number and date formatting unless a formatting override selects another locale; see [Time zones and formatting](time-zones.md).

## Label your own fields from a catalog

Declare your application's message keys as an enum that derives `Catalog`:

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

Variant names become snake_case keys unless `#[key("…")]` overrides them. Each locale supplies a flat JSON object, inline or through `include_str!`. Builders accept variants as the labels of fields, columns, filters, table tabs, entries, export columns and actions.

The key resolves in the request's locale with an English fallback. Use `Display` or `message()` to read it in your code, and `message_with` to interpolate values:

```rust,standalone_crate {title="src/admin/widgets/low_stock.rs"}
# use app::*;
# use halogen::i18n::Catalog;
# #[derive(Clone, Copy, Catalog)]
# #[catalog(
#     en = r#"{ "low_stock": ":count left" }"#,
#     es = r#"{ "low_stock": "Quedan :count" }"#,
# )]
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

Register an application catalog on every panel that uses it:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
# use halogen::i18n::Catalog;
# use halogen::Panel;
# use halogen_react::React;
# use crate::models::User;
# use crate::policies::AdminPolicy;
# #[derive(Clone, Copy, Catalog)]
# #[catalog(
#     en = r#"{ "in_stock": "In stock" }"#,
#     es = r#"{ "in_stock": "En existencias" }"#,
# )]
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

Boot checks compare each catalog with `en` and with the locales registered through `translations`. They reject a missing locale, a missing message and a key the enum doesn't declare. For example:

```text
the `ShopText` catalog's `es` messages lack `low_stock`
```

## What stays as written

Literal builder labels aren't translated, and neither are constant macro labels, cluster titles, dashboard or custom page titles, or per-panel navigation labels. Records keep their stored text.

Laravel for Rust supplies validation messages in English. Policy denials and application error messages pass through unchanged; translate them in your application code where you need to.

## See also

- Concept: [Accessibility](accessibility.md)
- Reference: [Field basics](../forms/field-basics.md)
- Reference: [Translation keys](../reference/translation-keys.md)
