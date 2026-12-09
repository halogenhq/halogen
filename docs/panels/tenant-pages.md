---
title: Tenant switching, registration and profile
description: Let users switch stores, register a tenant and edit its profile under your policies.
type: how-to
related:
  - panels/tenancy
  - panels/schema-pages
  - panels/user-menu
  - extending/render-hooks
  - testing/tenancy
prerequisites:
  - panels/tenancy
filament: Tenancy
---

Let the team switch stores, open a store and edit its name from the tenant menu.

Before you start: give the panel tenants, as [Multi-tenancy](tenancy.md) does with Shop's `Store`.

## Switch tenants from the tenant menu

The tenant menu appears at the top of the sidebar, or in the top bar with top navigation. It shows the current store's avatar or initials, label and name. Open it to see:

- **the user's other tenants**, each leading to the page the user is on, under that tenant: the orders' list to the other store's orders, a page to its page, and a record's page, which the other store doesn't have, to its resource's list. From ten tenants on, a search field narrows them, as Filament's does;
- **the items of `tenant_menu_items([..])`**: links, and typed user menu actions, which run under the tenant;
- **the tenant's billing**, in a panel with a [billing provider](tenant-billing.md);
- **the tenant's profile** and **the page that registers a tenant**, each for the users whom its policy lets in.

The list of tenants loads when the menu opens, as the optional shared prop `tenants`, so ordinary visits do not load the switcher's tenant list. The menu's code loads in a chunk of its own, in a panel with tenants alone.

Add a link to the store's storefront to the menu with `tenant_menu_items`, which takes the [`MenuItem`](user-menu.md) values the user menu takes:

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

A user menu action listed with `MenuItem::action::<A>()` runs under the tenant, at `{panel}/{tenant}/tenant-menu/actions/{name}`.

`without_tenant_switcher()` keeps the menu without the list of tenants, as Filament's `tenantSwitcher(false)`, for a panel whose users each belong to one tenant. `without_tenant_menu()` leaves the menu out. The `TenantMenuBefore` and `TenantMenuAfter` [render hooks](../extending/render-hooks.md) surround it.

Every page shares the current tenant as `panel.tenant`, with its `name`, `avatarUrl`, `label`, `url`, which is its home, and `menu`. A page under a tenant gives the renderer the tenant's path as `panel.path`, as `/admin/audio`, which its resources, uploads and menus are under.

## Let users register a tenant

`tenant_registration::<RegisterStorePage>()` registers a [schema page](schema-pages.md) outside the tenant routes, such as `/admin/new`. After login, users without a store land there if its policy admits them. Generate it for the model inferred from its name, or pass `--model`:

```shell
laravel make:halogen-page RegisterStore --tenant-registration
```

The form collects a name and slug. Its submit handler rejects reserved and duplicate slugs, creates the store, and attaches the user. It then redirects to the store's home. Adapt the generated page to Shop's `StorePolicy`:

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

`halogen::tenancy::is_reserved_slug` names the panel's own paths at the root of a panel with tenants, such as `new`, `login` and `logout`, whose routes would shadow a store with that slug. The page that registers a tenant shows no navigation, which belongs to a tenant.

## Let users edit the current tenant

`tenant_profile::<EditStoreProfilePage>()` adds the schema page that edits the current tenant, at its slug under the tenant, as `/admin/audio/store`, beside the user's own profile at `/admin/audio/profile`:

```shell
laravel make:halogen-page EditStoreProfile --tenant-profile
```

The generator uses the tenant model's name in kebab case as the slug, here `store`. Its `mount` reads the tenant with `halogen::tenancy::key`, and its `submit` updates it:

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

Each schema page has its own policy for registration or profile edits. The generated pages take the tenant model's policy, `create` for the one and `update` for the other. Neither page has an item in the sidebar: the tenant menu links to them. Add the store's other columns, such as its logo through a [`FileUpload`](../forms/file-upload.md), to the input, the form and the write.

Register both on the panel:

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

Two pages of one slug fail the boot, so the tenant's profile takes a slug other than `profile`, which the user's own [profile](../users-and-access/profile.md) takes.

## See also

- How-to: [Multi-tenancy](tenancy.md)
- How-to: [Build a page from fields, tables and widgets](schema-pages.md)
- How-to: [Customize the user menu](user-menu.md)
- Testing: [Test tenant isolation](../testing/tenancy.md)
