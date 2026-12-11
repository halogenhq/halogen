---
title: "Build a page from fields, tables and widgets"
description: Build settings and reports from typed form input, page submits, scoped tables, actions and widgets.
type: how-to
related:
  - pages/custom-pages
  - layouts/compose
  - widgets/table-widgets
  - actions/placing-actions
  - testing/pages-and-widgets
prerequisites:
  - panels
filament: Custom pages with a schema
---

Give staff a settings form whose data you load and save, without declaring a resource for a single settings row. Register a [panel](../panels/index.md) and understand [typed forms](../forms/index.md) first.

## Write a settings page

Declare input separately from storage. The page builds controls, mounts data and receives validated input on submit:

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

Register `SettingsPage` with `.page::<SettingsPage>()`. Its type name without `Page` derives **Settings** and `settings` by the contract's naming rule. Its URL is `/admin/settings`, including the current tenant when configured. Use `SettingsPage::url()` or `url_in::<P>()` to build links.

`ActionResult::none()` keeps the page open and uses the default saved feedback. Explicit results can choose another notification or redirect. A failed submit keeps input; a field validation error appears beside that field.

## Separate reading from submitting

The page's policy controls visits and navigation. `authorize_submit` controls saving and accepts a policy-style result. A denial makes the form read-only, removes **Save changes**, and shows its message. A forged submit returns `403` before the handler runs.

Without `authorize_submit`, admitted users may submit. Without `submit`, the page is read-only. With panel database transactions, submits and header actions run inside a transaction.

| Function | Purpose | Default |
|---|---|---|
| `components` | Build `Form<Data>` | Required |
| `mount` | Load initial input | Field defaults |
| `submit` | Save validated input | Read-only |
| `authorize_submit` | Authorize the write | Page admission |
| `heading`, `subheading`, `submit_label` | Resolve heading and button text | The title, no subheading, **Save changes** |
| `header_actions` | Declare typed commands | None |
| `header_widgets`, `footer_widgets` | Place widgets | None |
| `table` | Place a table below the form | None |
| `navigation_badge` | Resolve the item's count | None |

## Show a table under the form

Use a registered resource's scoped table for a low-stock report:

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

`PageTable::resource` preserves the resource's access, query scope, links and actions. Denied list access omits the table. `PageTable::source` instead uses a `TableSource` and its declared capabilities; unsupported operations fail boot. Table changes reload its data without replacing form input. Query keys are namespaced, such as `table[page]`.

## Add actions and widgets to the header

A typed page action can clear cached store settings:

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

Registering it gives the `clear-cache` action ID and a page action endpoint. Page and action authorization both run. A denied action is omitted and a forged request returns `403`.

`header_widgets` and `footer_widgets` take a `Widgets<User>` builder. Add types through `add::<W>()`; widget filters are `()`. Visibility gates deferred content. The same widget cannot occupy both positions.

## Word the heading and the button for the user

Callbacks receive the user and optional mounted input:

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
fn heading(_user: &User, settings: Option<&StoreSettings>) -> String {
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

`heading` replaces the title on the page and in the browser tab for that user, and doesn't rename the sidebar item: the macro's `navigation_label` controls that item. A wizard may supply its own final submit label.

## Place and generate the page

The macro requires `policy`; `user` defaults to `crate::models::User`. Its `slug`, `title`, navigation label, icon, group, sort and parent options configure its location. `title` and `navigation_label` take words or a key of one of your [catalogs](../panels/languages.md#label-your-own-fields-from-a-catalog), as `title = ShopText::StoreSettings`, which resolves in the request's locale. `navigation = false` keeps routes without an item. `cluster`, `max_content_width`, `discussions` and `requires_tenant_subscription` connect the corresponding panel features.

`page_with` shows the page differently in one panel: its `PageOptions` set the slug, the title, the navigation label, group and sort, and the badge there. A title that a panel sets replaces the page's heading for every user of that panel.

```sh
laravel make:halogen-page Settings --form
```

`--form` creates typed input, mount, submit and a page test. `--read-only` creates mounted display content. `--panel Warehouse` selects another panel module. Record pages instead use `resource = OrderResource, record`; their access and record loading belong to the resource.


## See also

- Explanation: [Page kinds](index.md)
- How-to: [Place actions on pages](../actions/placing-actions.md)
- Reference: [Layout components](../layouts/index.md)
- Testing: [Test pages and widgets](../testing/pages-and-widgets.md)
