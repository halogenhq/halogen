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

Build a settings form or a report in Rust, for data that doesn't need a resource's record pages.

Before you start: register a [panel](index.md) and read [Lay out a form](../forms/layout.md).

## Write a settings page

Declare the page with `#[halogen::page]` and its data with `halogen::Input`. `components` builds the form, `mount` loads its values and `submit` saves the validated input:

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

Shop's `Setting::current()` reads its row of settings, and creates it with defaults when it doesn't exist. Register the page with `.page::<SettingsPage>()`. It shows as **Settings** at `/admin/settings`: the macro derives both the title and the slug from the type's name without `Page`.

`SettingsPage::url()` builds its URL under the panel's path and the current tenant. A submit that succeeds stays on the page with **Saved.**, unless its [`ActionResult`](../actions/results.md) names another toast or a redirect. A client error such as `laravel::abort_with(409, "…")` shows its message, and the form keeps what the user typed.

## Decide who may submit

The macro's `policy` decides who may open the page and see its item; a denied visit answers `403`. `authorize_submit` decides apart who may save, and returns a `bool`, an `Access`, or a `laravel::Result` of either.

In the example, the staff read the settings but can't save them. They see the form read-only, with no **Save changes** button and the denial's message above it. A forged save answers `403` before `submit` runs. Without `authorize_submit`, everyone who may open the page may save. Without `submit`, the form is read-only.

| Function | Purpose | Default |
|---|---|---|
| `components(form)` | Builds the form, synchronously | Required |
| `mount(user)` | Loads the initial data; may be async | The fields' defaults |
| `submit(user, data)` | Saves the validated data; may be async | No submit |
| `authorize_submit(user)` | Authorizes the save | Access to the page |
| `title(user, data)`, `subheading(user, data)` | Word the heading from the mounted data, when there is some | The macro's title; no subheading |
| `submit_label(user, data)` | Words the submit button | **Save changes** |
| `header_actions(actions)` | Declares typed page actions | None |
| `header_widgets(widgets)`, `footer_widgets(widgets)` | Declare widgets around the content | None |
| `table()` | Places a table under the form | None |
| `navigation_badge(user)` | Resolves a deferred badge for the item; may be async | None |

With `Panel::database_transactions()`, the submit and the header actions run in database transactions. A page's fields support [form actions](../forms/form-actions.md), [relationship selects](../forms/relationship-select.md), [dependent options](../forms/dependent-options.md) and uniqueness rules, and their option requests go to the page's own routes.

## Show a table under the form

Return a `PageTable` from `table()`. A page with only a table uses an empty `Form<()>`:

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
                .query_with(|query| query.filter(Product::stock.lt(10)))
                .default_sort(Product::stock, SortDirection::Asc),
        )
    }
}
# fn main() {}
```

`PageTable::resource` uses the resource's scoped table, with its row links and actions. The example lists the products below ten units, fewest first. A user whom the resource's list denies sees no table. [Table widgets](../dashboards-and-widgets/table-widgets.md) describes the query and column options.

`PageTable::source(source, table)` lists rows of a [`TableSource`](../tables/client-side.md) from another system. Those rows have no record pages or row actions, and a search, sort or filter the source can't do fails the boot check.

The table's state travels in namespaced query parameters such as `table[page]=2`. Each change of the table reloads its data alone and keeps the page's form as it is.

## Add actions and widgets to the header

Add a typed `PageAction` through `header_actions`. This one lets admins clear the store's cache:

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

The action posts to `/admin/settings/actions/clear-cache`, under the page's policy and the action's own authorization. A denied action is hidden, and a forged request answers `403`. `PageActionGroup` gathers actions in a menu; [Place actions on pages](../actions/placing-actions.md) covers groups, modals and shortcuts.

Use `header_widgets` or `footer_widgets` with `widgets.add::<ShopOverview>()` to place [widgets](../dashboards-and-widgets/write-a-widget.md) around the content. Their filters are `()`. The widgets that `visible_for` allows load after the page, and a widget registered in both places fails the boot.

## Word the heading and the button for the user

Place `title`, `subheading` and `submit_label` in the page's `impl` block. Each receives the user and the mounted data, when `mount` gave some:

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

fn submit_label(_user: &User, _settings: Option<&StoreSettings>) -> Option<String> {
    Some("Save the settings".to_owned())
}
# }
# fn main() {}
```

The submit button says **Save changes** unless `submit_label` words it. Word it for what submitting does when that isn't an edit, as a page that registers a new tenant submits with **Register**. A [wizard](../forms/wizard.md)'s own `submit_label` names the button on its last step.

The navigation item keeps the macro's title or `navigation_label`, so a heading that follows the data doesn't rename the item.

## Set the page's place and path

The macro's arguments set the page's URL and its place in the navigation:

| Argument | Purpose | Default |
|---|---|---|
| `policy` | The access policy, without a record | Required |
| `user` | The panel's user model | `crate::models::User` |
| `slug` | The path segment | The type's name without `Page`, in kebab case |
| `title` | The heading and the browser's title | The type's name without `Page`, as words |
| `navigation_label` | The item's label | The title |
| `navigation_icon` | The item's `Icon` | None |
| `navigation_group` | A typed group value | None |
| `navigation_sort` | The item's order, lowest first | After the sorted items |
| `navigation` | Whether the page has an item | `true` |
| `max_content_width` | Overrides the [content width](layout.md#give-one-page-its-own-width) | The panel's width |
| `cluster` | Joins a [cluster](clusters.md) and its path | None |
| `discussions` | Adds a [discussion](../realtime-and-collaboration/discussions.md) | None |
| `requires_tenant_subscription` | Overrides the [subscription requirement](tenant-billing.md) | The panel's requirement |

`page_with` overrides the registration's options in each panel; see [Run several panels](multiple-panels.md). The macro also declares [record pages](../resources/record-pages.md) with `resource = OrderResource, record`, which have no `subheading` or `submit_label`.

## Generate a page

```sh
laravel make:halogen-page Settings --form
```

The generator writes `src/admin/pages/settings.rs`, registers the page and creates `tests/settings_page.rs`. `--form` adds typed input, a field, `mount` and `submit`, and a test that opens the page and saves it. With no flag, the page has an empty form. `--read-only` adds an entry and mounted data without `submit`. `--panel Warehouse` writes into that panel's module.

A schema page needs no component code of yours. Use a [custom page](custom-pages.md) when its content needs controls that the schema doesn't offer.

## See also

- Testing: [Test pages, dashboards and widgets](../testing/pages-and-widgets.md)
- How-to: [Place actions on pages](../actions/placing-actions.md)
- Reference: [`Page` on docs.rs](https://docs.rs/halogen/latest/halogen/trait.Page.html)
