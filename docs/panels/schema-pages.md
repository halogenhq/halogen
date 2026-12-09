---
title: Build a page from fields, tables and widgets
description: Write a page in Rust from fields, entries, a table and widgets, over data you load and save yourself, such as the store's settings.
type: how-to
related:
  - panels/custom-pages
  - forms/layout
  - dashboards-and-widgets/table-widgets
  - actions/placing-actions
  - testing/pages-and-widgets
prerequisites:
  - panels
filament: Custom pages with a schema
---

Give the panel a page that edits no resource's records, such as the store's settings, laid out in Rust with the same fields, entries, layouts, tables and widgets as a resource.

Before you start: the page goes into a panel, which [Panels](index.md) describes, and its form is built as in [Lay out a form](../forms/layout.md).

## Write a settings page

A schema page is an `impl` block under `#[halogen::page]`. Its `components` function lays out a form over the page's data, a struct that derives `halogen::Input`. `mount` loads that data and `submit` saves it. Shop keeps its settings in one row of the `settings` table, which `Setting::current()` reads:

```rust,standalone_crate {title="src/admin/pages/settings.rs"}
# use app::*;
use halogen::form::{Form, Section, TextInput};
use halogen::{ActionResult, Icon, Input};
use laravel::auth::Access;
use laravel::numeric::Decimal;
use serde::{Deserialize, Serialize};

use crate::models::{Setting, User};
use crate::policies::AdminPolicy;

/// What the Settings page edits of the store's settings.
#[derive(Input, Serialize, Deserialize)]
pub struct StoreSettings {
    pub store_name: String,
    pub support_email: String,
    pub free_shipping_threshold: Option<Decimal>,
}

#[halogen::page(policy = AdminPolicy::view_panel, navigation_icon = Icon::Settings)]
impl SettingsPage {
    fn components(form: Form<StoreSettings>) -> Form<StoreSettings> {
        form.components((
            Section::new("Store").aside().schema((
                TextInput::new(StoreSettings::store_name)
                    .required()
                    .max_length(100),
                TextInput::new(StoreSettings::support_email).email().required(),
            )),
            Section::new("Shipping").aside().schema((
                TextInput::new(StoreSettings::free_shipping_threshold)
                    .label("Free shipping from")
                    .prefix("$")
                    .min_value(0.0)
                    .helper_text("Leave it empty when shipping is never free."),
            )),
        ))
    }

    async fn mount(_user: &User) -> laravel::Result<StoreSettings> {
        let setting = Setting::current().await?;
        Ok(StoreSettings {
            store_name: setting.store_name,
            support_email: setting.support_email,
            free_shipping_threshold: setting.free_shipping_threshold,
        })
    }

    /// The whole team reads the settings, and an admin changes them.
    fn authorize_submit(user: &User) -> Access {
        match user.is_admin() {
            true => Access::allow(),
            false => Access::deny("Only an admin changes the store's settings."),
        }
    }

    async fn submit(
        _user: &User,
        settings: StoreSettings,
    ) -> laravel::Result<ActionResult> {
        Setting::current()
            .await?
            .update()
            .store_name(settings.store_name)
            .support_email(settings.support_email)
            .free_shipping_threshold(settings.free_shipping_threshold)
            .await?;
        Ok(ActionResult::none())
    }
}
# fn main() {}
```

The macro declares the unit struct `SettingsPage`. Register it on the panel with `.page::<SettingsPage>()`, and it shows in the sidebar as **Settings**, at `/admin/settings`. Its slug and title come from the type's name without `Page`. `SettingsPage::url()` gives that URL for a navigation item or a notification's link, following the panel's path and the request's tenant.

`submit` receives the data once it passes the fields' rules. Its [`ActionResult`](../actions/results.md) decides what follows: `ActionResult::none()` stays on the page with the toast **Saved.**, a result with a toast of its own shows that toast instead, and a result with a redirect goes there. A client error such as `laravel::abort_with(409, "…")` shows its message in a danger toast and keeps what the user typed.

## Decide who may submit

The macro's `policy` decides who may open the page: a policy method that reads the user and no record. The sidebar shows the page only to those users, and anyone else who opens its URL gets a `403`.

`authorize_submit` decides who of them may also save it. It returns a `bool` or an `Access`, or a `laravel::Result` of either, as a policy method does. In the settings page above, a member of the staff sees the same page and the same values, with the form read-only, no **Save** button, and an alert that reads "Only an admin changes the store's settings." A save that such a user sends anyway, outside the form, gets a `403` with that message, and `submit` never runs.

What each function does, and what the page does without it:

| Function | Does | Without it |
|---|---|---|
| `components(form)` | Lays out the form over the page's data, or over `()` for a page without data. It isn't `async`. | Required |
| `mount(user)` | Loads the data the form opens with. May be `async`. | The fields' defaults |
| `submit(user, data)` | Saves the validated data and returns an `ActionResult`. May be `async`. | The form is read-only |
| `authorize_submit(user)` | Decides who of the page's users may save it. | Everyone who may open the page |
| `title(user, data)`, `subheading(user, data)` | Word the heading and the line under it for the user and the data `mount` gave, which they receive as an `Option`. | The macro's `title`, no subheading |
| `header_actions(actions)` | The actions beside the heading. | None |
| `header_widgets(widgets)`, `footer_widgets(widgets)` | Widgets above and below the content. | None |
| `table()` | A table under the form. | None |
| `navigation_badge(user)` | A badge on the page's item, which loads after the page. May be `async`. | None |

