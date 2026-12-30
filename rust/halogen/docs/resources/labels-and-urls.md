# Labels & URLs

Name a resource and its records, arrange the sidebar and link to the right page, panel or action.

## Introduction

By default, Halogen names a resource after its model. The `User` model gives you a list called **Users** at `/admin/users`.

If your team calls each user a team member, you may change the names of one record and of the list using `model_label` and `plural_model_label`. The `navigation_label` method names the sidebar item, and `slug` sets the address:

```rs title="src/admin/resources/team.rs" preview="A Team list with a searchable Name column showing Olivia Martin and Sam Rivera."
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
impl halogen::ResourceHooks for TeamResource {
    fn form(form: Form<User>) -> Form<User> {
        form.components([TextInput::new(User::name).required().max_length(255)])
    }

    fn table(table: Table<User>) -> Table<User> {
        table.columns([TextColumn::new(User::name).sortable().searchable()])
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
```

The model keeps its name. You may change the labels later without changing the address.

## Arranging the sidebar

You may put related resources together using `navigation_group`, and choose the order of the groups using `navigation_groups` on the panel:

```rs title="src/admin/mod.rs"
use halogen::{Icon, NavigationGroup, Panel};
use halogen_react::React;

use crate::admin::resources::{
    CategoryResource, CustomerResource, OrderResource, ProductResource,
};
use crate::models::User;
use crate::policies::AdminPolicy;

/// A group of the sidebar, which each resource joins by value.
#[derive(Clone, Copy, Debug, PartialEq, Eq, halogen::HasLabel)]
pub enum Department {
    Sales,
    Catalog,
}

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .navigation_groups([
            NavigationGroup::new(Department::Sales).icon(Icon::ShoppingCart),
            NavigationGroup::new(Department::Catalog)
                .icon(Icon::Store)
                .collapsible(),
        ])
        .resource::<OrderResource>()
        .resource::<CustomerResource>()
        .resource::<ProductResource>()
        .resource::<CategoryResource>()
}
```

Inside a group, `navigation_sort` puts lower numbers first. To place Categories under Products, register both in the same group and set `navigation_parent_item` on Categories.

`navigation_icon` sets the item's icon, and `navigation_active_icon` another one for while the user is on that page:

```rs title="src/admin/resources/categories.rs"
use halogen::Icon;
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};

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
    navigation_sort = 2,
    record_title_attribute = Category::name
)]
impl halogen::ResourceHooks for CategoryResource {
    fn form(form: Form<Category>) -> Form<Category> {
        form.components([TextInput::new(Category::name).required()])
    }

    fn table(table: Table<Category>) -> Table<Category> {
        table.columns([TextColumn::new(Category::name)])
    }
    // …
}
```

Users only see the item if they may list the resource. If they may open Categories but not Products, Categories appears on its own.

### Hiding an item

To leave the resource out of the sidebar, use `navigation = false`:

```rs title="src/admin/mod.rs"
#[halogen::resource(model = Order, policy = OrderPolicy, navigation = false)]
```

This only hides the link. Anyone who may list the resource can still open its address, so use the [policy](../users/policies.md) to keep people out.

### Sharing a URL prefix

A [cluster](../panels/navigation.md) gives several pages a common address and navigation. Here Products joins the Catalog cluster using `cluster`:

```rs title="src/admin/resources/products.rs"
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::{Icon, Panel};
use halogen_react::React;

use crate::admin::clusters::CatalogCluster;
use crate::models::{Category, CategoryPolicy, Product, ProductPolicy, User};
use crate::policies::AdminPolicy;

#[halogen::resource(
    model = Product,
    policy = ProductPolicy,
    cluster = CatalogCluster,
    navigation_icon = Icon::Package,
    navigation_sort = 1,
    record_title_attribute = Product::name
)]
impl halogen::ResourceHooks for ProductResource {
    fn form(form: Form<Product>) -> Form<Product> {
        form.components([TextInput::new(Product::name).required()])
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table.columns([TextColumn::new(Product::name)])
    }
    // …
}

#[halogen::resource(
    model = Category,
    policy = CategoryPolicy,
    simple,
    cluster = CatalogCluster,
    navigation_icon = Icon::FolderTree,
    navigation_sort = 2,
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

fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .resource::<ProductResource>()
        .resource::<CategoryResource>()
}
```

