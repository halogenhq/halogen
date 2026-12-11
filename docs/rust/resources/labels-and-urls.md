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

Choose record labels, route segments and navigation placement while retaining the resource's typed links.

Start with a [registered resource](create-a-resource.md). [The route naming rule](../reference/routes.md) defines the words from which Halogen derives IDs and labels.

## Set the record labels

Override each name that differs from the model's derived name:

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

Labels supply headings, buttons, notifications and palette commands. Setting `model_label` also derives its plural and navigation label unless explicitly supplied; setting `plural_model_label` similarly derives navigation text.

Each label is words or a key of one of your [catalogs](../panels/languages.md#label-your-own-fields-from-a-catalog), such as `model_label = ShopText::TeamMember`, which resolves in the request's locale. Halogen derives nothing from a key's message, so a model label from a catalog needs `plural_model_label` and a plural from one needs `navigation_label`; the macro refuses to compile without them:

```text
a model label from a catalog derives no plural: give `plural_model_label` too
```

| Model | Slug | Model label | Navigation label |
|---|---|---|---|
| `Customer` | `customers` | customer | Customers |
| `OrderItem` | `order-items` | order item | Order Items |
| `Category` | `categories` | category | Categories |

Words split at lowercase-to-uppercase transitions and acronym boundaries; digits join the preceding word. English pluralization affects the final word. `Person` gives `people`; `Media` stays `media`. `HttpLog` and `HTTPLog` both give `http-logs`; declare labels when an acronym should display as **HTTP**. Rust spells OAuth identifiers `Oauth*`, so `OauthClient` derives `oauth-clients`.

## Arrange navigation

| Argument | Effect |
|---|---|
| `navigation_icon`, `navigation_active_icon` | Typed normal and active icons. |
| `navigation_group` | Value of the panel's labelled group type. |
| `navigation_sort` | Lowest positions first, then registration order. |
| `navigation_parent_item` | Parent resource navigation item. |
| `navigation = false` | Routes without a navigation item. |

For example, categories can sit beneath products:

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

The item's visibility follows `view_any`; hiding navigation doesn't remove its routes or replace authorization.

## Count work on the item [#show-a-badge-on-the-item]

Return an optional badge, using a scoped query for a count the user can reach:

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

Badge queries may be async and load after the page. Cluster members display badges in cluster sub-navigation.

## Name individual records

`record_title_attribute` supplies the title column for headings and pickers. Otherwise the route key supplies the title. Compose display text with a record title hook:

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

The attribute remains the searchable picker column. Page headings use catalog keys such as `resources.pages.create.title`. Label-derived wire keys are separate: relation groups and URL, client and notification actions split their labels into words and join them with dashes. For example, **View on blog** derives `view-on-blog`. [Panel languages](../panels/languages.md) covers catalog labels and overrides.

## Choose valid route segments

An explicit `slug` is lowercase ASCII letters and digits joined by single dashes. The macro checks declared and derived resource slugs at compilation. A name outside ASCII must declare a valid slug. Boot also checks slugs, including resources supplied through configuration, and rejects duplicate routes.

The model route key forms the record segment: products use slugs and orders use numbers. An unparseable key returns `404`. Tenant and cluster context add their respective URL prefixes; use [typed links](linking.md) rather than assembling them.

## Avoid reserved paths [#avoid-the-panels-own-paths]

Panel routes must remain distinct from resource, page and cluster slugs. A collision stops boot:

```text
CustomerResource's slug `uploads` is one of the panel's own paths, whose routes would shadow it: give it another
```

Reserved paths include auth flows, uploads, database notifications, queued runs, global search and broadcasting-related panel routes. Auth-page slugs follow their configured values. Activity and billing reserve their enabled page segments. Home dashboard endpoints reserve `actions` and `fields`.

Under records, `edit`, `actions`, `columns`, `relations` and `discussion` belong to built-in routes. Record pages and nested resources need different segments.

A slug supplied at runtime also fails boot when it breaks the naming rule:

```text
ReportsPage's slug `Http_Logs` isn't in kebab case, lowercase ASCII letters and digits joined by dashes: give it one that is
```

Declare a segment such as `http-logs`. The same boot check covers store-derived slugs the macro can't resolve.

## Join a cluster [#put-the-resource-in-a-cluster]

`cluster = SettingsCluster` adds the cluster path, breadcrumb and navigation context. A nested resource already belongs beneath its parent and can't also join a cluster. [Clusters](../panels/clusters.md) owns their declaration and registration.


## See also

- Reference: [Resource definition](definition.md)
- Explanation: [The schema and its renderers](../concepts/schema-and-renderers.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
