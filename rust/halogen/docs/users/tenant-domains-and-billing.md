# Tenant Domains & Billing

Let users open and edit their stores, give each store its own domain, and ask it to subscribe.

## Introduction

Once your panel has [tenants](tenancy.md), such as the stores of our shop, a menu shows the current store and lets users switch to another. You may add your own links to it using the `tenant_menu_items` method. Create each link with `MenuItem::new`:

```rs title="src/admin/mod.rs"
.tenant::<Store>()
.tenant_menu_items([MenuItem::new("Storefront")
    .url("https://shop.example.com")
    .open_url_in_new_tab()
    .icon(Icon::Store)])
```

You may also add a page to open a store, a page to edit it, a domain for each store, and a subscription.

## The tenant menu

When a user switches to another store, they stay on the same page. If they were looking at a single record, they go to its list instead, because the record belongs to the first store.

### Running an action from the menu

An item may also run a [panel action](../actions/index.md), such as one that refreshes the storefront. Create it with `MenuItem::action`:

```rs title="src/admin/mod.rs"
.tenant::<Store>()
.tenant_menu_items([MenuItem::action::<RefreshStorefront>()])
```

Users who may not run the action don't see it. Two actions in this menu can't have the same name, and a link always needs an address.

To show your own component around the menu, use the [render hooks](../customization/render-hooks.md) `TenantMenuBefore` and `TenantMenuAfter`. To show it inside, use `TenantMenuItemsBefore` and `TenantMenuItemsAfter`.

### Labelling the current store

You may show a short line above the store's name by adding a `current_tenant_label` method to your store:

```rs title="src/models/store.rs"
fn current_tenant_label(&self) -> Option<String> {
    Some("Current store".to_owned())
}
```

### Hiding the other stores

If your users shouldn't switch from this menu, use `without_tenant_switcher`. The menu keeps the current store and your own items:

```rs title="src/admin/mod.rs"
.tenant::<Store>()
.without_tenant_switcher()
```

To remove the whole menu, use `without_tenant_menu`:

```rs title="src/admin/mod.rs"
.tenant::<Store>()
.without_tenant_menu()
```

Neither method takes access away. A user may still open their other stores by address.

## Opening a new store

You may let users open a store themselves. Create the page with this command:

```sh
cargo run -- make:halogen-page RegisterStore --tenant-registration
```

If Halogen can't tell the model from the page's name, add `--model=Store`. Then write the form, and save the store:

```rs title="src/admin/pages/register_store.rs" preview="A form with a Name field and a Slug field, both required."
use halogen::form::{Form, TextInput};
use halogen::{ActionResult, Input};
use laravel::model::create;
use laravel::validation::InvalidInput;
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
impl halogen::Page for RegisterStorePage {
    fn components(form: Form<NewStore>) -> Form<NewStore> {
        form.components((
            TextInput::new(NewStore::name).required().max_length(255),
            TextInput::new(NewStore::slug)
                .required()
                .regex("^[a-z0-9]+(?:-[a-z0-9]+)*$")
                .max_length(255)
                .unique_in(Store::slug),
        ))
    }

    async fn submit(user: &User, data: NewStore) -> laravel::Result<ActionResult> {
        if halogen::tenancy::is_reserved_slug(&data.slug) {
            return Err(InvalidInput::new()
                .with("slug", "This address is taken. Choose another.")
                .into());
        }
        let store = create!(Store {
            name: &data.name,
            slug: &data.slug,
        })
        .await?;
        store.users().attach(user).await?;
        Ok(ActionResult::none().redirect(halogen::tenancy::url(&store)?))
    }
}
```

This page is outside any store, at `/admin/new` in this example. When you write yours, take care of these:

- The slug becomes part of the address, so it must be unique. This form only accepts small letters, digits and dashes.
- The panel uses some words for addresses of its own, such as `new` and `login`. `tenancy::is_reserved_slug` tells you whether a slug is one of them. It doesn't know the slug of this page if you choose another than `new`, or the routes that you add yourself.

- Add the user to the store before you send them there with `tenancy::url`. Otherwise they get a `404`.

## Editing the current store

The page that edits a store works the same way. Create it with `--tenant-profile`, and load the store that the user is working in:

```rs title="src/admin/pages/edit_store_profile.rs"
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
impl halogen::Page for EditStoreProfilePage {
    fn components(form: Form<StoreProfile>) -> Form<StoreProfile> {
        form.components([TextInput::new(StoreProfile::name)
            .required()
            .max_length(255)])
    }

    async fn mount(_user: &User) -> laravel::Result<Option<StoreProfile>> {
        let store = current().await?;
        Ok(Some(StoreProfile { name: store.name }))
    }

    async fn submit(
        _user: &User,
        profile: StoreProfile,
    ) -> laravel::Result<ActionResult> {
        let mut store = current().await?;
        store.update().name(profile.name).await?;
        Ok(ActionResult::success("Saved"))
    }
}

/// The store that the request's URL names, which the panel checked the user belongs to.
async fn current() -> laravel::Result<Store> {
    Store::find_or_fail(halogen::tenancy::key::<Store>()?).await
}
```

### Adding both pages to the panel

Register the pages using `tenant_registration` and `tenant_profile`:

```rs title="src/admin/mod.rs"
.tenant::<Store>()
.tenant_registration::<RegisterStorePage>()
.tenant_profile::<EditStoreProfilePage>()
```

The tenant menu links to each page for the users who may open it. The pages don't appear in the sidebar. Give the store's page another slug than the user's [profile](profile.md).

## Giving each store a domain

You may give each store its own address, such as `audio.shop.example.com`, instead of putting it in the path. Pass the pattern to `tenant_domain`:

