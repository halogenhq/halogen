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

Translate the interface and application labels for each member of your team.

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

Halogen embeds English under `en`. Catalogs are flat JSON objects of message keys and strings. Missing translated keys fall back individually to English, so partial catalogs render. For a full translation, copy [Halogen's English catalog](https://github.com/halogenhq/halogen/blob/main/crates/halogen/resources/lang/en.json), translate its values and load it with `.translations("es", include_str!("../../lang/halogen/es.json"))`.

Messages interpolate named values such as `:count`. Count-dependent messages use the locale's CLDR plural categories, such as `.one` and `.other`; the renderer selects them with `Intl.PluralRules`. [Translation keys](../reference/translation-keys.md) lists the interface messages.

Invalid locale tags, JSON that isn't an object of strings, and unknown keys fail boot. A misspelled key reports:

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

The example changes direction while retaining English fallbacks. Translate the rest of the catalog for an Arabic interface. Each request sets `<html lang dir>` from its chosen locale.

The sidebar moves to inline start, menus align with their triggers, directional icons mirror, and sliders, toasts and page content follow the same direction. Use logical spacing and positioning, such as `ms`, `me`, `ps`, `pe`, `start` and `end`, in custom components and [themes](../extending/themes.md).

## Reword Halogen's English

Override selected English messages with the same method:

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

All other messages retain their defaults. This includes tenant, account and error messages; for example, `tenancy.waiting` describes an account without a tenant. [Error pages and breadcrumbs](errors-and-breadcrumbs.md) covers error wording.

## Choose the locale per request

`locale` defaults to `en`. A selected default needs a registered message catalog:

```text
the panel's locale `es` has no messages: add them with `Panel::translations("es", ..)`
```

Use `locale_using` to prefer a user's stored language and then a request header:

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

The resolver returns `Option<String>`. `None` or an unavailable locale falls back to the panel default. Regional tags can use their language catalog, so `es-MX` can read `es`.

Each panel has its own catalogs and default; [Run several panels](multiple-panels.md) describes separate audiences. Request locale enters hidden context and follows dispatched jobs, including queued exports. It also supplies number and date formatting unless a formatting override selects another locale; see [Time zones and formatting](time-zones.md).

## Label your own fields from a catalog

Declare application message keys as an enum deriving `Catalog`:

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

Variant names become snake_case keys unless `#[key("…")]` overrides them. Each locale supplies a flat JSON object, either inline or through `include_str!`. Builders accept variants for fields, columns, filters, table tabs, entries, export columns and action labels.

The key resolves in the request locale with an English fallback. Use `Display` or `message()` to read it in your code, and `message_with` to interpolate values:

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

Register application catalogs on every panel that uses them:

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

Boot checks compare each catalog with `en` and the locales registered through `translations`. They reject absent locales, missing messages and keys absent from the enum. For example:

```text
the `ShopText` catalog's `es` messages lack `low_stock`
```

## What stays as written

Literal builder labels aren't translated. Neither are constant macro labels, cluster titles, dashboard or custom page titles, or per-panel navigation labels. Records retain their stored text.

Laravel for Rust supplies validation messages in English. Policy denials and application error messages pass through unchanged. Translate those in your application code where needed.

## See also

- Concept: [Accessibility](accessibility.md)
- Reference: [Field basics](../forms/field-basics.md)
- Reference: [Translation keys](../reference/translation-keys.md)
