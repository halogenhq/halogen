# Navigation

Arrange the sidebar in groups and clusters, add your own links and counts, and customize the user menu.

## Introduction

By default, every resource, page and dashboard you register gets an item in the sidebar. You don't need to write the menu yourself. A [nested resource](../resources/nested-resources.md) is the exception, because users reach it from its parent record.

Users only see the items they may open, because Halogen asks each page's policy first.

As the menu grows, you may put related items in groups. Name the groups on the panel using the `navigation_groups` method:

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

A resource joins a group with its own `navigation_group` option, as [shown below](#arranging-the-items).

## Grouping items

Items without a group come first in the sidebar. The groups follow in the order you name them. If an item uses a group that you didn't name on the panel, that group comes last.

The groups in this example are an enum, so a misspelt group doesn't compile. You may also use plain text. To add one group at a time, use `navigation_group`.

An `icon` represents the group when the sidebar is collapsed. When the sidebar is open, you see the icon of each item instead.

### Folding a group

You may let users fold a group away using `collapsible`, and their browser remembers it. If a group is rarely used, you may fold it from the start using `collapsed`:

```rs title="src/admin/mod.rs"
.navigation_groups([NavigationGroup::new(Department::Catalog)
    .icon(Icon::Store)
    .collapsed()])
```

## Arranging the items

Each resource decides how its own item looks and where it goes. You may set these options on the resource:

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
    navigation_group = Department::Catalog,
    navigation_parent_item = ProductResource,
    navigation_icon = Icon::FolderTree,
    navigation_active_icon = Icon::FolderOpen,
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

- `navigation_label` changes the text, which is otherwise the plural name of the resource.
- `navigation_icon` sets the icon, and `navigation_active_icon` sets another one for when the page is open.
- `navigation_group` puts the item in a group.
- `navigation_sort` sets its place in the group. Lower numbers come first, and items without a number come last.

A page has the same options.

If you don't want an item at all, use `navigation = false`. The page stays available to anyone who has its link and may open it.

### Showing a count

You may show a number beside an item, such as how many orders wait for payment. Return a badge from `navigation_badge`, or `None` to show nothing:

```rs title="src/admin/resources/orders.rs"
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::{Badge, Color, Icon};

use crate::admin::Department;
use crate::models::{Order, OrderPolicy, OrderStatus, User};

#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    navigation_icon = Icon::ShoppingCart,
    navigation_group = Department::Sales,
    navigation_sort = 1,
    record_title_attribute = Order::number
)]
impl halogen::ResourceHooks for OrderResource {
    fn form(form: Form<Order>) -> Form<Order> {
        form.components([TextInput::new(Order::number).required()])
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table.columns([TextColumn::new(Order::number)])
    }

    async fn navigation_badge(user: &User, _: &()) -> laravel::Result<Option<Badge>> {
        let pending = OrderResource::scoped_query(user)?
            .filter(Order::status.eq(OrderStatus::Pending))
            .count()
            .await?;
        Ok((pending > 0).then(|| {
            Badge::new(pending)
                .color(Color::Warning)
                .tooltip("Pending orders")
        }))
    }
}
```

Start the query from the resource's own scope, so that users only count the records they may see.

The count loads after the page, so a slow query doesn't delay it. If a query fails, the item shows no badge and Laravel reports the error. When the sidebar is collapsed, a dot takes the place of the number.

A badge is in the primary color unless you call `color`. The text in `tooltip` appears when the user points at it.

### Placing an item under another

If a resource belongs to another one, you may show it below that item using `navigation_parent_item`. The first example in this section does this, so **Categories** appears under **Products**.

Both items must be in the same group, and there is only one level: a child can't have children. If a user may open the child but not its parent, the child takes the parent's place.

## Adding your own links

You may add any link to the sidebar using the `navigation_item` method. In this example, one link opens the form that creates an order, and the other opens the store itself:

```rs title="src/admin/mod.rs"
.resource::<OrderResource>()
.navigation_item(
    NavigationItem::new("New order")
        .url_with(|_user: &User| OrderResource::url(ResourcePage::Create))
        .icon(Icon::CirclePlus)
        .group(Department::Sales)
        .sort(0)
        .visible_for(OrderPolicy::create),
)
.navigation_item(
    NavigationItem::new("Storefront")
        .url("https://shop.example.com")
        .open_url_in_new_tab()
        .icon(Icon::ExternalLink),
)
```

These methods set where the link leads and who sees it:

- `url` takes a fixed address, and `url_with` builds one that depends on the user or on a page of the panel.
- `open_url_in_new_tab` keeps the panel open.
- `visible_for` shows the link to some users only. This only hides the link, so the page behind it needs a rule of its own.

Unless the link opens in a new tab, the panel opens an address below its own path as one of its pages. Give a [page of your own HTML](custom-pages.md#own-html) an address outside it, or open it in a new tab.

These methods place the link and change how it looks:

- `group` sets its group, and `sort` its position in the group.
- `parent_item` shows it below another item.
- `badge_with` adds a count.
- `active_icon` sets the icon for when the page is open.

### Changing an existing item

Sometimes you want to change the item of a resource for one panel only. You may replace it with an item made from the resource:

```rs title="src/admin/mod.rs"
.resource::<ProductResource>()
.resource::<CategoryResource>()
.navigation_item(
    NavigationItem::resource::<CategoryResource>()
        .parent_item::<ProductResource>(),
)
```

You may do the same for a page with `NavigationItem::page`, or for a cluster with `NavigationItem::cluster`. The resource or page must be registered on the panel, and may have only one such item.

Your item keeps the label, icon and place of the original unless you change them. The original access rule always applies, and `visible_for` may only hide the item from more users.

`NavigationItem::activity` does this for the [activity log](../resources/activity-log.md).

## Building the menu for each user

If admins and staff need different menus, you may build the whole menu yourself using `navigation_with`. Your function receives the user:

```rs title="src/admin/mod.rs"
.dashboard::<ShopDashboard>()
.resource::<OrderResource>()
.resource::<CustomerResource>()
.resource::<ProductResource>()
.resource::<CategoryResource>()
.navigation_with(|builder, user: &User| {
    let builder = builder.items([NavigationItem::page::<ShopDashboard>()]);
    match user.role {
        Role::Admin => builder
            .group(
                NavigationGroup::new(Department::Sales)
                    .icon(Icon::ShoppingCart),
                [
                    NavigationItem::resource::<OrderResource>(),
                    NavigationItem::resource::<CustomerResource>(),
                ],
            )
            .group(
                NavigationGroup::new(Department::Catalog).icon(Icon::Store),
                [
                    NavigationItem::resource::<ProductResource>(),
                    NavigationItem::resource::<CategoryResource>(),
                ],
            ),
        Role::Staff => builder.items([
            NavigationItem::resource::<OrderResource>(),
            NavigationItem::resource::<CustomerResource>(),
            NavigationItem::resource::<ProductResource>(),
        ]),
    }
})
```

Add items without a group using `items`, and a group with its items using `group`. This replaces the automatic menu, so an item that you leave out doesn't appear. Policies still apply to the ones you add.

## Moving the menu

### Showing the menu at the top

If your panel has few pages, you may show the menu in the top bar using `top_navigation`. Each group becomes a menu that opens:

```rs title="src/admin/mod.rs"
.resource::<OrderResource>()
.top_navigation()
```

On a small screen, the same items open from the side.

### Hiding the top bar

You may remove the top bar using `without_topbar`. The user menu and the notification bell then move to the bottom of the sidebar, and the breadcrumbs to the top of the page:

```rs title="src/admin/mod.rs"
.without_topbar()
```

### Hiding the menu

If a panel has a single page, it may not need a menu. You may remove it using `without_navigation`. All pages keep their addresses:

```rs title="src/admin/mod.rs"
.without_navigation()
```

You may use only one of these three methods, since each of them needs what another removes. To change the width of the sidebar or how it folds, read the [appearance page](appearance.md#layout).

## Grouping pages in a cluster

A cluster puts several pages behind one item in the sidebar. The pages share a part of their address, and each shows a small menu that leads to the others. For example, products and categories may be together under **Catalog**:

```rs title="src/admin/clusters/catalog.rs"
use halogen::Icon;

/// The catalog: the products, their categories, and what runs low.
#[derive(halogen::Cluster)]
#[cluster(navigation_icon = Icon::Store, navigation_sort = 2)]
pub struct CatalogCluster;
```

The cluster's name and address come from the struct's name, so `CatalogCluster` gives **Catalog** at `catalog`. In the `cluster` attribute you may set `slug`, `title`, `navigation_label`, `navigation_icon`, `navigation_group`, `navigation_sort` and `breadcrumb`.

Then tell each resource which cluster it belongs to, using `cluster`:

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

Products are then at `/admin/catalog/products`. You don't register the cluster itself, because it appears with its first member. The members are in the order of their `navigation_sort`.

When someone opens `/admin/catalog`, they go to the first page they may see. If there is none, they get a `403` response.

A member can't have a group, a parent item or an active icon, since its item isn't in the sidebar. A resource nested under another one can't join a cluster.

### Adding a page to a cluster

A [settings page](custom-pages.md) joins with `cluster` in its attribute. A page you draw yourself names the cluster in its `CLUSTER` constant:

```rs title="src/admin/pages/stock_count.rs"
use std::future::Future;

use halogen::PanelPage;
use halogen::cluster::ClusterInfo;
use halogen::custom::CustomPage;
use halogen::i18n::Label;
use laravel::auth::{Ability, Access};

use crate::admin::clusters::CatalogCluster;
use crate::models::{ProductPolicy, User};

/// The count that the team walks the shelves with.
pub struct StockCountPage;

impl PanelPage for StockCountPage {
    type User = User;
    const SLUG: &'static str = "stock-count";
    const CLUSTER: Option<ClusterInfo> = Some(ClusterInfo::of::<CatalogCluster>());

    fn title() -> Label {
        "Stock count".into()
    }
}

impl CustomPage for StockCountPage {
    type Props = ();
    type Query = ();

    const COMPONENT: &'static str = "StockCount";

    fn authorize(
        user: &User,
    ) -> impl Future<Output = laravel::Result<Access>> + Send {
        Ability::check(ProductPolicy::view_any, Some(user), ())
    }

    async fn props(_user: &User, _query: ()) -> laravel::Result<()> {
        Ok(())
    }
}
```

The home dashboard can't join, because its address is the panel's own.

### Letting the application choose

If you write a [plugin](../plugins/build-a-plugin.md), you don't know which cluster the application has. You may let it choose. Keep a `Placement` on the plugin, and pass it to what you register using `placement`:

```rs title="src/admin/plugins/low_stock.rs"
use halogen::{Cluster, Panel, Placement, Plugin};

use crate::models::User;

/// Lists the products that run low, in the cluster that the application chooses.
#[derive(Default)]
pub struct LowStock {
    placement: Placement,
}

impl LowStock {
    pub fn cluster<C: Cluster>(mut self) -> Self {
        self.placement = self.placement.cluster::<C>();
        self
    }
}

impl Plugin<User> for LowStock {
    const ID: &'static str = "low-stock";
    const SCHEMA: u32 = 1;
    type Config = ();

    fn register(&self, panel: Panel<User>, _config: &()) -> Panel<User> {
        panel.page_with::<LowStockPage>(|page| page.placement(&self.placement))
    }
}
```

The application then names its cluster when it adds the plugin:

```rs title="src/admin/mod.rs"
.plugin_with(LowStock::default().cluster::<CatalogCluster>())
```

### Placing the cluster's menu

The menu of a cluster is beside the content, at the start. You may move it to the other side, or show it as tabs above the content, using `sub_navigation_position`:

```rs title="src/admin/mod.rs"
.sub_navigation_position(SubNavigationPosition::Top)
```

### Showing a count on a cluster

A cluster has no count of its own. To add one, replace its item in the sidebar. Its members keep their own counts:

```rs title="src/admin/mod.rs"
.resource::<ProductResource>()
.navigation_item(NavigationItem::cluster::<CatalogCluster>().badge_with(
    |user: User| async move {
        let low = ProductResource::scoped_query(&user)?
            .filter(Product::stock.le(5))
            .count()
            .await?;
        Ok((low > 0).then(|| {
            Badge::new(low)
                .color(Color::Danger)
                .tooltip("Products low on stock")
        }))
    },
))
```

## Breadcrumbs

Above its title, a page shows where the user is. For example, the edit page of an order shows **Orders**, then the order, then **Edit**. In a cluster, the name of the cluster comes first.

To change the cluster's part, use `breadcrumb` on the cluster. To change how a record is named, read [naming individual records](../resources/labels-and-urls.md#name-individual-records).

You may also change the last part of a resource's page, using `page_heading` or `record_heading`. The [same page](../resources/labels-and-urls.md#changing-page-headings) shows how.

If you don't want breadcrumbs, you may remove them from every page using `without_breadcrumbs`:

```rs title="src/admin/mod.rs"
.without_breadcrumbs()
```

## The user menu

The user menu opens from the user's picture. It holds a link to the [profile page](../users/profile.md) if there is one, the choice between light and dark, the languages and the logout button.

You may add links and actions to it using `user_menu_items`. The items of each call form a group of their own:

```rs title="src/admin/mod.rs"
use halogen::action::PanelAction;
use halogen::{Action, ActionDefinition, ActionResult, Color, Icon, MenuItem, Panel};
use halogen_react::React;
use laravel::auth::Access;
use laravel::time::ToSpan;

use crate::models::{Order, OrderStatus, User};
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .user_menu_items([
            MenuItem::new("Storefront")
                .url("https://shop.example.com")
                .open_url_in_new_tab()
                .icon(Icon::Store),
            MenuItem::new("Help center")
                .url("https://help.shop.example.com")
                .open_url_in_new_tab()
                .icon(Icon::LifeBuoy),
        ])
        .user_menu_items([MenuItem::action::<CancelUnpaidOrders>()])
}

/// Cancels the orders still waiting for their payment a week after they were placed.
#[derive(Action)]
pub struct CancelUnpaidOrders;

impl PanelAction<User> for CancelUnpaidOrders {
    type Input = ();

    fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
        definition
            .label("Cancel unpaid orders")
            .icon(Icon::CircleX)
            .color(Color::Danger)
            .requires_confirmation()
            .modal_description("Orders pending for more than 7 days are cancelled.")
    }

    async fn authorize(user: &User) -> laravel::Result<Access> {
        Ok(if user.is_admin() {
            Access::allow()
        } else {
            Access::deny("Only an admin cancels orders.")
        })
    }

    async fn handle(_user: &User, _input: ()) -> laravel::Result<ActionResult> {
        let unpaid = Order::query()
            .filter(Order::status.eq(OrderStatus::Pending))
            .filter(Order::placed_at.lt(laravel::now() - 7.days()))
            .get()
            .await?;
        let count = unpaid.len();
        for mut order in unpaid {
            order.update().status(OrderStatus::Cancelled).await?;
        }
        Ok(ActionResult::success(format!(
            "Cancelled {count} unpaid orders."
        )))
    }
}
```

A link has the same options as one in the sidebar: `url`, `open_url_in_new_tab`, `icon` and `visible_for`. You may also give it a `color`, such as red for something that can't be undone.

To add an [action](../actions/index.md) instead of a link, use `MenuItem::action`. It runs on the server and may ask for confirmation first. Its label comes from the action, and users who may not run it don't see it. Two actions in the menu can't have the same name.

### Offering languages

If your panel speaks more than one language, users may choose theirs from this menu:

```rs title="src/admin/mod.rs"
.translations("es", r#"{ "resources.created": "Creado" }"#)
.locales(["en", "es"])
```

The [languages page](languages.md) explains how to translate the panel and save the choice.

### Changing the name and picture

By default, Halogen reads the user's `name`, or the field they log in with if there is no name. For the picture it reads `avatar_url`, and shows the user's initials if it is empty. You may change both using `user_name_with` and `user_avatar_with`:

```rs title="src/admin/mod.rs"
.user_name_with(|user: &User| {
    format!("{} ({})", user.name, user.role.label())
})
.user_avatar_with(|user: &User| Some(format!("/avatars/{}.png", user.id)))
```

### Moving or removing the menu

You may move the menu from the top bar to the bottom of the sidebar using `user_menu_position`:

```rs title="src/admin/mod.rs"
.user_menu_position(UserMenuPosition::Sidebar)
```

To remove it, use `without_user_menu`:

```rs title="src/admin/mod.rs"
.without_user_menu()
```

This also removes the theme, the languages and the logout button, so give your team another way to log out.

## Available methods

These methods belong to the panel:

| Option | Method | Does |
|---|---|---|
| Groups | `navigation_groups`, `navigation_group` | Name the groups in their order. |
| Links | `navigation_item` | Add a link or replace an item. |
| Whole menu | `navigation_with` | Build the menu for each user. |
| Position | `top_navigation`, `without_navigation`, `without_topbar` | Move the menu to the top, or hide the menu or the top bar. |
| Cluster menu | `sub_navigation_position` | Place it at the start, at the end or as tabs. |
| Breadcrumbs | `without_breadcrumbs` | Remove them from every page. |
| User menu | `user_menu_items`, `user_menu_position`, `without_user_menu` | Add items, move the menu or remove it. |
| Identity | `user_name_with`, `user_avatar_with` | Choose the user's name and picture. |

These belong to groups, items and menu links:

| Option | Method | Does |
|---|---|---|
| Group | `icon`, `collapsible`, `collapsed` | Set its icon and let it fold. |
| Item | `NavigationItem::new`, `resource`, `page`, `cluster`, `activity` | Make a link, or start from something you registered. |
| Address | `url`, `url_with`, `open_url_in_new_tab` | Set where the link leads. |
| Place | `group`, `sort`, `parent_item` | Place the item in the menu. |
| Icons | `icon`, `active_icon` | Set the icon, and the one for the open page. |
| Access | `visible_for` | Show the link to some users. |
| Count | `badge_with` | Show a badge beside the item. |
| User menu link | `MenuItem::new`, `MenuItem::action`, `color` | Add a link or an action to the user menu. |
| Plugin's place | `Placement`, `placement` | Let the application choose the cluster or group of a plugin's pages. |
| Your own menu | `items`, `group` | Add items and groups when you build the whole menu. |