```rs title="src/admin/mod.rs"
.tenant::<Store>()
.tenant_domain("{tenant}.shop.example.com")
```

The pattern is a host with at least two parts, without `https://` or a port. One whole part must be `{tenant}`, so `shop-{tenant}.example.com` doesn't work. Halogen replaces it with the store's route key, so you can't also use `tenant_slug_attribute` or `tenant_route_prefix`.

Write each store's route key in lowercase letters, digits and hyphens, since it becomes part of a host.

You then need to prepare your server:

- Point the DNS of every store to your application, and serve them over TLS.
- Set `APP_URL` to the main address, such as `https://shop.example.com`. The login page and the page that opens a store stay there, unless the panel has a `domain` of its own.
- Set `SESSION_DOMAIN` to `.shop.example.com`, so a user stays logged in on every store.

Your application also refuses hosts that it doesn't know. The main host isn't part of the wildcard, so list both of them:

```rs title="src/app.rs"
use laravel::Application;
use laravel::foundation::ApplicationBuilder;

pub fn configure() -> ApplicationBuilder {
    Application::configure().with_middleware(|middleware, _| {
        middleware.trust_hosts(["shop.example.com", "*.shop.example.com"]);
    })
}
```



:::warning
Only share the session cookie between hosts that you control.
:::

## Asking for a subscription

### Adding a billing page

If your stores pay to use the panel, write a billing provider. It sends users to your payment service, and says whether their store has an active subscription:

```rs title="src/billing.rs"
use halogen::BillingProvider;
use laravel::http::{Redirect, Request, Response};
use laravel::prelude::IntoResponse;
use laravel::time::Timestamp;

use crate::models::{Store, Subscription};

/// The stores' billing: their subscriptions, and the payment service's portal.
pub struct Subscriptions;

impl BillingProvider<Store> for Subscriptions {
    async fn billing(
        &self,
        store: &Store,
        _request: &Request,
    ) -> laravel::Result<Response> {
        let portal = format!("https://billing.example.com/portal/{}", store.slug);
        Ok(Redirect::to(portal).into_response())
    }

    async fn is_subscribed(&self, store: &Store) -> laravel::Result<bool> {
        Subscription::query()
            .filter(Subscription::store_id.eq(store.id))
            .filter(Subscription::ends_at.gt(Timestamp::now()))
            .exists()
            .await
    }
}
```

Halogen calls the `billing` method when a user opens the billing page. It calls `is_subscribed` before it opens a page that needs a subscription.

Pass the provider to the panel using `tenant_billing_provider`:

```rs title="src/admin/mod.rs"
.tenant::<Store>()
.tenant_billing_provider(Subscriptions)
```

The tenant menu then has a **Billing** item. The page is at `billing` under the store's address, and you may change that using `tenant_billing_route_slug`:

```rs title="src/admin/mod.rs"
.tenant::<Store>()
.tenant_billing_provider(Subscriptions)
.tenant_billing_route_slug("subscription")
```

Use a single word of letters, digits, dashes and underscores that no page or resource uses yet.

### Closing the panel until a store pays

By default, a store may use the panel without a subscription. To change that, use `requires_tenant_subscription`:

```rs title="src/admin/mod.rs"
.tenant::<Store>()
.tenant_billing_provider(Subscriptions)
.requires_tenant_subscription()
```

If a store hasn't paid, its users can't open a page, save or run an action. Halogen sends them to the billing page with a `303` redirect and a message that says why. A JSON request gets a `402`. So does a request to the [HTTP API](../ai-and-api/http-api.md). A tool of the [MCP server](../ai-and-api/mcp-server.md) or the assistant gives the error `subscription_required`.

The billing page, logout, both profiles and the actions of the tenant menu stay open.

### Choosing which pages need it

A resource or a page may decide for itself. In this example, `requires_tenant_subscription = false` keeps the categories open to every store:

```rs title="src/admin/resources/categories.rs"
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Category, CategoryPolicy};

#[halogen::resource(
    model = Category,
    policy = CategoryPolicy,
    without_tenant_scope,
    requires_tenant_subscription = false, // [!code ++]
    simple,
    record_title_attribute = Category::name
)]
impl halogen::ResourceHooks for CategoryResource {
    fn form(form: Form<Category>) -> Form<Category> {
        form.components([TextInput::new(Category::name).required()])
    }

    fn table(table: Table<Category>) -> Table<Category> {
        table.columns([TextColumn::new(Category::name)])
    }
}
```

To sell only some pages, leave the panel open and write `requires_tenant_subscription = true` on those. A page with your own component uses the `REQUIRES_TENANT_SUBSCRIPTION` constant instead.

As soon as one of them says yes or no, the panel needs a billing provider.

## Available methods

These belong to the panel:

| Option | Method | Does |
|---|---|---|
| Menu items | `tenant_menu_items` | Add links and actions to the tenant menu. |
| Menu | `without_tenant_switcher`, `without_tenant_menu` | Hide the other tenants, or the whole menu. |
| Pages | `tenant_registration`, `tenant_profile` | Let users open a tenant and edit it. |
| Domain | `tenant_domain` | Give each tenant its own host. |
| Billing page | `tenant_billing_provider`, `tenant_billing_route_slug` | Add the page and choose its address. |
| Subscription | `requires_tenant_subscription` | Close the panel until a tenant pays. |

These belong to your own code:

| Option | Method | Does |
|---|---|---|
| Label | `current_tenant_label` | Show a line above the tenant's name. |
| Billing | `billing`, `is_subscribed` | Answer the billing page, and say who has paid. |
| Reserved words | `tenancy::is_reserved_slug` | Check a slug against the words that the panel uses. |
| One page | `requires_tenant_subscription` | Decide for one resource or page. |
