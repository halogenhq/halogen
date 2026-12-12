---
title: Set labels, URLs and navigation
description: Set resource labels, route segments, navigation items and badges, record titles and page headings, and register a resource twice.
type: how-to
related:
  - panels/navigation
  - panels/clusters
  - resources/linking
  - panels/breadcrumbs
  - panels/languages
prerequisites:
  - resources
filament: Resource navigation
---

Choose how a resource names its records and its pages, where its routes live and where its item sits in the navigation, while its typed links keep working.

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

The labels supply headings, buttons, notifications and palette commands. A `model_label` also gives the plural and the navigation label unless you set them, and a `plural_model_label` gives the navigation label.

Each label is words or a key of one of your [catalogs](../panels/languages.md#label-your-own-fields-from-a-catalog), such as `model_label = ShopText::TeamMember`, which resolves in the request's locale. Halogen derives nothing from a key's message, so a model label from a catalog needs `plural_model_label`, and a plural from one needs `navigation_label`. The macro refuses to compile without them:

```text
a model label from a catalog derives no plural: give `plural_model_label` too
```

| Model | Slug | Model label | Navigation label |
|---|---|---|---|
| `Customer` | `customers` | customer | Customers |
| `OrderItem` | `order-items` | order item | Order Items |
| `Category` | `categories` | category | Categories |

Words split where a lowercase letter meets a capital and at acronym boundaries, and digits join the word before them. English pluralization changes the last word: `Person` gives `people`, and `Media` stays `media`. `HttpLog` and `HTTPLog` both give `http-logs`, so declare the labels when an acronym should read **HTTP**. Rust spells OAuth identifiers `Oauth*`, so `OauthClient` derives `oauth-clients`.

## Arrange navigation

| Argument | Effect |
|---|---|
| `navigation_icon`, `navigation_active_icon` | Typed icons for the item and for the item of the open page. |
| `navigation_group` | A value of the panel's labelled group type. |
| `navigation_sort` | Lowest positions first, then the order of registration. |
| `navigation_parent_item` | The resource whose item holds this one. |
| `navigation = false` | Routes without a navigation item. |

Categories, for example, sit beneath products:

```rust,standalone_crate {title="src/admin/resources/categories.rs"}
# use app::*;
use halogen::Icon;
# use halogen::form::{Form, TextInput};
# use halogen::table::{Table, TextColumn};

use crate::admin::Department;
use crate::admin::resources::ProductResource;
use crate::models::{Category, CategoryPolicy};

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
#     fn form(form: Form<Category>) -> Form<Category> {
#         form.components((TextInput::new(Category::name).required(),))
#     }
#
#     fn table(table: Table<Category>) -> Table<Category> {
#         table.columns((TextColumn::new(Category::name),))
#     }
    // …
}
# fn main() {}
```

The item shows to the users whom `view_any` lets in. Hiding the item removes neither its routes nor their authorization. [Navigation](../panels/navigation.md) covers the panel's own items and groups.

## Count work on the item [#show-a-badge-on-the-item]

Return an optional badge, counted with the resource's scoped query, so that the count holds only the records the user reaches:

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

The badges load after the page, so a slow count never holds the page back. A cluster's members show their badges in the cluster's sub-navigation. A [nested resource's](nested-resources.md#count-records-on-the-parents-sub-navigation) badge takes the parent record as well as the user, and shows on its item of the parent record's sub-navigation.

## Name individual records

`record_title_attribute` names the column that titles a record and that pickers search; without it, the route key titles the record. A `record_title` function composes the title from the record when one column doesn't tell records apart:

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};
use laravel::db::Builder;

use crate::models::{Order, OrderPolicy, User};

#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    record_title_attribute = Order::number
)]
impl OrderResource {
    /// Each order reads with its customer, whom its title names.
    fn query(query: Builder<Order>, _user: &User) -> Builder<Order> {
        query.with(Order::customer)
    }

