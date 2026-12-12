---
title: "Build a page from fields, tables and widgets"
description: Build settings and reports from typed form input, related records, unique checks, uploads, scoped tables, actions and widgets.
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

Give staff a settings form whose data you load and save, or a report over a resource's records, without declaring a resource for it. Register a [panel](../panels/index.md) and understand [typed forms](../forms/index.md) first.

## Write a settings page

Declare the page's input apart from its storage. The page builds the controls, mounts the data and receives the validated input on submit:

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

Register `SettingsPage` with `.page::<SettingsPage>()`. Its type name without `Page` gives the title **Settings** and the slug `settings`, by the contract's naming rule. Its URL is `/admin/settings`, under the current tenant when the panel has tenants. Build links with `SettingsPage::url()`, or `url_in::<P>()` for another panel.

`ActionResult::none()` keeps the page open and shows the default saved notification. Return another result to choose the notification or a redirect. A refused submit keeps the user's input, and each field's error shows beside the field.

## Separate reading from submitting

The page's policy decides who opens the page and sees its navigation item. `authorize_submit` decides who saves, and returns a policy's result. A denial shows the form read-only under the denial's message, without **Save changes**. A forged submit gets a `403` before `submit` runs.

Without `authorize_submit`, every user who opens the page may submit it. Without `submit`, the form is read-only. When the panel runs writes in database transactions, the submit and the header actions each run in one.

| Function | Purpose | Default |
|---|---|---|
| `components` | Build the `Form<Data>` | Required |
| `mount` | Load the initial input | The fields' defaults |
| `submit` | Save the validated input | Read-only |
| `authorize_submit` | Authorize the save | The page's policy |
| `heading`, `subheading`, `submit_label` | Word the heading and the button | The title, no subheading, **Save changes** |
| `header_actions` | Declare typed commands | None |
| `header_widgets`, `footer_widgets` | Place widgets | None |
| `table` | Place a table under the form | None |
| `navigation_badge` | Count for the navigation item | None |

## Choose related records and check unique values

A page's form takes the fields that load from and check the database: [relationship selects](../forms/relationship-select.md), [dependent options](../forms/dependent-options.md), file uploads and unique values. This page lets the warehouse add a product that arrived before the catalog lists it:

```rust,standalone_crate {title="src/admin/pages/receive_stock.rs"}
# use app::*;
use halogen::form::{Form, Select, TextInput};
use halogen::{ActionResult, Icon, Input};
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::str::Str;
use serde::{Deserialize, Serialize};

use crate::models::{Category, Product, ProductPolicy, User};

/// A product that arrives at the warehouse.
#[derive(Input, Serialize, Deserialize)]
pub struct Arrival {
    pub name: String,
    pub sku: String,
    pub category_id: i64,
    pub price: Decimal,
}

#[halogen::page(policy = ProductPolicy::create, navigation_icon = Icon::PackagePlus)]
impl ReceiveStockPage {
    fn components(form: Form<Arrival>) -> Form<Arrival> {
        form.components((
            TextInput::new(Arrival::name).required().max_length(255),
            TextInput::new(Arrival::sku)
                .label("SKU")
                .required()
                .max_length(32)
                .unique_in(Product::sku),
            Select::relationship(Arrival::category_id, Category::name).required(),
            TextInput::new(Arrival::price).prefix("$").required().min_value(0.0),
        ))
    }

    async fn submit(_user: &User, arrival: Arrival) -> laravel::Result<ActionResult> {
        create!(Product {
            category_id: arrival.category_id,
            slug: arrival.name.slug(),
            name: arrival.name,
            sku: arrival.sku,
            price: arrival.price,
        })
        .await?;
        Ok(ActionResult::success("Product received."))
    }
}
# fn main() {}
```

The category select loads its options from the page's own route, `GET /admin/receive-stock/fields/category_id/options`, and searches them with `?search=` as the user types. The options are the records of the panel's category resource, within its query scope, for a user whom that resource lets `view_any`. A save may choose only one of those records. A dependent select gets its options from the same route, with its parents' values as `?parent=`. The route answers under the page's policy and `authorize_submit`, since a read-only form searches nothing: a field hidden from the user, or one they may not change, is a `403`, and any other field a `404`.