With the panel's `database_transactions()`, `submit` and the page's actions run in a database transaction, so an error in any of them rolls back every query it ran.

A page's form takes the fields a resource's form takes. A field's [form action](../forms/form-actions.md) works as in a resource's form. A [relationship select](../forms/relationship-select.md) and a select whose [options follow another field](../forms/dependent-options.md) load their options from routes of the page's own, and a `unique` rule checks its table as it does on a resource.

## Show a table under the form

`table()` returns a `PageTable`, a table under the page's form. A page without data lays out an empty form over `()`, so the table is the page. Shop's staff reorder what runs low, so a Low stock page lists the products under 10 units, the fewest first:

```rust,standalone_crate {title="src/admin/pages/low_stock.rs"}
# use app::*;
use halogen::form::Form;
use halogen::table::SortDirection;
use halogen::widgets::TableWidget;
use halogen::{Icon, PageTable};

use crate::admin::Department;
use crate::admin::resources::ProductResource;
use crate::models::{Product, ProductPolicy, User};

#[halogen::page(
    policy = ProductPolicy::view_any,
    navigation_icon = Icon::PackageMinus,
    navigation_group = Department::Catalog
)]
impl LowStockPage {
    fn components(form: Form<()>) -> Form<()> {
        form
    }

    fn table() -> PageTable<User> {
        PageTable::resource(
            TableWidget::<ProductResource>::new()
                .columns((Product::name, Product::sku, Product::stock))
                .query(|query| query.filter(Product::stock.lt(10)))
                .default_sort(Product::stock, SortDirection::Asc),
        )
    }
}
# fn main() {}
```

`PageTable::resource` shows the resource's records in the resource's own table, narrowed as a [table widget](../dashboards-and-widgets/table-widgets.md) narrows them. Each row keeps its link to the record's edit page and the resource's row actions. A user whom the resource's policy doesn't let list its records sees the page without the table, as a widget they may not view is left out. The page's own `policy` decides who opens it, here everyone who reads the catalog.

`PageTable::source(source, table)` shows rows that come from elsewhere, such as a report from a payment provider's API, through a [`TableSource`](../tables/client-side.md). Those rows have no record pages and no row actions. The panel won't boot when the table sorts, searches or filters in a way the source doesn't offer.

The table keeps its search, sort, filters and page in the query string under `table`, as `table[page]=2`, apart from the page's form, and a change to any of them reloads the table alone.

## Add actions and widgets to the header

`header_actions` lists the actions beside the page's heading. Each is a type that implements `PageAction` for the page, and runs on no record. An admin clears the store's cache from the Settings page:

```rust,standalone_crate {title="src/admin/pages/settings.rs"}
# use app::*;
use halogen::action::{PageAction, PageActions};
use halogen::form::{Form, Section, TextInput};
use halogen::{Action, ActionDefinition, ActionResult, Icon, Input};
use laravel::auth::Access;
use laravel::cache;
# use laravel::numeric::Decimal;
# use serde::{Deserialize, Serialize};
#
# use crate::models::{Setting, User};
# use crate::policies::AdminPolicy;
#
# #[derive(Input, Serialize, Deserialize)]
# pub struct StoreSettings {
#     pub store_name: String,
#     pub support_email: String,
#     pub free_shipping_threshold: Option<Decimal>,
# }

#[halogen::page(policy = AdminPolicy::view_panel, navigation_icon = Icon::Settings)]
impl SettingsPage {
#     fn components(form: Form<StoreSettings>) -> Form<StoreSettings> {
#         form.components((Section::new("Store").schema((
#             TextInput::new(StoreSettings::store_name).required(),
#         )),))
#     }
#
    fn header_actions(actions: PageActions<Self>) -> PageActions<Self> {
        actions.add::<ClearCache>()
    }
}

/// Clears every value in the store's cache, so that the next requests read afresh.
#[derive(Action)]
pub struct ClearCache;

impl PageAction<SettingsPage> for ClearCache {
    type Input = ();

    fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
        definition
            .label("Clear the cache")
            .icon(Icon::RefreshCw)
            .requires_confirmation()
    }

    async fn authorize(user: &User) -> laravel::Result<Access> {
        Ok(match user.is_admin() {
            true => Access::allow(),
            false => Access::deny("Only an admin clears the cache."),
        })
    }

    async fn handle(_user: &User, _input: ()) -> laravel::Result<ActionResult> {
        cache::flush().await?;
        Ok(ActionResult::success("The cache was cleared."))
    }
}
# fn main() {}
```

