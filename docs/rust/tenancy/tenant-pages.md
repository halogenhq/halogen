---
title: Tenant switching, registration and profile
description: Let users switch stores, register a tenant and edit its profile under your policies.
type: how-to
related:
  - tenancy
  - pages/schema-pages
  - panels/user-menu
  - extending/render-hooks
  - testing/tenancy
prerequisites:
  - tenancy
filament: Tenancy
---

Let users switch stores, register a store and edit its profile through the tenant menu.

Before you start: configure Shop's `Store` as a tenant using [Multi-tenancy](index.md).

## Switch tenants from the tenant menu

Add tenant menu links with `tenant_menu_items`:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use halogen::{Icon, MenuItem, Panel};
use halogen_react::React;

use crate::models::{Store, User};
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .tenant::<Store>()
        .tenant_menu_items([MenuItem::new("Storefront")
            .url("https://shop.example.com")
            .open_url_in_new_tab()
            .icon(Icon::Store)])
}
# fn main() {}
```

The menu sits at the sidebar's top, or in the top bar with top navigation. It displays the current store's name, label and avatar or initials. Opening it loads the optional `tenants` prop. Its component code loads only for tenant panels.

Other stores link to the corresponding page under the selected store. From a record page, switching leads to the resource list instead. At ten tenants, a search input filters the list.

The menu also contains your items, [billing](billing.md), tenant profile and registration links. Policies filter the page links. `MenuItem::action::<A>()` uses the same typed actions as the [user menu](../panels/user-menu.md), posting under the current tenant to `{panel}/{tenant}/tenant-menu/actions/{name}`.

`without_tenant_switcher()` removes the tenant list but retains the menu. `without_tenant_menu()` removes the entire menu. `TenantMenuBefore` and `TenantMenuAfter` [render hooks](../extending/render-hooks.md) surround its location.

Shared `panel.tenant` includes `name`, `avatarUrl`, `label`, home `url` and `menu`. Under a tenant, `panel.path` contains its path, such as `/admin/audio`.

## Let users register a tenant

Generate a registration [schema page](../pages/schema-pages.md):

```shell
laravel make:halogen-page RegisterStore --tenant-registration
```

The generator infers the tenant model from the name; `--model` selects it explicitly. Adapt its input and submit handler to the store's policy and membership relation:

```rust,standalone_crate {title="src/admin/pages/register_store.rs"}
# use app::*;
use halogen::form::{Form, TextInput};
use halogen::json::{Map, Value};
use halogen::{ActionResult, Input};
use laravel::model::create;
use laravel::validation::{DatabaseRules, InvalidInput, Rule, Rules};
use serde::{Deserialize, Serialize};

use crate::models::{Store, StorePolicy, User};

/// What a new store starts with.
#[derive(Input, Serialize, Deserialize)]
pub struct NewStore {
    pub name: String,
    /// The store's address in the panel, as `/admin/{slug}`.
    pub slug: String,
}

#[halogen::page(slug = "new", title = "Open a store", policy = StorePolicy::create)]
impl RegisterStorePage {
    fn components(form: Form<NewStore>) -> Form<NewStore> {
        form.components((
            TextInput::new(NewStore::name).required().max_length(255),
            TextInput::new(NewStore::slug).required().alpha_dash().max_length(255),
        ))
    }

    async fn submit(user: &User, data: NewStore) -> laravel::Result<ActionResult> {
        if halogen::tenancy::is_reserved_slug(&data.slug) {
            return Err(InvalidInput::new()
                .with("slug", "The panel uses this address for a page of its own.")
                .into());
        }
        let input = Map::from_iter([(
            "slug".to_owned(),
            Value::from(data.slug.as_str()),
        )]);
        Rules::new()
            .field("slug", [Rule::unique(Store::slug)])
            .validate(&input)
            .await?;

        let store = create!(Store {
            name: &data.name,
            slug: &data.slug,
        })
        .await?;
        store.users().attach(user).await?;
        Ok(ActionResult::none().redirect(halogen::tenancy::url(&store)?))
    }
}
# fn main() {}
```

Register it with `tenant_registration::<RegisterStorePage>()`. It lives outside tenant routes at `/admin/new`. Users without a store land there after login if its policy allows registration.

The handler validates reserved and duplicate slugs, creates the store, attaches the user and redirects to its home. `halogen::tenancy::is_reserved_slug` checks panel-root paths such as `login`, `logout` and `new`, which would shadow a tenant. The registration page has no ordinary navigation because that navigation belongs to a selected tenant.

## Let users edit the current tenant

Generate a tenant profile page:

```shell
laravel make:halogen-page EditStoreProfile --tenant-profile
```

Its slug defaults to the tenant model's kebab-case name, here `store`:

```rust,standalone_crate {title="src/admin/pages/edit_store_profile.rs"}
# use app::*;
use halogen::form::{Form, TextInput};
use halogen::{ActionResult, Input};
use serde::{Deserialize, Serialize};

use crate::models::{Store, StorePolicy, User};

/// What the profile edits of the current store.
#[derive(Input, Serialize, Deserialize)]
pub struct StoreProfile {
    pub name: String,
}

#[halogen::page(slug = "store", title = "Store profile", policy = StorePolicy::update)]
impl EditStoreProfilePage {
    fn components(form: Form<StoreProfile>) -> Form<StoreProfile> {
        form.components((TextInput::new(StoreProfile::name).required().max_length(255),))
    }

