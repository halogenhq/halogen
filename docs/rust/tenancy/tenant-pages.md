---
title: "Switch, register and manage tenants"
description: Let members switch stores, register a tenant and edit its profile through authorized schema pages.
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

Put store selection and store management in the tenant menu. Complete [tenant setup](set-up.md) before registering the lifecycle pages.

## Switch stores through the menu [#switch-tenants-from-the-tenant-menu]

Add application links and commands:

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

The menu displays the current name, label and image or initials. Opening it loads tenant choices. From an ordinary page, switching targets the equivalent page; from a record page, it leads to the resource list. At ten tenants, a search field narrows choices.

`tenant_menu_items` accepts links and typed user-menu actions under the current tenant. Literal URLs don't gain a tenant segment. `without_tenant_switcher()` removes other tenants but retains menu items; `without_tenant_menu()` removes the whole menu. Render hooks can surround its location.

## Register a store

Generate the schema page:

```shell
laravel make:halogen-page RegisterStore --tenant-registration
```

The generator infers the tenant model; `--model` overrides it. The handler owns store creation and first membership:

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

Register `tenant_registration::<RegisterStorePage>()`. Its `/admin/new` route sits outside any tenant. A user with no default store reaches it when authorized.

Check reserved and duplicate slugs before creation. `is_reserved_slug` identifies panel-root names that would shadow routes. Create membership before redirecting to `tenancy::url`, so the resulting tenant request passes the same membership check as every other request.

## Edit the selected store

```shell
laravel make:halogen-page EditStoreProfile --tenant-profile
```

The profile mounts and submits the current tenant by its identified key:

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

The generated slug follows the tenant model, giving `/admin/audio/store`. Its policy controls both the menu link and direct access. Add columns to input, form, mount and update together; don't accept an ownership target from arbitrary form input.

## Register both lifecycle pages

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

These registrations place links in the tenant menu instead of ordinary navigation. Registration uses the tenant create policy and profile uses update. Keep the store profile slug distinct from the user profile's `profile` slug; duplicate page paths fail boot.

User account details and store details remain different workflows. A member authorized to edit their own name doesn't thereby gain permission to change the store.


## See also

- Explanation: [Tenant boundaries](index.md)
- How-to: [Build schema pages](../pages/schema-pages.md)
- How-to: [Require subscriptions](billing.md)
- Testing: [Test tenant isolation](../testing/tenancy.md)