### Showing a count

You may use `navigation_badge` to show a count beside a resource. This badge counts the orders waiting to be packed. It starts with `scoped_query`, so it only counts orders this user can reach:

```rs title="src/admin/resources/orders.rs"
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::{Badge, Color};

use crate::models::{Order, OrderPolicy, OrderStatus, User};

#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    record_title_attribute = Order::number
)]
impl halogen::ResourceHooks for OrderResource {
    /// The orders paid for and waiting to be packed, when there are any.
    async fn navigation_badge(user: &User, _: &()) -> laravel::Result<Option<Badge>> {
        let waiting = Self::scoped_query(user)?
            .filter(Order::status.eq(OrderStatus::Processing))
            .count()
            .await?;
        Ok((waiting > 0).then(|| Badge::new(waiting).color(Color::Warning)))
    }

    fn form(form: Form<Order>) -> Form<Order> {
        form.components([TextInput::new(Order::number).required().max_length(20)])
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table.columns([TextColumn::new(Order::number).searchable()])
    }
}
```

Return `None` to hide the badge when the queue is empty. The badge loads after the page, so a slow count doesn't hold it up.

A nested resource counts the records of the parent that is open. See [showing a count](nested-resources.md#showing-a-count) on a nested resource.

## Naming individual records

By default, a record's title is its route key, the value that identifies it in the address. To show a column instead, such as the team member's name, use `record_title_attribute`, as in the first example.

If one column isn't enough, use `record_title`. Load any relationship you read there using `query`. Here the title has the order number and the customer's name:

```rs title="src/admin/resources/orders.rs" preview="A View page titled Order #10263 for Ethan Carter with the order number below."
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};
use laravel::db::Builder;

use crate::models::{Order, OrderPolicy, User};

#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    record_title_attribute = Order::number
)]
impl halogen::ResourceHooks for OrderResource {
    fn query(query: Builder<Order>, _user: Option<&User>, _: &()) -> Builder<Order> {
        query.with(Order::customer)
    }

    fn record_title(order: &Order) -> String {
        match order.customer.try_loaded() {
            Some(customer) => {
                format!("Order #{} for {}", order.number, customer.name)
            }
            None => format!("Order #{}", order.number),
        }
    }

    fn form(form: Form<Order>) -> Form<Order> {
        form.components([TextInput::new(Order::number).required().max_length(20)])
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table.columns([TextColumn::new(Order::number).searchable()])
    }
}
```

Choose a title that everyone who may open the list may read. Search results, messages and the selects of other forms show it, even if the form hides the column's field from a user.

### Changing page headings

You may change the heading of the list and Create pages using `page_heading`. For Edit and View, `record_heading` also receives the record. This example says on the list when orders ship, and warns your team on the Edit page of a shipped order:

```rs title="src/admin/resources/orders.rs"
use halogen::RecordLessPage;
use halogen::form::{Form, Operation, TextInput};
use halogen::schema::PageHeading;
use halogen::table::{Table, TextColumn};

use crate::models::{Order, OrderPolicy, OrderStatus, User};

#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    record_title_attribute = Order::number
)]
impl halogen::ResourceHooks for OrderResource {
    /// The list says when the team ships.
    async fn page_heading(
        page: RecordLessPage,
        _user: &User,
        _: &(),
    ) -> laravel::Result<PageHeading> {
        Ok(match page {
            RecordLessPage::Index => PageHeading {
                subheading: Some("Paid orders ship within two working days.".into()),
                ..PageHeading::default()
            },
            _ => PageHeading::default(),
        })
    }

    /// A shipped order's edit page says it has left.
    async fn record_heading(
        operation: Operation,
        order: &Order,
        _user: &User,
        _: &(),
    ) -> laravel::Result<PageHeading> {
        Ok(match operation {
            Operation::Edit if order.status == OrderStatus::Shipped => PageHeading {
                subheading: Some(
                    "This order has shipped: a change reaches the customer's receipt only.".into(),
                ),
                ..PageHeading::default()
            },
            _ => PageHeading::default(),
        })
    }

    fn form(form: Form<Order>) -> Form<Order> {
        form.components([TextInput::new(Order::number).required().max_length(20)])
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table.columns([TextColumn::new(Order::number).searchable()])
    }
}
```

Only set the parts of `PageHeading` you want to change:

- The title appears in the browser tab. It's also the heading, unless you set one.
- The subheading appears below the heading.
- The breadcrumb is the last item in the trail.

## Registering the same resource twice

Suppose your packing team wants its own list of paid orders waiting to be packed. You may keep the usual Orders list and register the resource again at `/admin/packing-queue`.

Implement `ResourceConfiguration`, choose a default configuration and pass its type to `configuration` on the resource. In this example, `query` limits the queue to orders being processed, and `configured_table` keeps the status filter on the full list only.

Each registration allows creation, unless its `has_create_page` returns `false`. A configuration may also set its own `slug`, `model_label`, `plural_model_label`, `navigation_label`, `navigation_group`, `navigation_icon`, `navigation_sort` and `cluster`. The list's `index_header_actions` and both heading methods receive the configuration too:

```rs title="src/admin/resources/orders.rs"
use halogen::ResourceConfiguration;
use halogen::form::{Form, TextInput};
use halogen::i18n::Label;
use halogen::table::{SelectFilter, Table, TextColumn};
use laravel::db::Builder;

use crate::models::{Order, OrderPolicy, OrderStatus, User};

/// The lists of orders: every order, and the packing queue, the orders paid for and
/// waiting to be packed, which no order starts in.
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
impl halogen::ResourceHooks for OrderResource {
    fn query(
        query: Builder<Order>,
        _user: Option<&User>,
        list: &OrderList,
    ) -> Builder<Order> {
        match list {
            OrderList::All => query,
            OrderList::Packing => {
                query.filter(Order::status.eq(OrderStatus::Processing))
            }
        }
    }

    fn form(form: Form<Order>) -> Form<Order> {
        form.components([TextInput::new(Order::number).required().max_length(20)])
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table.columns([TextColumn::new(Order::number).sortable().searchable()])
    }

    fn configured_table(table: Table<Order>, list: &OrderList) -> Table<Order> {
        let table = Self::table(table);
        match list {
            OrderList::All => {
                table.filters([SelectFilter::new(Order::status).enum_options()])
            }
            OrderList::Packing => table,
        }
    }
}
```

Register the default with `resource`. Pass `OrderResource::with_configuration(OrderList::Packing)` to `configured_resource`. To link to the queue, use `configured_url` in the admin panel or `configured_url_in` for another panel:

```rs title="src/admin/mod.rs"
use halogen::{Panel, ResourcePage};
use halogen_react::React;

use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .resource::<OrderResource>()
        .configured_resource(OrderResource::with_configuration(OrderList::Packing))
}

/// The URL of the packing queue's list, at `packing-queue` under the panel's path.
pub fn packing_queue() -> laravel::Result<String> {
    OrderResource::configured_url(&OrderList::Packing, ResourcePage::Index)
}

pub fn queue_in<P: halogen::PanelId>() -> laravel::Result<String> {
    OrderResource::configured_url_in::<P>(&OrderList::Packing, ResourcePage::Index)
}
```

## Linking to a resource

In an address, the resource's slug names the list and the route key identifies one record. The store uses `#[model(route_key = "number")]` to identify orders by number. These paths start at the panel's address:

| Page | Path |
|---|---|
| List | `orders` |
| Create | `orders/create` |
| View | `orders/{number}` |
| Edit | `orders/{number}/edit` |

To build a link, pass `ResourcePage::Index`, `Create`, `View` or `Edit` to `url`. View and Edit take a reference to the route key:

```rs title="src/admin/links.rs"
use halogen::ResourcePage;

use crate::admin::resources::OrderResource;
use crate::models::Order;

pub fn edit_order(order: &Order) -> laravel::Result<String> {
    OrderResource::url(ResourcePage::Edit(&order.number))
}

pub fn order_links(order: &Order) -> laravel::Result<[String; 3]> {
    Ok([
        OrderResource::url(ResourcePage::Index)?,
        OrderResource::url(ResourcePage::Create)?,
        OrderResource::url(ResourcePage::View(&order.number))?,
    ])
}
```

The compiler checks the key's type. For example, a product uses its slug, so passing its numeric ID fails:

```rust,compile_fail
use halogen::ResourcePage;

use crate::admin::resources::ProductResource;
use crate::models::Product;

fn edit_url(product: &Product) -> laravel::Result<String> {
    // A product's URLs name it by its slug, not its id.
    ProductResource::url(ResourcePage::Edit(&product.id))
}
```

```text
error[E0308]: mismatched types
```

Pass `&product.slug` instead.

When someone follows a link, the page checks their [scope and permission](../users/authorization.md). A key outside the scope returns `404`. You may use the same link in a notification:

```rs title="src/notifications.rs"
use halogen::{Icon, Notification, NotificationAction, ResourcePage, Status};

use crate::admin::resources::OrderResource;
use crate::models::Order;

/// `notification` about `order`, with a link to the order.
pub fn about_order(
    notification: Notification,
    order: &Order,
) -> laravel::Result<Notification> {
    let url = OrderResource::url(ResourcePage::Edit(&order.number))?;
    Ok(notification
        .body(format!("Order #{}", order.number))
        .status(Status::Info)
        .icon(Icon::ShoppingCart)
        .actions([NotificationAction::new("Open the order")
            .url(url)
            .mark_as_read()]))
}
```

### Choosing a panel

By default, `url` links to the `Admin` panel. To choose another one, use `url_in` with that panel's ID type:

```rs title="src/admin/links.rs"
use halogen::ResourcePage;

use crate::admin::resources::OrderResource;
use crate::models::Order;

/// The order in the warehouse's panel, whose ID type is `Warehouse`.
pub fn in_the_warehouse(order: &Order) -> laravel::Result<String> {
    OrderResource::url_in::<Warehouse>(ResourcePage::Edit(&order.number))
}

pub fn warehouse_links(order: &Order) -> laravel::Result<[String; 3]> {
    Ok([
        OrderResource::url_in::<Warehouse>(ResourcePage::Index)?,
        OrderResource::url_in::<Warehouse>(ResourcePage::Create)?,
        OrderResource::url_in::<Warehouse>(ResourcePage::View(&order.number))?,
    ])
}
```

A [tenant](../users/tenancy.md) may change the path or the host. Outside a request, call `url` inside the panel's `in_tenant`. A [nested resource](nested-resources.md#linking-from-elsewhere) also needs its parent: pass the parent's route key as the first argument of `url`.

A [simple resource](listing-records.md#simple-resources) has no Create or Edit page, so these links open the list with `?create=1` or `?edit={key}`, which opens the modal.

### Opening an action

Use `action_url` to open an action's modal. For example, a link in an email may take the user to the shipping action for one order:

```rs title="src/mail/to_ship.rs"
use crate::admin::actions::MarkAsShipped;
use crate::admin::resources::OrderResource;
use crate::models::Order;

/// Open the shipping action for this order.
pub fn ship_link(order: &Order) -> laravel::Result<String> {
    OrderResource::action_url::<MarkAsShipped>(&order.number)
}
```

If an action needs no input, a notification may run it directly using `NotificationAction::run`. For example, your team may ship an order as soon as it's paid:

```rs title="src/payments.rs"
use halogen::{Notification, NotificationAction, Status};

use crate::admin::actions::MarkAsShipped;
use crate::admin::resources::OrderResource;
use crate::models::Order;

fn payment_cleared(order: &Order) -> laravel::Result<()> {
    Notification::new(format!("Order #{} is paid", order.number))
        .status(Status::Success)
        .actions([NotificationAction::new("Mark as shipped")
            .button()
            .run::<OrderResource, MarkAsShipped>(&order.number)?
            .close()])
        .send()
}
```

### Filling in a form from a link

If someone starts an order from a customer's page, you already know which customer to select. You may fill in that field on Create using `create_url_with`:

```rs title="src/admin/links.rs"
use crate::admin::resources::OrderResource;
use crate::models::{Customer, Order};

/// The order form, with `customer` chosen.
pub fn new_order_for(customer: &Customer) -> laravel::Result<String> {
    OrderResource::create_url_with(|data| {
        data.insert(Order::customer_id, customer.id)
    })
}
```

:::warning
Anyone who sees the link can read the values in it. Only add values that you are happy to share.
:::

Halogen validates the form when the user saves, whatever the link filled in.

## Registering routes

Register the panel with your application. Halogen uses `routing().routes()` so it can run its own middleware:

```rs title="src/app.rs"
use laravel::Application;
use laravel::foundation::ApplicationBuilder;

pub fn configure() -> ApplicationBuilder {
    Application::configure().with_providers(|providers| {
        providers.add(crate::admin::panel());
    })
}
```

Don't wrap the panel in a second Inertia middleware. The two may disagree on the asset version, and every visit then fails.

To add a middleware of your own, use `middleware` for all [panel routes](../panels/index.md), or `auth_middleware` for the routes behind the login. If guests may read a resource, the second one runs for them too, without a user.

You may set the panel's [language](../panels/languages.md) with `locale`, or choose one for each request with `locale_with`.

### Keeping links stable

Halogen makes a slug from the model's name, with the plural that Laravel's string helpers give. For example, `OrderItem` gives `order-items` and `HTTPLog` gives `http-logs`. If you rename the model, the address changes with it.

To keep an address, set the slug yourself. Use lowercase ASCII letters and digits joined by single hyphens. Halogen refuses a slug that another resource uses, or one it needs itself, such as `uploads` and `global-search`. To check the slug of a tenant, use `tenancy::is_reserved_slug`.

For [pages](../panels/custom-pages.md), set `slug` on a schema page or `SLUG` on a custom page. Link to either with `url` or `url_in`. A cluster's `slug` fixes the shared prefix. Set `#[action(id = "..")]` and `#[widget(name = "..")]` to keep action links and widget names stable.

See the [route catalogue](../shared/routes.md) for account pages, assets, health checks, HTTP methods and throttles. In the [query string](../shared/records-and-queries.md), `page=2` opens the second page of a list. For a table on another page, use `table[page]=2`.

## Available methods

These methods name resources, build links and keep paths stable across the panel.

| Option | Method | Does |
|---|---|---|
| Labels | `model_label`, `plural_model_label`, `navigation_label` | Name one record, the list and the sidebar item. |
| Path | `slug` | Set a stable URL segment. |
| Groups | `navigation_groups`, `navigation_group` | Order groups and choose one. |
| Placement | `navigation_parent_item`, `navigation_sort` | Nest or order items. |
| Icons | `navigation_icon`, `navigation_active_icon` | Set the usual and active icons. |
| Visibility | `navigation = false` | Keep the routes and hide the item. |
| Cluster | `cluster` | Share a path and navigation. |
| Count | `navigation_badge`, `scoped_query` | Count records for the user or parent. |
| Title | `record_title_attribute`, `record_title` | Use a column or compose a title. |
| Scope | `query` | Load relationships or restrict a registration. |
| Headings | `page_heading`, `record_heading` | Customize the title, heading, subheading and breadcrumb. |
| Configuration | `configuration`, `configured_table`, `has_create_page` | Vary the list and creation by registration. |
| Registration | `resource`, `with_configuration`, `configured_resource` | Register the default and the alternative. |
| Registration links | `configured_url`, `configured_url_in` | Link to the queue. |
| Page | `url` | Build a link to a resource page. |
| [Related records](record-pages.md#linking-to-the-related-records) | `relation_url`, `relation_url_in` | Link to a manager's page of a record. |
| Nested page | `url` | Name the parent when you link to a nested page. |
| Other panel | `url_in` | Choose the panel explicitly. |
| Action | `action_url`, `NotificationAction::run` | Open a modal or run an action from a notification. |
| Initial values | `create_url_with` | Fill in a field from the link. |
| Route key | `#[model(route_key = …)]` | Choose the value that identifies a record. |
| Tenant paths | `tenancy::is_reserved_slug` | Check whether a tenant may use a path. |
| Middleware | `middleware`, `auth_middleware` | Run middleware on all routes or on those behind the login. |
| Language | `locale`, `locale_with` | Choose the language for the panel or request. |
| Page and cluster paths | `slug`, `SLUG` | Fix the path of a page or cluster. |
| Page links | `url`, `url_in` | Link to a schema or custom page. |
| Action and widget names | `id`, `name` | Keep the same identifier through a rename. |
