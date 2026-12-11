---
title: "Translate a panel"
description: Load translated interface messages and typed application labels, then choose a locale for each request.
type: how-to
related:
  - panels/languages
  - panels/time-zones
  - forms/field-basics
  - panels/multiple-panels
  - forms/field-basics
prerequisites:
  - panels
filament: Localization
---

Serve the store's panel in the user's language while keeping interface messages and application labels checked. Configure a [panel](index.md) before registering translations.

## Load an interface catalog

`Panel::translations` accepts a flat JSON object of keys and strings:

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

English lives in `packages/core/lang/en.json`; CI copies it into `rust/halogen/resources/lang/en.json` for the published crate. A missing translated key falls back to English. To translate every message, copy the core catalog and translate its values. [Catalog reference](../../shared/catalog.md) describes placeholders and plural categories.

Invalid locale tags, non-string values and unknown keys fail boot:

```text
the `es` translations name messages that Halogen doesn't have: `resources.creado`
```

## Set the reading direction

Use the `layout.direction` message for right-to-left layout:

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

The example changes direction while other messages retain English fallbacks. Each request sets the document's language and direction. Custom components should use logical spacing and start/end alignment so they follow the same layout.

## Reword English messages

Register an English override for selected messages:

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

Unmentioned entries retain their defaults. A fixed default locale needs registered messages; otherwise boot reports:

```text
the panel's locale `es` has no messages: add them with `Panel::translations("es", ..)`
```

## Select the request’s language

Resolve a stored preference or request header with `locale_with`:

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
        .locale_with(|request: &Request, user: Option<&User>| {
            if let Some(locale) = user.and_then(|user| user.locale.clone()) {
                return Some(locale);
            }
            let language = request.header("accept-language")?.split([',', ';']).next()?;
            Some(language.trim().to_owned())
        })
}
# fn main() {}
```

The resolver takes `&Request` and `Option<&User>` and returns `Option<String>`. Missing or unsupported values use the panel default. Regional tags can use a language catalog, such as `es-MX` reading `es`. The locale follows request context into dispatched jobs.

## Declare application labels [#label-your-own-fields-from-a-catalog]

Derive `Catalog` for typed application keys:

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

Keys follow the contract's word-splitting rule and snake-case spelling; `LowStock` gives `low_stock`. `#[key("in_stock")]` declares a different key. Labels resolve in the request's locale. Use interpolation for a dynamic value:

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

## Register every used catalog

Each panel using these labels registers the enum:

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

Boot requires every declared key in English and each panel locale, and rejects messages for undeclared keys. Missing messages name the catalog, locale and key:

```text
the `ShopText` catalog's `es` messages lack `low_stock`
```

Interface partial translations have English fallbacks; an application's registered catalog must be complete for its declared keys. Keep that distinction when adding a locale.


## See also

- How-to: [Configure time zones and formatting](time-zones.md)
- Explanation: [The schema and renderers](../concepts/schema-and-renderers.md)
- Testing: [Test pages and widgets](../testing/pages-and-widgets.md)