A user whom `authorize` denies doesn't see the action, and a request that runs it anyway gets a `403` with the denial's message. The action runs at `POST /admin/settings/actions/clear-cache`, under the page's policy and its own `authorize`. `PageActionGroup` gathers several actions into one menu with a label and an icon. [Place actions on pages](../actions/placing-actions.md) covers groups, modals and key bindings.

`header_widgets` and `footer_widgets` add [widgets](../dashboards-and-widgets/write-a-widget.md) above and below the content, built on `widgets` as a dashboard's are, such as `widgets.add::<ShopOverview>()`. Their filters are `()`. Each widget shows to the users its `can_view` admits and loads after the page. The panel won't boot when a page shows the same widget in both places.

## Word the heading for the user

`title` and `subheading` word the page's heading from the user and the data that `mount` gave, which they receive as an `Option`:

```rust,standalone_crate {title="src/admin/pages/settings.rs"}
# use app::*;
# use halogen::form::{Form, Section, TextInput};
# use halogen::{Icon, Input};
# use laravel::numeric::Decimal;
# use serde::{Deserialize, Serialize};
#
# use crate::models::{Setting, User};
# use crate::policies::AdminPolicy;
#
# #[derive(Input, Serialize, Deserialize)]
# pub struct StoreSettings {
#     pub store_name: String,
#     pub support_email: String,
#     pub free_shipping_threshold: Option<Decimal>,
# }
#
# #[halogen::page(policy = AdminPolicy::view_panel, navigation_icon = Icon::Settings)]
# impl SettingsPage {
#     fn components(form: Form<StoreSettings>) -> Form<StoreSettings> {
#         form.components((Section::new("Store").schema((
#             TextInput::new(StoreSettings::store_name).required(),
#         )),))
#     }
#
#     async fn mount(_user: &User) -> laravel::Result<StoreSettings> {
#         let setting = Setting::current().await?;
#         Ok(StoreSettings {
#             store_name: setting.store_name,
#             support_email: setting.support_email,
#             free_shipping_threshold: setting.free_shipping_threshold,
#         })
#     }
#
fn title(_user: &User, settings: Option<&StoreSettings>) -> String {
    match settings {
        Some(settings) => format!("{} settings", settings.store_name),
        None => "Settings".to_owned(),
    }
}

fn subheading(user: &User, _settings: Option<&StoreSettings>) -> Option<String> {
    (!user.is_admin()).then(|| "Ask an admin to change these.".to_owned())
}
# }
# fn main() {}
```

Both go in the page's `impl` block. The navigation item keeps the macro's `title`, or its `navigation_label`.

## Set the page's place and path

`#[halogen::page]` requires `policy` and takes these arguments:

| Argument | Takes | Default |
|---|---|---|
| `policy` | A policy method without a record, such as `AdminPolicy::view_panel` | Required |
| `user` | The panel's user model | `crate::models::User` |
| `slug` | The path segment | The type's name without `Page`, in kebab case |
| `title` | The heading and the tab's title | The type's name without `Page`, as words |
| `navigation_label` | The item's label | The title |
| `navigation_icon` | An `Icon` | None |
| `navigation_group` | A value of your group type, such as `Department::Catalog` | No group |
| `navigation_sort` | An `i32`, lowest first | After the sorted items |
| `navigation` | `false` leaves the page out of the navigation; its URL still works | `true` |
| `max_content_width` | A `Width` for the content (see [Set the layout](layout.md#give-one-page-its-own-width)) | The panel's |
| `cluster` | The [cluster](clusters.md) the page joins, which puts it under the cluster's path | None |
| `discussions` | Gives the page a [discussion](../realtime-and-collaboration/discussions.md) of its own | None |
| `requires_tenant_subscription` | `true` or `false`, against the panel's [subscription](tenant-billing.md) | The panel's |

A panel that registers the page with `page_with` gives it another slug, label, group, sort or badge in that panel alone, as [Run several panels](multiple-panels.md) describes. The same macro declares a [record page](../resources/record-pages.md), a form of one record beside its edit page, with `resource = OrderResource, record`.

## Generate a page

```sh
laravel make:halogen-page Settings --form
```

The command writes the page into `src/admin/pages/settings.rs` with a data struct, a `TextInput`, `mount` and `submit`, registers it on the panel, and writes a test in `tests/settings_page.rs` that opens the form and saves it. Without a flag it writes a page with an empty form. `--read-only` writes a page that shows its data in an entry and has no `submit`. `--panel Warehouse` writes the page for the panel whose ID type is `Warehouse`, in that panel's module.

A schema page needs no frontend code, so it renders alike under every renderer. A page that a form and a table can't express, such as a screen that reads a barcode scanner, is a [custom page](custom-pages.md).

## See also

- How-to: [Build a page with your own components](custom-pages.md)
- Reference: [Form layout](../forms/layout.md)
- How-to: [Place actions on pages](../actions/placing-actions.md)
- Testing: [Test pages, dashboards and widgets](../testing/pages-and-widgets.md)
- [`Page` on docs.rs](https://docs.rs/halogen/latest/halogen/trait.Page.html)
