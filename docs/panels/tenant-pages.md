---
title: Tenant switching, registration and profile
description: Let users switch tenants from the tenant menu, register a new tenant, and edit the current one's profile, each under a policy of yours.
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

Give the team a tenant menu to switch stores, a page to open a new store, and a page to edit the current store's name and logo.

Before you start: give the panel tenants, as [Multi-tenancy](tenancy.md) does with Shop's `Store`.

## Switch tenants from the tenant menu

A panel with tenants heads its sidebar with the tenant menu, modelled on shadcn's team switcher, or heads the bar above the page when the navigation sits there. It shows the current store's avatar, or its initials, its label and its name, and opens on:

- **the user's other tenants**, each leading to the page the user is on, under that tenant: the orders' list to the other store's orders, a page to its page, and a record's page, which the other store doesn't have, to its resource's list. From ten tenants on, a search field narrows them, as Filament's does;
- **the items of `tenant_menu_items([..])`**: links, and typed user menu actions, which run under the tenant;
- **the tenant's billing**, in a panel with a [billing provider](tenant-billing.md);
- **the tenant's profile** and **the page that registers a tenant**, each for the users whom its policy lets in.

The list of tenants loads when the menu opens, as the optional shared prop `tenants`, so no visit reads the user's memberships. The menu's code loads in a chunk of its own, in a panel with tenants alone.

Add a link to the store's storefront to the menu with `tenant_menu_items`, which takes the [`MenuItem`](user-menu.md) values the user menu takes:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
# use halogen::{HasTenants, Tenant};
# use laravel::model::{BelongsToMany, model};
# #[model(route_key = "slug")]
# pub struct Store {
#     pub id: i64,
#     pub name: String,
#     pub slug: String,
#     #[belongs_to_many]
#     pub users: BelongsToMany<User>,
# }
# halogen::columns!(Store);
# impl Tenant for Store {
#     fn name(&self) -> String {
#         self.name.clone()
#     }
# }
# impl HasTenants<Store> for User {
#     async fn tenants(&self) -> laravel::Result<Vec<Store>> {
#         Store::query().get().await
#     }
#     async fn can_access_tenant(&self, _store: &Store) -> laravel::Result<bool> {
#         Ok(true)
#     }
# }
use halogen::{Icon, MenuItem, Panel};
use halogen_react::React;

use crate::models::User;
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

`tenant_registration::<RegisterStorePage>()` adds the [schema page](schema-pages.md) that registers a tenant, at its slug under the panel's own path, as `/admin/new`, outside any tenant. A user who belongs to no store lands there after the login, when its policy lets them in. The generator writes it for the model that `--model` names, or that the page's name holds:

```shell
laravel make:halogen-page RegisterStore --tenant-registration
```

The page it writes takes the store's name and slug, and its `submit` refuses a slug that one of the panel's own paths takes, checks that no other store has the slug, creates the store with the user as its first member, and leads to the new store's home:

```rust,standalone_crate {title="src/admin/pages/register_store.rs"}
# use app::*;
# use halogen::Tenant;
# use laravel::model::{BelongsToMany, model};
# #[model(route_key = "slug")]
# pub struct Store {
#     pub id: i64,
#     pub name: String,
#     pub slug: String,
#     #[belongs_to_many]
#     pub users: BelongsToMany<User>,
# }
# halogen::columns!(Store);
# impl Tenant for Store {
#     fn name(&self) -> String {
#         self.name.clone()
#     }
# }
use halogen::form::{Form, TextInput};
use halogen::json::{Map, Value};
use halogen::{ActionResult, Input};
use laravel::auth::{Access, policy};
use laravel::model::create;
use laravel::validation::{DatabaseRules, InvalidInput, Rule, Rules};
use serde::{Deserialize, Serialize};

use crate::models::User;

/// Opening and running a store is an admin's.
pub struct StorePolicy;

#[policy]
impl StorePolicy {
    pub fn create(user: &User) -> Access {
        match user.is_admin() {
            true => Access::allow(),
            false => Access::deny("Only an admin opens a store."),
        }
    }
}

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
        let input = Map::from_iter([("slug".to_owned(), Value::from(data.slug.as_str()))]);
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

The generator gives the page the tenant model's name in kebab case as its slug, here `store`. Its `mount` reads the tenant with `halogen::tenancy::key`, and its `submit` updates it:

```rust,standalone_crate {title="src/admin/pages/edit_store_profile.rs"}
# use app::*;
# use halogen::Tenant;
# use laravel::model::model;
# #[model(route_key = "slug")]
# pub struct Store {
#     pub id: i64,
#     pub name: String,
#     pub slug: String,
# }
# halogen::columns!(Store);
# impl Tenant for Store {
#     fn name(&self) -> String {
#         self.name.clone()
#     }
# }
# pub struct StorePolicy;
# #[laravel::auth::policy]
# impl StorePolicy {
#     pub fn update(user: &User) -> bool {
#         user.is_admin()
#     }
# }
use halogen::form::{Form, TextInput};
use halogen::{ActionResult, Input};
use serde::{Deserialize, Serialize};

use crate::models::User;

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

    async fn submit(_user: &User, profile: StoreProfile) -> laravel::Result<ActionResult> {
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

Each page is a schema page with its own policy, which decides who may register a tenant and who may edit one, as Filament's `tenantRegistration` and `tenantProfile` pages. The generated pages take the tenant model's policy, `create` for the one and `update` for the other. Neither page has an item in the sidebar: the tenant menu links to them. Add the store's other columns, such as its logo through a [`FileUpload`](../forms/file-upload.md), to the input, the form and the write.

Register both on the panel:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
# use halogen::entries::TextEntry;
# use halogen::form::Form;
# use halogen::{HasTenants, Input, Tenant};
# use laravel::model::model;
# use serde::{Deserialize, Serialize};
# #[model(route_key = "slug")]
# pub struct Store {
#     pub id: i64,
#     pub name: String,
#     pub slug: String,
# }
# halogen::columns!(Store);
# impl Tenant for Store {
#     fn name(&self) -> String {
#         self.name.clone()
#     }
# }
# impl HasTenants<Store> for User {
#     async fn tenants(&self) -> laravel::Result<Vec<Store>> {
#         Store::query().get().await
#     }
#     async fn can_access_tenant(&self, _store: &Store) -> laravel::Result<bool> {
#         Ok(true)
#     }
# }
# #[derive(Input, Serialize, Deserialize)]
# pub struct StoreName {
#     pub name: String,
# }
# #[halogen::page(slug = "new", policy = AdminPolicy::view_panel)]
# impl RegisterStorePage {
#     fn components(form: Form<StoreName>) -> Form<StoreName> {
#         form.components((TextEntry::new(StoreName::name),))
#     }
#     async fn mount(_user: &User) -> laravel::Result<StoreName> {
#         Ok(StoreName { name: String::new() })
#     }
# }
# #[halogen::page(slug = "store", policy = AdminPolicy::view_panel)]
# impl EditStoreProfilePage {
#     fn components(form: Form<StoreName>) -> Form<StoreName> {
#         form.components((TextEntry::new(StoreName::name),))
#     }
#     async fn mount(_user: &User) -> laravel::Result<StoreName> {
#         Ok(StoreName { name: String::new() })
#     }
# }
use halogen::Panel;
use halogen_react::React;

use crate::models::User;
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