    /// "Order #10263 for Olivia Martin".
    fn record_title(order: &Order) -> String {
        match order.customer.try_loaded() {
            Some(customer) => format!("Order #{} for {}", order.number, customer.name),
            None => format!("Order #{}", order.number),
        }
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

Each record that a page sends carries its title, so the edit and View pages' headings, breadcrumbs and browser tabs, a row action's confirmation, the saved toast and a bulk action's outcome name the order and its customer. The attribute stays the column that pickers search.

`record_title` reads the record as the page loaded it, and isn't `async`: load what it names in the resource's `query`, as the sample loads the customer. A record that a save returns carries no loaded relations, so the saved toast falls back as the sample's `None` arm does. A relation manager's records take their titles from the related model's resource, so declaring `record_title` on a manager is a compile error.

## Word the page headings

A page's title, heading and last breadcrumb come from the catalog, such as `resources.pages.create.title`, over the resource's labels and the record's title. A `page_heading` function words them for one page, for the user, and for the record of an edit or View page:

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::HeadingPage;
use halogen::form::{Form, TextInput};
use halogen::schema::PageHeading;
use halogen::table::{Table, TextColumn};

use crate::models::{Order, OrderPolicy, OrderStatus, User};

#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    record_title_attribute = Order::number
)]
impl OrderResource {
    /// The list says when the team ships, and a shipped order's edit page says it has left.
    fn page_heading(page: HeadingPage<'_, Order>, _user: &User) -> laravel::Result<PageHeading> {
        Ok(match page {
            HeadingPage::Index => PageHeading {
                subheading: Some("Paid orders ship within two working days.".into()),
                ..PageHeading::default()
            },
            HeadingPage::Edit(order) if order.status == OrderStatus::Shipped => PageHeading {
                subheading: Some("This order has shipped: a change reaches the customer's receipt only.".into()),
                ..PageHeading::default()
            },
            _ => PageHeading::default(),
        })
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

| `PageHeading` field | Replaces |
|---|---|
| `title` | The browser tab's title, and the heading unless `heading` is set. |
| `heading` | The heading above the page. |
| `subheading` | The line under the heading, which pages have none of by default. |
| `breadcrumb` | The page's own breadcrumb, the last of the trail. |

A field left `None` keeps the page's default, and `PageHeading::default()` keeps them all. `HeadingPage` is `Index`, `Create`, `Edit(&record)` or `View(&record)`, with the record typed as the resource's model. The function may be `async` when the words come from a query, and runs on every visit to the page. A relation manager has no pages of its own, so declaring `page_heading` on a manager is a compile error. [Breadcrumbs](../panels/breadcrumbs.md) covers the rest of the trail.

## Register a resource twice [#register-a-configured-resource]

A configuration registers one resource more than once in a panel, each registration with its own slug, labels, query scope and create page. Declare a type that implements `ResourceConfiguration` and `Default`, whose default value configures the registration that `Panel::resource` adds, and name it with the `configuration` argument:

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::ResourceConfiguration;
use halogen::form::{Form, TextInput};
use halogen::i18n::Label;
use halogen::table::{Table, TextColumn};
use laravel::db::Builder;

use crate::models::{Order, OrderPolicy, OrderStatus, User};

/// The lists of orders: every order, and the packing queue, the orders paid for and waiting to be
/// packed, which no order starts in.
#[derive(Default)]
pub enum OrderList {
    #[default]
    All,
    Packing,
}

impl ResourceConfiguration for OrderList {
    fn slug(&self) -> Option<&str> {
        match self {
            Self::All => None,
            Self::Packing => Some("packing-queue"),
        }
    }

    fn plural_model_label(&self) -> Option<Label> {
        match self {
            Self::All => None,
            Self::Packing => Some("orders to pack".into()),
        }
    }

    fn navigation_label(&self) -> Option<Label> {
        match self {
            Self::All => None,
            Self::Packing => Some("Packing queue".into()),
        }
    }

    fn has_create_page(&self) -> bool {
        matches!(self, Self::All)
    }
}

#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    configuration = OrderList,
    record_title_attribute = Order::number
)]
impl OrderResource {
    fn query(query: Builder<Order>, _user: &User, list: &OrderList) -> Builder<Order> {
        match list {
            OrderList::All => query,
            OrderList::Packing => query.filter(Order::status.eq(OrderStatus::Processing)),
        }
    }

    fn form(form: Form<Order>) -> Form<Order> {
        form.components((TextInput::new(Order::number).required().max_length(20),))
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table.columns((TextColumn::new(Order::number).sortable().searchable(),))
    }
}
# fn main() {}
```

| `ResourceConfiguration` method | Changes | Default |
|---|---|---|
| `slug` | The registration's URL segment, in kebab case | The resource's slug |
| `model_label`, `plural_model_label` | The names of one record and of many, which the navigation label follows unless set | The resource's labels |
| `navigation_label` | The navigation item's label | The resource's |
| `has_create_page` | Whether the registration creates records: without one, its list offers no create, and its create page and its store answer `404` | `true` |

`query` and `page_heading` take the registration's configuration third, as `query` does here, to narrow its records and word its pages. Add the default registration with `resource` and each other one with `configured_resource`, over a resource that `with_configuration` builds:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
# use halogen::ResourceConfiguration;
# use halogen::form::{Form, TextInput};
# use halogen::table::{Table, TextColumn};
# use crate::models::{Order, OrderPolicy};
# #[derive(Default)]
# pub enum OrderList {
#     #[default]
#     All,
#     Packing,
# }
# impl ResourceConfiguration for OrderList {
#     fn slug(&self) -> Option<&str> {
#         match self {
#             Self::All => None,
#             Self::Packing => Some("packing-queue"),
#         }
#     }
# }
# #[halogen::resource(model = Order, policy = OrderPolicy, configuration = OrderList)]
# impl OrderResource {
#     fn form(form: Form<Order>) -> Form<Order> {
#         form.components((TextInput::new(Order::number).required(),))
#     }
#     fn table(table: Table<Order>) -> Table<Order> {
#         table.columns((TextColumn::new(Order::number),))
#     }
# }
use halogen::{Panel, ResourcePage};

use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .resource::<OrderResource>()
        .configured_resource(OrderResource::with_configuration(OrderList::Packing))
}

/// The URL of the packing queue's list, at `packing-queue` under the panel's path.
pub fn packing_queue() -> laravel::Result<String> {
    OrderResource::configured_url(&OrderList::Packing, ResourcePage::Index)
}
# fn main() {}
```