`unique_in(Product::sku)` checks the value against the column's table and connection, since the page's data has no table of its own. In a panel with tenants, the check keeps to the current tenant's records when a tenant-owned resource owns the column's model. `unique_in_where` narrows the check further, as `unique_where` does on a resource's form. [Validation rules](../forms/validation-rules.md#database-checks) lists both.

A file field uploads to `POST /admin/uploads` with the page's slug as `page`, under the page's policy and `authorize_submit`. The upload's token binds to the page and the field, and the stored file becomes the page's once `submit` succeeds; a failed submit discards it.

The boot refuses what a page can't serve, with the field's path:

```text
ReceiveStockPage can't show `sku`: a `unique` rule needs a table: name the column it checks with `unique_in`
ReceiveStockPage can't show `category_id`: a page serves no option form: create and edit the record on its resource's pages
the `receive-stock` page's `category_id` relates to a model that the panel has no resource for: add that model's resource, whose query scope and policy bound the records it offers
```

The first comes from `unique()`, which checks the form's own model, the second from `create_option_form` or `edit_option_form`, and the third from a select over a model that no resource of the panel lists.

## Show a table under the form

Use a registered resource's table for a low-stock report:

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

`PageTable::resource` keeps the resource's query scope, record links and actions. It shows to the users whom the resource lets `view_any`, as a table widget does. Anyone else who opens the page sees it without the table, never a `403` for the whole page. The boot refuses a table over a model that the panel has no resource for:

```text
the `low-stock` page's table lists the records of a model that the panel has no resource for: add that model's resource, whose table and policy the page's table follows
```

`PageTable::source` lists the rows of a `TableSource` instead, and the boot refuses a table that sorts, searches or filters in a way that its source doesn't declare. Either table reads its own query string, namespaced as `table[page]` and `table[sort]`, and its visits reload the table alone, keeping the form's input.

## Add actions and widgets to the header

A typed page action clears the store's cache:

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

The action's name is `clear-cache`, and it runs at the page's action endpoint under both the page's policy and the action's `authorize`. A denied action is left out of the header, and a forged request gets a `403`.

`header_widgets` and `footer_widgets` take a `Widgets<User>` builder: add each widget with `add::<W>()`, whose filters are `()`. A widget that its visibility hides from the user loads nothing. The boot refuses a widget in both places, since the two would share one prop.

## Word the heading and the button for the user

The callbacks take the user and the mounted input, if any:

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

`heading` replaces the title on the page and in the browser's tab for that user, and leaves the sidebar's item as it is: the macro's `navigation_label` names the item. A wizard's last step may word its own submit button.

## Place and generate the page

The macro requires `policy`, and `user` defaults to `crate::models::User`. Its `slug`, `title`, navigation label, icon, group, sort and parent place the page. `title` and `navigation_label` take words or a key of one of your [catalogs](../panels/languages.md#label-your-own-fields-from-a-catalog), as `title = ShopText::StoreSettings`, which resolves in the request's locale. `navigation = false` keeps the routes without a navigation item. `cluster`, `max_content_width`, `discussions` and `requires_tenant_subscription` connect the matching panel features.

`page_with` shows the page differently in one panel: its `PageOptions` set the slug, the title, the navigation label, group and sort, and the badge there. A title that a panel sets replaces the page's heading for every user of that panel.

```sh
laravel make:halogen-page Settings --form
```

`--form` writes the typed input, `mount`, `submit` and a test of the page. `--read-only` writes a page that shows mounted data. `--panel Warehouse` writes into another panel's module. A page about one record is a [record page](../resources/record-pages.md), declared with `resource = ProductResource, record`, whose resource finds and authorizes the record.

## See also

- Explanation: [Page kinds](index.md)
- How-to: [Add pages under a record](../resources/record-pages.md)
- How-to: [Place actions on pages](../actions/placing-actions.md)
- Reference: [Validation rules](../forms/validation-rules.md)
- Testing: [Test pages and widgets](../testing/pages-and-widgets.md)
