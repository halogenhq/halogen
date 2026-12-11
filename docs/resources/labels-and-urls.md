---
title: Set labels, URLs and navigation
description: Set resource labels and route segments, arrange navigation items and badges, and compose record titles.
type: how-to
related:
  - panels/navigation
  - panels/clusters
  - resources/linking
  - panels/languages
prerequisites:
  - resources
filament: Resource navigation
roadmap: [P50]
---

Choose the words, the navigation placement and the URLs that the team uses to reach a resource.

Before you start: [Create a resource](create-a-resource.md). Panel groups and their order are configured in [Organize the navigation](../panels/navigation.md).

## Rename the model

A resource's labels and slug derive from its model's name, and each can be set on its own. This resource presents user records as the shop's team:

```rust,standalone_crate {title="src/admin/resources/team.rs"}
# use app::*;
use halogen::Icon;
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};
use laravel::auth::policy;

use crate::models::User;

#[halogen::resource(
    model = User,
    policy = TeamPolicy,
    slug = "team",
    model_label = "team member",
    plural_model_label = "team",
    navigation_label = "Team",
    navigation_icon = Icon::UserCog,
    record_title_attribute = User::name
)]
impl TeamResource {
    fn form(form: Form<User>) -> Form<User> {
        form.components((TextInput::new(User::name).required().max_length(255),))
    }

    fn table(table: Table<User>) -> Table<User> {
        table.columns((TextColumn::new(User::name).sortable().searchable(),))
    }
}

/// Only an admin manages the team.
pub struct TeamPolicy;

#[policy]
impl TeamPolicy {
    pub fn view_any(user: &User) -> bool {
        user.is_admin()
    }

    pub fn create(user: &User) -> bool {
        user.is_admin()
    }

    pub fn update(user: &User, _member: &User) -> bool {
        user.is_admin()
    }

    pub fn delete(user: &User, member: &User) -> bool {
        user.is_admin() && user.id != member.id
    }
}
# fn main() {}
```

The labels supply buttons, headings, notifications and palette commands. `model_label` sets the plural and the navigation label with it unless they are set too, and `plural_model_label` sets the navigation label.

Without the arguments, each name derives from the model's name by [Halogen's naming rule](../reference/routes.md#how-names-become-urls), the same in every language Halogen runs in. The name splits into words before each capital, a run of capitals counting as one word; the slug joins the words with dashes and puts the last in the plural, and the labels join them with spaces:

| Argument | `Customer` | `OrderItem` | `Category` |
|---|---|---|---|
| `slug` | `customers` | `order-items` | `categories` |
| `model_label` | customer | order item | category |
| `plural_model_label` | customers | order items | categories |
| `navigation_label` | Customers | Order Items | Categories |

The plural follows English: `Person` is listed at `people`, and an uncountable word such as `Media` or `Staff` keeps its form. A model whose name holds an acronym derives the same names however the acronym is spelt, so `HttpLog` and `HTTPLog` both list at `http-logs` as "http log"; set `model_label = "HTTP log"` and `plural_model_label = "HTTP logs"` to show the acronym.

## Place the item in the navigation

| Argument | Purpose |
|---|---|
| `navigation_icon` | A typed [icon](../panels/icons.md), such as `Icon::Users` |
| `navigation_active_icon` | Icon used on the resource's active pages |
| `navigation_group` | Value of the panel's group enum, labelled through `HasLabel` |
| `navigation_sort` | Position within the group, lowest first |
| `navigation_parent_item` | Resource type whose item contains this one |
| `navigation = false` | Omit the item while retaining its routes |

Unsorted items follow sorted items in registration order. Typed groups and parents catch misspellings at compile time. For example, put categories beneath products:

```rust,ignore {title="src/admin/resources/categories.rs"}
#[halogen::resource(
    model = Category,
    policy = CategoryPolicy,
    simple,
    navigation_icon = Icon::FolderTree,
    navigation_active_icon = Icon::FolderOpen,
    navigation_group = Department::Catalog,
    navigation_parent_item = ProductResource,
    record_title_attribute = Category::name
)]
impl CategoryResource {
    // …
}
```

The item's visibility follows `view_any`.

## Show a badge on the item

Return an optional `Badge` from `navigation_badge`. Count through the resource scope so that the badge reflects the records the user can reach:

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::{Badge, Color};

use crate::models::{Order, OrderPolicy, OrderStatus, User};

#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    record_title_attribute = Order::number
)]
impl OrderResource {
    /// The orders paid for and waiting to be packed, when there are any.
    async fn navigation_badge(user: &User) -> laravel::Result<Option<Badge>> {
        let waiting = Self::scoped_query(user)?
            .filter(Order::status.eq(OrderStatus::Processing))
            .count()
            .await?;
        Ok((waiting > 0).then(|| Badge::new(waiting).color(Color::Warning)))
    }