Each registration has its own pages, navigation item and routes, and a save redirects within the registration it came through. `configured_url` links to one of them, and `configured_url_in::<P>` to its pages in the panel `P`, while the typed `url` and `scoped_query` belong to the default registration. The first registration of a type stands for it where the type names it: a `NavigationItem::resource` item, a relationship's link and the global search, which finds each record once. The form, the table and the infolist are the resource's in every registration.

The panel refuses to boot when a configuration's slug isn't in kebab case or is another registration's. A nested resource lives under its parent record's pages, so it takes no `configuration`.

## Choose valid route segments

An explicit `slug` is lowercase ASCII letters and digits joined by single dashes. The macro checks declared and derived resource slugs as it compiles, and a name outside ASCII must declare a valid slug. The panel's boot checks the slugs again, those of resources that configuration supplies included, and refuses two routes at one path.

The model's route key is the record's segment: products use their slugs and orders their numbers. A key that doesn't parse answers `404`. A tenant or a cluster adds its own prefix to the URL, so use [typed links](linking.md) rather than writing the paths out.

The wire keys that come from labels are separate from slugs: relation groups and URL, client and notification actions split their labels into words and join them with dashes, so **View on blog** is `view-on-blog`. [Panel languages](../panels/languages.md) covers catalog labels and their overrides.

## Avoid reserved paths [#avoid-the-panels-own-paths]

The panel's own routes sit at the root of its path, beside the resources, pages and clusters. A fixed segment wins over a slug whatever the method, so a resource at one of them would answer the panel's route, or a `405` for a method that route doesn't take. The panel refuses to boot instead:

```text
CustomerResource's slug `uploads` is one of the panel's own paths, whose routes would shadow it: give it another
```

These first segments belong to the panel:

| Area | Segments |
|---|---|
| Signing in and the account | `logout`, `auth`, `password`, `confirm-password`, `verify-email`, `email-change`, `multi-factor-authentication`, `impersonation` |
| The panel's own endpoints | `uploads`, `database-notifications`, `queued-runs`, `global-search`, `locale`, `user-menu`, `tenant-menu`, `broadcasting`, `csp-reports`, `ready` |
| Integrations | `mcp`, `oauth`, `access-tokens`, `ai-clients` |

The login, registration and password reset pages take the slugs that the panel sets for them, `login`, `register`, `forgot-password` and `reset-password` unless configured otherwise. The activity log and billing take the segments of their pages once the panel turns them on, and a home dashboard's endpoints take `actions` and `fields`. A tenant's own slug sits at the same root, so a page that registers tenants checks it with [`tenancy::is_reserved_slug`](../tenancy/tenant-pages.md), which also holds `new` and `manifest.webmanifest`.

Under a record, `edit`, `columns`, `fields`, `actions`, `relations`, `discussion`, `access-tokens` and `ai-clients` belong to built-in routes, so record pages and nested resources take other segments, and a nested resource's slug isn't `create` either.

A slug that configuration supplies at run time fails the boot when it breaks the naming rule:

```text
ReportsPage's slug `Http_Logs` isn't in kebab case, lowercase ASCII letters and digits joined by dashes: give it one that is
```

Declare a segment such as `http-logs`. The same check covers the slugs of stores that the macro can't resolve.

## Join a cluster [#put-the-resource-in-a-cluster]

`cluster = SettingsCluster` adds the cluster's path, breadcrumb and navigation. A configured registration's slug sits under the cluster's path too. A nested resource already belongs beneath its parent and can't also join a cluster. [Clusters](../panels/clusters.md) covers declaring and registering them.

## See also

- Reference: [Resource definition](definition.md)
- Reference: [Resource, relationship and tenancy boot errors](../reference/boot-resources.md)
- Explanation: [The schema and its renderers](../concepts/schema-and-renderers.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
