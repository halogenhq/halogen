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

Serve the store's panel in its staff's languages, with Halogen's interface messages and Shop's own labels checked as the app starts. Configure a [panel](index.md) before you register its translations.

## Load an interface catalog

`Panel::translations` takes a locale's BCP 47 tag and a flat JSON object from keys of Halogen's catalog to messages:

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

Halogen's English catalog is `packages/core/lang/en.json`, which the published crate embeds. A key that a locale leaves out shows its English message, so you can translate the messages your staff meet first. To translate every message, copy the English catalog and translate its values. The [catalog reference](../../shared/catalog.md) describes placeholders and plural categories.

An invalid locale tag, a value that isn't a string and a key that Halogen has no message for each fail the boot:

```text
the `es` translations name messages that Halogen doesn't have: `resources.creado`
```

## Set the reading direction

The `layout.direction` message sets the panel's direction, `ltr` or `rtl`:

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

This panel reads right to left while its other messages fall back to English. Each page sets `<html lang dir>` from its request's locale. Your own components follow the same layout when they use logical spacing and start and end alignment.

## Reword English messages

Register `en` messages to replace some of Halogen's:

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

The messages you leave out keep their defaults. A panel's fixed locale needs messages of its own, or the boot reports:

```text
the panel's locale `es` has no messages: add them with `Panel::translations("es", ..)`
```

## Select the request's language

`locale_with` picks each request's locale, such as from the user's stored preference or the browser's `Accept-Language` header:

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

The closure takes `&Request` and `Option<&User>` and returns `Option<String>`. `None`, or a locale without messages, gives the panel's own [`locale`](https://docs.rs/halogen/latest/halogen/struct.Panel.html#method.locale). A regional tag takes its language's messages, as `es-MX` reads `es`. The locale follows the request into the jobs it dispatches.

## Offer a choice of languages

`Panel::locales` lists the languages that the [user menu](user-menu.md) offers, in their order, each named in its own language, as **English** and **Español**. Choosing one switches the page in place: the visit keeps the page, its scroll position and a form's unsaved input. The browser keeps the choice for 400 days in the `halogen_locale` cookie, scoped to the panel's path, and a logged-in user's choice goes to `on_locale_changed`, which saves it with their settings:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use halogen::Panel;
use halogen::i18n::chosen_locale;
use halogen_react::React;
use laravel::http::Request;

use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .translations("es", r#"{ "resources.created": "Creado." }"#)
        .locales(["en", "es"])
        // The user's saved choice, or else the one this browser keeps.
        .locale_with(|request: &Request, user: Option<&User>| {
            user.and_then(|user| user.locale.clone())
                .or_else(|| chosen_locale(request))
        })
        .on_locale_changed(|user: &User, locale| {
            Box::pin(async move {
                User::query()
                    .filter(User::id.eq(user.id))
                    .update()
                    .locale(locale.to_owned())
                    .await?;
                Ok(())
            })
        })
}
# fn main() {}
```

The choice is read back through `locale_with`, so your closure decides which wins: the user's saved setting, which follows them to another browser, or the browser's, which [`halogen::i18n::chosen_locale`](https://docs.rs/halogen/latest/halogen/i18n/fn.chosen_locale.html) reads. A panel without `locale_with` reads the cookie, then falls back to its own locale.

The menu sends `PUT {panel}/locale` with `{ "locale": "es" }`, and the panel answers with a redirect back to the page. A locale that the panel doesn't offer is invalid input on `locale`, and saves nothing. A panel with one locale, or none listed, shows no choice and has no such route.

Each listed locale is a BCP 47 tag with messages, and the list holds the panel's own locale, so that the menu always marks one. The boot reports a locale without messages and a list that leaves out the panel's own:

```text
the user menu's locale `fr` has no messages: add them with `Panel::translations("fr", ..)`
the panel's locales ["en", "fr"] leave out its own locale `es`: add it to `Panel::locales`
```

## Declare application labels [#label-your-own-fields-from-a-catalog]

Derive `Catalog` for the keys of your own labels:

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

A variant's key follows the contract's word-splitting rule in snake case, so `LowStock` gives `low_stock`, and `#[key("in_stock")]` declares another. Labels resolve in the request's locale.

Every label that Halogen shows takes a key where it takes words: a builder's `label`, a resource's `model_label`, `plural_model_label` and `navigation_label`, a page's `title` and `navigation_label`, a panel's `PageOptions::title` and `navigation_label` for a page, a `NavigationItem`'s label, a badge's tooltip and a `#[derive(HasLabel)]` variant's `#[label(ShopText::Pending)]`. Halogen pluralizes and title-cases English words alone, so a model label from a catalog needs its plural, and a plural from one its navigation label; the resource macro names the one that's missing.

A message with a value takes it as a placeholder:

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

Each panel that shows these labels registers the enum:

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

The boot requires a message for every declared key in English and in each of the panel's locales, and refuses messages for keys the enum doesn't declare. A missing message names the catalog, the locale and the key:

```text
the `ShopText` catalog's `es` messages lack `low_stock`
```

Halogen's interface messages fall back to English key by key, while your registered catalog is complete for every key it declares. So a locale you add to `locales` may have partial interface messages, and needs every catalog message.

## See also

- Reference: [User menu](user-menu.md)
- How-to: [Configure time zones and formatting](time-zones.md)
- Reference: [Catalog](../../shared/catalog.md)
- Explanation: [The schema and renderers](../concepts/schema-and-renderers.md)
- Testing: [Test pages and widgets](../testing/pages-and-widgets.md)
