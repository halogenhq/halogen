---
title: Set labels, URLs and navigation
description: Rename a resource's model, change its URL slug, place its item in the navigation with an icon and a badge, and name each record.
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

Name a resource the way your team talks about it, and put it where they look for it in the navigation.

Before you start: the resource exists ([Create a resource](create-a-resource.md)). The panel's groups and their order are the panel's ([Organize the navigation](../panels/navigation.md)).

## Rename the model

A resource takes its labels and its URL from the model's name. `Customer` gives "customer" and "customers", the item "Customers", and `/admin/customers`. Shop's team members log in as `User` records, and the shop calls them its team:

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

The panel uses the labels wherever it names the model: the page titles, the **New team member** button, the toasts, and the command palette, which offers "Create team member" while the list is open. Without the arguments:

| Argument | Default for `Customer` |
|---|---|
| `slug` | `customers`: the plural in kebab case, as `order-items` for `OrderItem` |
| `model_label` | "customer" |
| `plural_model_label` | "customers" |
| `navigation_label` | "Customers" |

## Place the item in the navigation

| Argument | Does |
|---|---|
| `navigation_icon = Icon::Users` | The item's icon, one of the [icons](../panels/icons.md) |
| `navigation_active_icon = Icon::UserCheck` | The icon while one of the resource's pages is open |
| `navigation_group = Department::Sales` | The group the item joins: a value of the panel's own enum of groups, which derives `halogen::HasLabel` |
| `navigation_sort = 3` | The item's place in its group, lowest first; items without one follow, in the order the panel registers them |
| `navigation_parent_item = OrderResource` | Shows the item under another resource's item |
| `navigation = false` | Leaves the resource out of the navigation; its pages stay reachable by URL |

The group is a typed value, so a misspelt group fails to compile. Shop keeps categories under products, since the team reaches for them while it edits the catalog:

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

The parent item is a resource's type, so a misspelt one fails to compile. An item shows only to users whom the resource's `view_any` allows.

## Show a badge on the item

`navigation_badge` puts a badge, such as a count, on the item, and may be `async`. The navigation loads its badges once the page has shown, so a slow count never holds up a visit. The team sees how many orders wait to be packed, counted through the resource's scope so the badge agrees with the list:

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

A resource in a [cluster](#put-the-resource-in-a-cluster) shows its badge on its item of the cluster's sub-navigation. [Scope the records a user sees](scoping.md#reuse-the-scope-in-your-own-code) covers `scoped_query`.

## Name each record

A record's title names it in the edit and View pages' headings and breadcrumbs, the toasts, the delete confirmation, the command palette's recent records, and the pickers that attach it. It is the value of the `record_title_attribute` column, or the record's route key without one. An order's number alone reads like any other number, so `record_title` builds its title from the record:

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

`record_title_attribute` stays the column that searches and pickers look in. Each page's title, heading and breadcrumbs come from the labels and the title:

| Page | Title and heading | Breadcrumbs |
|---|---|---|
| The list | "Orders" | None, since a lone crumb would repeat the heading |
| The create page | "Create Order" | Orders, Create |
| The edit page | "Edit Order #10263" | Orders, Order #10263, Edit |
| The View page | "View Order #10263" | Orders, Order #10263, View |

On the edit page, the record's crumb leads to its View page when the user may view it. The words come from the panel's catalog, under `resources.pages.create.title`, `resources.pages.edit.title` and `resources.pages.view.title` and their `breadcrumb` keys, which a language file changes ([Translate a panel](../panels/languages.md)).

## Change the URL

`slug` sets the resource's segment, as `slug = "team"` gives `/admin/team`. A record's segment is the model's route key, its `id` unless the model names another: Shop's orders use `#[model(route_key = "number")]`, so an order lives at `/admin/orders/10263`, and its products use their slug, as `/admin/products/aria-headphones/edit`. A key that doesn't parse as the route key's type answers `404`.

In a panel with tenants, every URL sits under the tenant's segment, as `/admin/acme/orders`, or on the tenant's own domain ([Serve tenants on their own domains](../panels/tenant-domains.md)). [Link to a resource's pages](linking.md) builds these URLs in code.

## Avoid the panel's own paths

A resource's slug sits beside the paths the panel serves itself. The panel won't boot when a resource, a page or a cluster takes one of them, and names the slug and who took it:

```text
CustomerResource's slug `uploads` is one of the panel's own paths, whose routes would shadow it: give it another
```

The panel's own paths are:

- `logout`, `auth`, `email-change`, `impersonation`, `uploads`, `verify-email`, `password`, `database-notifications`, `multi-factor-authentication`, `queued-runs` and `global-search`;
- the slugs of the login, password reset and registration pages: `login`, `forgot-password`, `reset-password` and `register`, unless the panel names them otherwise;
- `actions` and `fields`, which the home dashboard's header actions and filters take at the panel's root;
- `activity`, once the panel has its activity page;
- `billing`, or the slug the panel gives it, in a panel with a billing provider.

Two resources, pages or clusters with one slug fail the boot too, since only the first would be reachable. `make:halogen-resource` writes no resource for a model whose slug would be one of these, and warns instead.

Under a record, the record's own routes take `edit`, `actions`, `columns`, `relations` and `discussion`. No [record page](record-pages.md) and no [nested resource](nested-resources.md) may take one of them.

## Put the resource in a cluster

A cluster gathers resources and pages under one item of the navigation. `cluster = SettingsCluster` makes the resource a member of the `#[halogen::cluster]` it names:

- its pages live under the cluster's path, as `/admin/settings/shipping-zones`;
- it has no item of its own: the cluster's item stands for it, and is current on each of its pages;
- its pages start their breadcrumbs with the cluster's, and show the cluster's sub-navigation, with an item and its badge for each member the user may open.

A nested resource lives under its parent record, so `cluster` beside `parent` fails to compile. [Group resources in a cluster](../panels/clusters.md) declares the cluster.

## See also

- How-to: [Organize the navigation](../panels/navigation.md)
- Reference: [`#[halogen::resource]`](resource-attribute.md)
- Reference: [Routes and query strings](../reference/routes.md)
- Reference: [Translation keys](../reference/translation-keys.md)
