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

Build a settings form or report in Rust for data that doesn't need a resource's record pages.

Before you start: register a [panel](index.md) and read [Lay out a form](../forms/layout.md).

## Write a settings page

Declare the page with `#[halogen::page]` and its data with `halogen::Input`. `components` builds the form, `mount` loads its values and `submit` saves validated input:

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

Shop's `Setting::current()` reads its settings row, creating defaults if it doesn't exist. Register the page with `.page::<SettingsPage>()`. It appears as **Settings** at `/admin/settings`; the macro derives both title and slug from the type name without `Page`.

`SettingsPage::url()` builds its URL for the panel path and current tenant. A successful submit stays on the page with **Saved.** unless its [`ActionResult`](../actions/results.md) supplies a toast or redirect. A client error such as `laravel::abort_with(409, "…")` displays its message and preserves the form.

## Decide who may submit

The macro's `policy` controls page access and navigation visibility. A denied visit returns `403`. `authorize_submit` separately controls saving and accepts a `bool`, an `Access`, or a `laravel::Result` of either.

In the example, staff can read settings but can't save. They see a read-only form, no **Save** button and the denial message. A forged save returns `403` before `submit` runs. Without `authorize_submit`, everyone admitted to the page can save. Without `submit`, the form is read-only.

| Function | Purpose | Default |
|---|---|---|
| `components(form)` | Build the form synchronously | Required |
| `mount(user)` | Load initial data; may be async | Field defaults |
| `submit(user, data)` | Save validated data; may be async | No submit |
| `authorize_submit(user)` | Authorize saving | Page access |
| `title(user, data)`, `subheading(user, data)` | Resolve heading text from optional mounted data | Macro title; no subheading |
| `header_actions(actions)` | Declare typed page actions | None |
| `header_widgets(widgets)`, `footer_widgets(widgets)` | Declare widgets around content | None |
| `table()` | Place a table below the form | None |
| `navigation_badge(user)` | Resolve a deferred navigation badge; may be async | None |

With `Panel::database_transactions()`, submit and header actions run in database transactions. Page fields support [form actions](../forms/form-actions.md), [relationship selects](../forms/relationship-select.md), [dependent options](../forms/dependent-options.md) and uniqueness rules. Option requests use the page's routes.

## Show a table under the form

Return `PageTable` from `table()`. A table-only page uses an empty `Form<()>`:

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

`PageTable::resource` uses the resource's scoped table, row links and actions. The example shows products below ten units, sorted by stock. A user denied the resource's list permission sees no table. [Table widgets](../dashboards-and-widgets/table-widgets.md) describes its query and column options.

`PageTable::source(source, table)` uses a [`TableSource`](../tables/client-side.md) for rows from another system. These rows have no record pages or row actions. Unsupported search, sort or filter capabilities fail the boot check.

Table state uses namespaced query parameters such as `table[page]=2`. A table interaction reloads only its data and preserves the page's form.

## Add actions and widgets to the header

Add a typed `PageAction` through `header_actions`. This action lets admins clear the store's cache:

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

The action posts to `/admin/settings/actions/clear-cache`. Both the page policy and action authorization run. A denied action is hidden and a forged request returns `403`. `PageActionGroup` places actions in a menu; [Place actions on pages](../actions/placing-actions.md) covers groups, modals and shortcuts.

Use `header_widgets` or `footer_widgets` with `widgets.add::<ShopOverview>()` to place [widgets](../dashboards-and-widgets/write-a-widget.md) around the content. Their filters are `()`. Allowed widgets load after the page; `can_view` filters them. Registering one widget in both positions fails boot.

## Word the heading for the user

Place `title` and `subheading` in the page's `impl` block. Both receive the user and optional mounted data:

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

The navigation label stays tied to the macro's title or `navigation_label`, so a data-dependent heading doesn't rename the item.

## Set the page's place and path

Configure the macro arguments for the page's URL and navigation:

| Argument | Purpose | Default |
|---|---|---|
| `policy` | Access policy without a record | Required |
| `user` | Panel user model | `crate::models::User` |
| `slug` | Path segment | Type name without `Page`, kebab case |
| `title` | Heading and browser title | Type name without `Page`, as words |
| `navigation_label` | Navigation label | Title |
| `navigation_icon` | Item's `Icon` | None |
| `navigation_group` | Typed group value | None |
| `navigation_sort` | Item order, lowest first | After sorted items |
| `navigation` | Whether to register an item | `true` |
| `max_content_width` | Override [content width](layout.md#give-one-page-its-own-width) | Panel width |
| `cluster` | Join a [cluster](clusters.md) and its path | None |
| `discussions` | Enable a [discussion](../realtime-and-collaboration/discussions.md) | None |
| `requires_tenant_subscription` | Override the [subscription requirement](tenant-billing.md) | Panel requirement |

`page_with` overrides registration options per panel; see [Run several panels](multiple-panels.md). The macro also declares [record pages](../resources/record-pages.md) with `resource = OrderResource, record`.

## Generate a page

```sh
laravel make:halogen-page Settings --form
```

The generator writes `src/admin/pages/settings.rs`, registers it and creates `tests/settings_page.rs`. `--form` supplies typed input, a field, mount and submit methods, and an open-and-save test. With no flag, the page has an empty form. `--read-only` supplies an entry and mounted data without a submit method. `--panel Warehouse` targets that panel's module.

A schema page needs no component code. Use a [custom page](custom-pages.md) when the content requires controls beyond the schema.

## See also

- Testing: [Test pages, dashboards and widgets](../testing/pages-and-widgets.md)
- How-to: [Place actions on pages](../actions/placing-actions.md)
- Reference: [`Page` on docs.rs](https://docs.rs/halogen/latest/halogen/trait.Page.html)