    async fn mount(_user: &User) -> laravel::Result<StoreProfile> {
        let store = current().await?;
        Ok(StoreProfile { name: store.name })
    }

    async fn submit(
        _user: &User,
        profile: StoreProfile,
    ) -> laravel::Result<ActionResult> {
        let mut store = current().await?;
        store.update().name(profile.name).await?;
        Ok(ActionResult::success("Saved."))
    }
}

/// The store that the request's URL names, which the panel checked the user belongs to.
async fn current() -> laravel::Result<Store> {
    let key = halogen::tenancy::key::<Store>()?;
    Store::find(key).await?.ok_or_else(|| laravel::abort(404))
}
# fn main() {}
```

`tenant_profile::<EditStoreProfilePage>()` places it under the current tenant, at `/admin/audio/store`. Its policy controls access; mount and submit read the identified tenant key. Add other store attributes, such as a logo using [`FileUpload`](../forms/file-upload.md), to the input, form and update together.

Register both pages on the panel:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
# mod admin {
#     pub mod pages {
# pub mod register_store {
#     use app::*;
#     use halogen::Tenant;
#     use laravel::model::{BelongsToMany, model};
#     use halogen::form::{Form, TextInput};
#     use halogen::json::{Map, Value};
#     use halogen::{ActionResult, Input};
#     use laravel::model::create;
#     use laravel::validation::{DatabaseRules, InvalidInput, Rule, Rules};
#     use serde::{Deserialize, Serialize};
#
#     use crate::models::{Store, StorePolicy, User};
#
#     /// What a new store starts with.
#     #[derive(Input, Serialize, Deserialize)]
#     pub struct NewStore {
#         pub name: String,
#         /// The store's address in the panel, as `/admin/{slug}`.
#         pub slug: String,
#     }
#
#     #[halogen::page(slug = "new", title = "Open a store", policy = StorePolicy::create)]
#     impl RegisterStorePage {
#         fn components(form: Form<NewStore>) -> Form<NewStore> {
#             form.components((
#                 TextInput::new(NewStore::name).required().max_length(255),
#                 TextInput::new(NewStore::slug).required().alpha_dash().max_length(255),
#             ))
#         }
#
#         async fn submit(user: &User, data: NewStore) -> laravel::Result<ActionResult> {
#             if halogen::tenancy::is_reserved_slug(&data.slug) {
#                 return Err(InvalidInput::new()
#                     .with("slug", "The panel uses this address for a page of its own.")
#                     .into());
#             }
#             let input = Map::from_iter([(
#                 "slug".to_owned(),
#                 Value::from(data.slug.as_str()),
#             )]);
#             Rules::new()
#                 .field("slug", [Rule::unique(Store::slug)])
#                 .validate(&input)
#                 .await?;
#
#             let store = create!(Store {
#                 name: &data.name,
#                 slug: &data.slug,
#             })
#             .await?;
#             store.users().attach(user).await?;
#             Ok(ActionResult::none().redirect(halogen::tenancy::url(&store)?))
#         }
#     }
# }
# pub mod edit_store_profile {
#     use app::*;
#     use halogen::Tenant;
#     use laravel::model::model;
#     use halogen::form::{Form, TextInput};
#     use halogen::{ActionResult, Input};
#     use serde::{Deserialize, Serialize};
#
#     use crate::models::{Store, StorePolicy, User};
#
#     /// What the profile edits of the current store.
#     #[derive(Input, Serialize, Deserialize)]
#     pub struct StoreProfile {
#         pub name: String,
#     }
#
#     #[halogen::page(
#         slug = "store",
#         title = "Store profile",
#         policy = StorePolicy::update
#     )]
#     impl EditStoreProfilePage {
#         fn components(form: Form<StoreProfile>) -> Form<StoreProfile> {
#             form.components((
#                 TextInput::new(StoreProfile::name).required().max_length(255),
#             ))
#         }
#
#         async fn mount(_user: &User) -> laravel::Result<StoreProfile> {
#             let store = current().await?;
#             Ok(StoreProfile { name: store.name })
#         }
#
#         async fn submit(
#             _user: &User,
#             profile: StoreProfile,
#         ) -> laravel::Result<ActionResult> {
#             let mut store = current().await?;
#             store.update().name(profile.name).await?;
#             Ok(ActionResult::success("Saved."))
#         }
#     }
#
#     /// The current store, after the panel checks membership.
#     async fn current() -> laravel::Result<Store> {
#         let key = halogen::tenancy::key::<Store>()?;
#         Store::find(key).await?.ok_or_else(|| laravel::abort(404))
#     }
# }
#         pub use register_store::RegisterStorePage;
#         pub use edit_store_profile::EditStoreProfilePage;
#     }
# }
use halogen::Panel;
use halogen_react::React;

use crate::admin::pages::{EditStoreProfilePage, RegisterStorePage};
use crate::models::{Store, User};
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .tenant::<Store>()
        .tenant_registration::<RegisterStorePage>()
        .tenant_profile::<EditStoreProfilePage>()
}
# fn main() {}
```

These pages appear in the tenant menu rather than the resource navigation. The generated registration and profile policies are the tenant model's `create` and `update`. Keep the tenant profile slug separate from `profile`, which belongs to the [user profile](../users-and-access/profile.md); duplicate page slugs fail boot.

## See also

- How-to: [Build a page from fields, tables and widgets](../pages/schema-pages.md)
- How-to: [Customize the user menu](../panels/user-menu.md)
- Testing: [Test tenant isolation](../testing/tenancy.md)