    fn form(form: Form<Order>) -> Form<Order> {
        form.components((TextInput::new(Order::number).required().max_length(20),))
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table.columns((TextColumn::new(Order::number).searchable(),))
    }
}
# fn main() {}
```

The hook may be async. Badges load after the page, so their queries don't delay its first display. Cluster members show their badges in the [cluster's sub-navigation](#put-the-resource-in-a-cluster). [Scope the records a user sees](scoping.md#reuse-the-scope-in-your-own-code) explains `scoped_query`.

## Name each record

`record_title_attribute` supplies titles for headings, breadcrumbs, notifications, confirmations, recent records and relationship pickers. Without it, the route key supplies the title. Use `record_title` to compose a display title:

```rust,ignore {title="src/admin/resources/orders.rs"}
#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    record_title_attribute = Order::number
)]
impl OrderResource {
    fn record_title(order: &Order) -> String {
        format!("Order #{}", order.number)
    }

    // …
}
```

Searches and pickers still use `record_title_attribute` as their column. Page labels combine with the display title:

| Page | Heading | Breadcrumbs |
|---|---|---|
| List | Orders | None for a top-level list |
| Create | Create Order | Orders, Create |
| Edit | Edit Order #10263 | Orders, Order #10263, Edit |
| View | View Order #10263 | Orders, Order #10263, View |

Edit links the record breadcrumb to View when permitted. Catalog keys under `resources.pages.create`, `resources.pages.edit` and `resources.pages.view` provide titles and breadcrumb text. [Translate a panel](../panels/languages.md) describes catalog overrides.

## Change the URL

`slug = "team"` gives the resource `/admin/team`. A slug is one path segment in kebab case: lowercase ASCII letters and digits in words joined by single dashes. The compiler checks it. A declared slug such as `slug = "Team_Members"` fails with ``a resource's slug is one path segment in kebab case, lowercase ASCII letters and digits joined by dashes, such as `blog-posts` ``. A model whose name has letters outside ASCII derives a slug that isn't in kebab case, so it fails with `` `Café` gives the slug `café`, which isn't in kebab case: declare one with `slug = ".."` `` until it declares one.

The model's route key supplies the record segment. Orders use their number; products use their slug, such as `/admin/products/aria-headphones/edit`. An unparseable key answers `404`.

Tenant panels add the tenant segment or serve records on the [tenant's domain](../panels/tenant-domains.md). [Link to a resource's pages](linking.md) builds these URLs with typed keys.

## Avoid the panel's own paths

Resource, page and cluster slugs must be distinct and clear of the panel's own routes. Either problem prevents the boot:

```text
CustomerResource's slug `uploads` is one of the panel's own paths, whose routes would shadow it: give it another
```

Reserved segments include `logout`, `auth`, `email-change`, `impersonation`, `uploads`, `verify-email`, `password`, `database-notifications`, `multi-factor-authentication`, `queued-runs` and `global-search`. Home dashboard endpoints reserve `actions` and `fields`.

Auth page slugs are also reserved: `login`, `forgot-password`, `reset-password` and `register`, unless customized. An enabled activity page reserves `activity`; a billing provider reserves its billing slug, `billing` by default. Resource generation reports these collisions instead of writing an unreachable resource.

Under a record, `edit`, `actions`, `columns`, `relations` and `discussion` belong to record routes. [Record pages](record-pages.md) and [nested resources](nested-resources.md) must use other segments.

## Put the resource in a cluster

Set `cluster = SettingsCluster` to join a typed cluster. The resource uses the cluster's URL prefix, breadcrumb and navigation item. Its sub-navigation lists accessible members with their badges.

A nested resource already belongs under its parent, so it can't also name a cluster. [Group resources in a cluster](../panels/clusters.md) covers cluster declarations.

## See also

- How-to: [Organize the navigation](../panels/navigation.md)
- Reference: [`#[halogen::resource]`](resource-attribute.md)
- Reference: [Routes and query strings](../reference/routes.md)
- Reference: [Translation keys](../reference/translation-keys.md)
