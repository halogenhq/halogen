# Actions

Write an action, choose where its button goes, customize how it looks and decide who may run it.

## Introduction

An action is a button that does one job, such as cancelling an order. You define how the action looks, who may run it and what it does.

For example, this action cancels an order after your team confirms:

```rs title="src/admin/actions/cancel_order.rs" preview="A Cancel order confirmation for order 10265, a line on what cancelling does, and a red Cancel order button beside Cancel."
use halogen::{Action, ActionDefinition, ActionResult, Color, Icon};
use laravel::auth::Access;

use crate::models::{Order, OrderPolicy, OrderStatus, User};

/// Calls off an order that hasn't left the warehouse.
#[derive(Action)]
pub struct CancelOrder;

impl Action for CancelOrder {
    type Model = Order;
    type User = User;
    type Input = ();

    fn definition(
        definition: ActionDefinition<Order, ()>,
    ) -> ActionDefinition<Order, ()> {
        definition
            .icon(Icon::CircleX)
            .color(Color::Danger)
            .requires_confirmation()
            .modal_description(
                "The customer gets no parcel, and the order leaves the open tabs.",
            )
            .visible_with(|order: &Order| order.status.is_open())
    }

    async fn authorize(user: &User, order: &Order) -> laravel::Result<Access> {
        Ok(OrderPolicy::update(user, order).into())
    }

    async fn handle(
        order: &mut Order,
        _user: &User,
        _input: (),
    ) -> laravel::Result<ActionResult> {
        order.update().status(OrderStatus::Cancelled).await?;
        Ok(ActionResult::success(format!(
            "Order #{} cancelled.",
            order.number
        )))
    }
}
```

It has three parts:

- `definition` describes the button and its modal.
- `authorize` asks your [policy](../users/authorization.md) whether the user may cancel this order.
- `handle` changes the record and returns the message to show.

You may put the same action in a row and in a page's header. The same checks run in both places.

Halogen also comes with actions for [editing, deleting, copying and more](built-in-actions.md).

## Writing an action

You may [generate the action](../reference/commands.md) and its test:

```shell
laravel make:halogen-action CancelOrder --resource OrderResource
```

Add `--input` if the action has [fields to fill in](modals.md), or `--bulk` if it runs on [selected records](bulk-actions.md). For an action on a page, use `--page Reports` instead of `--resource OrderResource`.

Export the type from `crate::admin::actions` so your resources can use it. An action without fields uses `()` as its `Input`.

### Adding the action to a resource

To show the action on every row, pass it to `record_actions` on your resource. Use `add` for each action and `group` for a menu:

```rs title="src/admin/resources/orders.rs" preview="An order row with a truck button and an open menu offering Cancel order, Edit and Delete."
use halogen::action::{ActionGroup, Actions, DeleteAction, EditAction};

use crate::admin::actions::{CancelOrder, MarkAsShipped};
use crate::admin::resources::OrderResource;

pub fn record_actions(actions: Actions<OrderResource>) -> Actions<OrderResource> {
    actions.add::<MarkAsShipped>().group(
        ActionGroup::new()
            .add::<CancelOrder>() // [!code ++]
            .add::<EditAction>()
            .add::<DeleteAction>(),
    )
}
```

By default, a row has a menu with **Edit** and **Delete**. Your list replaces that menu, so add both again if you want to keep them.

## Choosing what an action runs on

Most actions run on one record. If yours doesn't, implement another trait:

| Runs on | In code | Button goes in |
|---|---|---|
| One record | `Action` | A row or the header of a record's page |
| Each selected record | `BulkAction` | The [selection bar](bulk-actions.md) |
| All selected records at once | `BulkCollectionAction` | The [selection bar](bulk-actions.md) |
| The resource as a whole | `ResourceAction` | A list's header or toolbar |
| A page or dashboard | `PageAction` | The page's header |
| The signed-in user | `PanelAction` | The user menu |
| Values in an unsaved form | `FormAction` | [A form](../forms/form-actions.md) |

A form action runs on the server and changes the values on the page. If you only need to copy a value or fill one field from another, use `ClientAction`, which runs in the browser. In both cases, your team still has to save the form. See [Form actions](../forms/form-actions.md) for examples.

### Running an action without a record

Some actions aren't about a single record. For example, an admin may cancel every order that waited too long for payment. Use a resource action for this:

```rs title="src/admin/actions/cancel_stale_orders.rs" preview="A Cancel stale orders confirmation over the orders list, saying that pending orders placed more than 30 days ago are cancelled."
use halogen::action::ResourceAction;
use halogen::{Action, ActionDefinition, ActionResult, Icon};
use laravel::auth::Access;
use laravel::time::{Dates, ToSpan};

use crate::admin::resources::OrderResource;
use crate::models::{Order, OrderStatus, User};

/// Cancels the orders whose payment hasn't cleared in 30 days.
#[derive(Action)]
pub struct CancelStaleOrders;

impl ResourceAction<OrderResource> for CancelStaleOrders {
    type Input = ();

    fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
        definition
            .icon(Icon::Clock)
            .requires_confirmation()
            .modal_description(
                "Pending orders placed more than 30 days ago are cancelled.",
            )
    }

    async fn authorize(user: &User) -> laravel::Result<Access> {
        Ok(if user.is_admin() {
            Access::allow()
        } else {
            Access::deny("Only an admin cancels orders in bulk.")
        })
    }

    async fn handle(_user: &User, _input: ()) -> laravel::Result<ActionResult> {
        let cutoff = laravel::now().minus(30.days()).timestamp();
        let stale = Order::query()
            .filter(
                Order::status.eq(OrderStatus::Pending) & Order::placed_at.lt(cutoff),
            )
            .get()
            .await?;
        let count = stale.len();
        for mut order in stale {
            order.update().status(OrderStatus::Cancelled).await?;
        }
        Ok(ActionResult::success(format!(
            "Cancelled {count} stale orders."
        )))
    }
}
```

Put it in the list's header or toolbar with `add_resource_action`.

Halogen checks access once, before the action runs. If a user may only change some of the orders, narrow the query or check each order yourself.

### Adding an action to a page

You may add actions to the header of a [dashboard or page](../panels/custom-pages.md). Implement `PageAction` and pass the type to `add` in `header_actions`:

```rs title="src/admin/dashboard.rs"
use halogen::action::{PageAction, PageActions};
use halogen::{Action, ActionDefinition, ActionResult, Icon};
use laravel::auth::Access;

use crate::admin::dashboard::ShopDashboard;
use crate::models::{Product, ProductStatus, User};

/// Takes the active products that sold out off the store.
#[derive(Action)]
pub struct ArchiveSoldOut;

impl PageAction<ShopDashboard> for ArchiveSoldOut {
    type Input = ();

    fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
        definition
            .label("Archive sold-out products")
            .icon(Icon::Archive)
            .requires_confirmation()
    }

    async fn authorize(user: &User) -> laravel::Result<Access> {
        Ok(if user.is_admin() {
            Access::allow()
        } else {
            Access::deny("Only an admin changes the catalog.")
        })
    }

    async fn handle(_user: &User, _input: ()) -> laravel::Result<ActionResult> {
        let sold_out = Product::query()
            .filter(Product::status.eq(ProductStatus::Active) & Product::stock.eq(0))
            .get()
            .await?;
        let count = sold_out.len();
        for mut product in sold_out {
            product.update().status(ProductStatus::Archived).await?;
        }
        Ok(ActionResult::success(format!("Archived {count} products.")))
    }
}

fn header_actions(actions: PageActions<ShopDashboard>) -> PageActions<ShopDashboard> {
    actions.add::<ArchiveSoldOut>()
}
```

The user needs access to both the page and the action.

### Adding an action to the user menu

An action in the [user menu](../panels/navigation.md) runs for the person who is signed in. For example, you may let your team change their own name:

```rs title="src/admin/actions/change_my_name.rs"
use halogen::action::PanelAction;
use halogen::form::TextInput;
use halogen::{Action, ActionDefinition, ActionResult, Icon, Input};
use laravel::auth::Access;
use serde::{Deserialize, Serialize};

use crate::models::User;

#[derive(Action)]
pub struct ChangeMyName;

#[derive(Input, Serialize, Deserialize)]
pub struct ChangeMyNameInput {
    pub name: String,
}

impl PanelAction<User> for ChangeMyName {
    type Input = ChangeMyNameInput;

    fn definition(
        definition: ActionDefinition<(), ChangeMyNameInput>,
    ) -> ActionDefinition<(), ChangeMyNameInput> {
        definition.icon(Icon::UserPen).schema([TextInput::new(
            ChangeMyNameInput::name,
        )
        .required()
        .max_length(255)])
    }

    async fn authorize(_user: &User) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    async fn handle(
        user: &User,
        input: ChangeMyNameInput,
    ) -> laravel::Result<ActionResult> {
        let mut me = user.clone();
        me.update().name(input.name).await?;
        Ok(ActionResult::success("Your name is changed."))
    }
}
```

Then add `MenuItem::action::<ChangeMyName>()` to the panel's `user_menu_items`.

## Placing actions

Each place on a resource has its own method. Calling one replaces the default list:

| Place | In code | By default |
|---|---|---|
| Each row | `record_actions` | A menu with **Edit** and **Delete** |
| Toolbar and selection bar | `toolbar_actions` | **Delete** for the selection |
| Above the list | `index_header_actions` | **Import** and **Export**, if you set them up and the toolbar doesn't have them |
| Create page | `create_header_actions` | Nothing |
| Edit page | `edit_header_actions` | **View** and **Delete**. **View** stays out if the record's [tabs](../resources/record-pages.md) lead there |
| View page | `view_header_actions` | **Edit**, unless the record's tabs lead there |
| Dashboard or page | `header_actions` | Nothing |

Use `add` for an action as you wrote it and `add_with` to change it in one place. The row and headers take `Actions`, the toolbar takes `BulkActions` and a page takes `PageActions`.

You may list an action once in each place, counting the groups inside it. A [relation manager](../resources/managing-relationships.md) has lists of its own.

### Adding actions to a header

Four pages of a resource have a header. The list and the create page have no record, so their headers take resource actions and [links without a record](#list-header-links). The edit and view pages take actions that run on the open record:

```rs title="src/admin/resources/orders.rs" preview="The page of order 10265 with a Mark as shipped button and a three-dot button in its header."
use halogen::Icon;
use halogen::action::{Actions, DeleteAction, EditAction, ResourceUrlAction};

use crate::admin::actions::{CancelStaleOrders, MarkAsShipped};
use crate::admin::resources::OrderResource;
use crate::models::User;

fn index_header_actions(
    actions: Actions<OrderResource>,
    _configuration: &(),
) -> Actions<OrderResource> {
    actions.add_resource_action::<CancelStaleOrders>()
}

fn create_header_actions(actions: Actions<OrderResource>) -> Actions<OrderResource> {
    actions.add_resource_url(
        ResourceUrlAction::new("Shipping rates")
            .icon(Icon::Truck)
            .url_with(|_user: &User| Ok("https://carrier.example/rates".into())),
    )
}

pub fn edit_header_actions(
    actions: Actions<OrderResource>,
) -> Actions<OrderResource> {
    actions.add::<MarkAsShipped>().add::<DeleteAction>()
}

fn view_header_actions(actions: Actions<OrderResource>) -> Actions<OrderResource> {
    actions.add::<MarkAsShipped>().add::<EditAction>()
}
```

In a header, **Delete** is always in the menu behind the three dots.

The second argument of `index_header_actions` is the resource's `Configuration`. It's `&()` unless you [set one](../resources/labels-and-urls.md#registering-the-same-resource-twice). Use it if you register a resource several times and each list needs its own buttons.

### Grouping actions in a menu

If a row has many buttons, you may put the less common ones in a menu using an `ActionGroup`. A group inside another becomes a section with its own label:

```rs title="src/admin/resources/orders.rs" preview="An order row with a truck button and an open menu holding a Customer section with Open customer, then Edit and Delete."
use halogen::action::{ActionGroup, Actions, DeleteAction, EditAction, UrlAction};
use halogen::{Icon, ResourcePage};

use crate::admin::actions::MarkAsShipped;
use crate::admin::resources::{CustomerResource, OrderResource};
use crate::models::Order;

pub fn record_actions(actions: Actions<OrderResource>) -> Actions<OrderResource> {
    let open_customer =
        UrlAction::new("Open customer")
            .icon(Icon::User)
            .url_with(|order: &Order| {
                CustomerResource::url(ResourcePage::Edit(&order.customer_id)).ok()
            });

    actions.add::<MarkAsShipped>().group(
        ActionGroup::new()
            .group(ActionGroup::new().label("Customer").add_url(open_customer))
            .add::<EditAction>()
            .add::<DeleteAction>(),
    )
}
```

Use `BulkActionGroup` in the toolbar and `PageActionGroup` on a page.

By default, a menu opens from a button with three dots. You may give the group a `label`, an `icon` and a style such as `button`:

```rs title="src/admin/resources/orders.rs" preview="An order row with a Documents button and its open menu holding Packing slip and Resend confirmation."
use halogen::Icon;
use halogen::action::{ActionGroup, Actions};

use crate::admin::actions::{DownloadPackingSlip, ResendConfirmation};
use crate::admin::resources::OrderResource;

pub fn record_actions(actions: Actions<OrderResource>) -> Actions<OrderResource> {
    actions.group(
        ActionGroup::new()
            .label("Documents")
            .icon(Icon::Files)
            .button()
            .add::<DownloadPackingSlip>()
            .add::<ResendConfirmation>(),
    )
}
```

The menu opens below the button, aligned with its trailing edge. You may open it somewhere else using `dropdown_placement`. If the menu is long, set its height in pixels using `max_height` to make it scroll:

```rs title="src/admin/resources/orders.rs"
use halogen::action::{ActionGroup, Actions};
use halogen::schema::DropdownPlacement;

use crate::admin::actions::{DownloadPackingSlip, ResendConfirmation};
use crate::admin::resources::OrderResource;

fn record_actions(actions: Actions<OrderResource>) -> Actions<OrderResource> {
    actions.group(
        ActionGroup::new()
            .dropdown_placement(DropdownPlacement::BottomStart)
            .max_height(240)
            .add::<DownloadPackingSlip>()
            .add::<ResendConfirmation>(),
    )
}
```

Only `ActionGroup` has `max_height`.

The same methods work on a page. This dashboard has a **Catalog** menu with a **Stock** section:

```rs title="src/admin/dashboard.rs"
use halogen::Icon;
use halogen::action::{PageAction, PageActionGroup, PageActions};
use halogen::schema::DropdownPlacement;

use crate::admin::dashboard::ShopDashboard;

fn header_actions(actions: PageActions<ShopDashboard>) -> PageActions<ShopDashboard> {
    actions.group(
        PageActionGroup::new()
            .label("Catalog")
            .icon(Icon::Store)
            .button()
            .outlined()
            .dropdown_placement(DropdownPlacement::BottomStart)
            .add::<ArchiveSoldOut>()
            .group(
                PageActionGroup::new()
                    .label("Stock")
                    .add::<ReorderLowStock>(),
            ),
    )
}
```

### Joining buttons together

If two buttons belong together, you may join them using `button_group`. A group inside it becomes a menu at the end:

```rs title="src/admin/resources/orders.rs" preview="A Ship button joined to a three-dot button, whose open menu holds Packing slip and Resend confirmation."
use halogen::action::{ActionGroup, Actions};

use crate::admin::actions::{DownloadPackingSlip, MarkAsShipped, ResendConfirmation};
use crate::admin::resources::OrderResource;

pub fn record_actions(actions: Actions<OrderResource>) -> Actions<OrderResource> {
    actions.group(
        ActionGroup::new()
            .button_group()
            .add_with::<MarkAsShipped>(|action| action.label("Ship"))
            .group(
                ActionGroup::new()
                    .add::<DownloadPackingSlip>()
                    .add::<ResendConfirmation>(),
            ),
    )
}
```

### Showing different actions in each panel

If two panels show the same resource, they may need different actions. For example, the warehouse edits orders but shouldn't delete them. Use `in_panel` with the panel's ID type:

```rs title="src/admin/resources/orders.rs"
use halogen::action::{Actions, DeleteAction, EditAction};
use halogen::{Admin, PanelId};

use crate::admin::actions::MarkAsShipped;
use crate::admin::resources::OrderResource;

/// The warehouse's panel, where the packers work.
pub struct Warehouse;

impl PanelId for Warehouse {
    const ID: &'static str = "warehouse";
}

fn record_actions(actions: Actions<OrderResource>) -> Actions<OrderResource> {
    actions
        .add::<MarkAsShipped>()
        .in_panel::<Admin>(|actions| {
            actions.add::<EditAction>().add::<DeleteAction>()
        })
        .in_panel::<Warehouse>(|actions| actions.add::<EditAction>())
}
```

Actions outside `in_panel` appear in every panel. You can't call `in_panel` inside another `in_panel`. An action that belongs to another panel answers `404`.

:::warning
Leaving out a button doesn't protect the record. Your [policy](../users/authorization.md) decides who may edit or delete it.
:::

## Customizing the button

By default, an action's label comes from its name, so `CancelOrder` becomes "Cancel order". You may change the text using `label`, the icon using `icon` and the color using `color`:

```rs title="src/admin/resources/orders.rs" preview="Order 10265 with a solid green Ship button that has a parcel icon."
use halogen::action::Actions;
use halogen::{Color, Icon};

use crate::admin::actions::MarkAsShipped;
use crate::admin::resources::OrderResource;

pub fn view_header_actions(
    actions: Actions<OrderResource>,
) -> Actions<OrderResource> {
    actions.add_with::<MarkAsShipped>(|action| {
        action
            .label("Ship")
            .icon(Icon::PackageCheck)
            .color(Color::Success)
    })
}
```

If you call these methods in the action's definition, they apply everywhere. Call them in `add_with` to change one place.

A page's header fills one button with color, so your team sees the main action first. It's the first action that has a color and isn't outlined, and it takes the panel's primary color. The others there stay neutral, except that `danger` stays red. This action is last on every page of a record. On the create and edit pages it has an outline, since **Save** is the filled button there. In a row, a toolbar or a modal, each button has the color you chose.

### Naming what it did

When someone runs this action, the [activity log](../resources/activity-log.md) says "Ran Cancel order". You may give it better words, such as "Cancelled the order", using `past_label` in the definition.

### Choosing a style

An action may look like a `button`, a `link`, an `icon_button` or a `badge`. An icon button shows its label when someone points at it. You may show something more helpful using `tooltip`:

```rs title="src/admin/resources/orders.rs" preview="Order 10265 with a Ship button, a Resend link, a download icon and an Open customer badge."
use halogen::action::Actions;

use crate::admin::actions::{DownloadPackingSlip, MarkAsShipped, ResendConfirmation};
use crate::admin::resources::OrderResource;

pub fn view_header_actions(
    actions: Actions<OrderResource>,
) -> Actions<OrderResource> {
    actions
        .add_with::<MarkAsShipped>(|action| action.label("Ship").button())
        .add_with::<ResendConfirmation>(|action| action.label("Resend").link())
        .add_with::<DownloadPackingSlip>(|action| {
            action
                .icon_button()
                .tooltip("Download the packing slip as CSV")
        })
        .add_url(open_customer().badge())
}
```

If the header has no room for all of its actions, the rest go into a menu. On a phone, a list keeps its main action beside the title. A record's actions move to a bar at the bottom of the screen, with the main one as a button and the rest in a menu. On the edit page, that menu is beside **Save**.

### Changing the size and icon position

By default, a button is medium in a header or toolbar, and small in a row or the selection bar. You may change this using `size`, and draw a border using `outlined`. To move the icon after the label, use `icon_position`:

```rs title="src/admin/resources/orders.rs" preview="Order 10265 with a very small outlined Mark as shipped button whose truck comes after the label."
use halogen::action::Actions;
use halogen::schema::{ActionSize, IconPosition};

use crate::admin::actions::MarkAsShipped;
use crate::admin::resources::OrderResource;

pub fn view_header_actions(
    actions: Actions<OrderResource>,
) -> Actions<OrderResource> {
    actions.add_with::<MarkAsShipped>(|action| {
        action
            .button()
            .outlined()
            .size(ActionSize::ExtraSmall)
            .icon_position(IconPosition::After)
    })
}
```

### Hiding the label on a narrow list

On a narrow list, an action with an icon hides its label to save room. By default, this happens below the width `4xl`. You may choose another width using `labeled_from`:

```rs title="src/admin/resources/orders.rs" preview="A Mark as shipped button with its label in an order row."
use halogen::action::Actions;
use halogen::schema::ContainerSize;

use crate::admin::actions::MarkAsShipped;
use crate::admin::resources::OrderResource;

pub fn record_actions(actions: Actions<OrderResource>) -> Actions<OrderResource> {
    actions.add_with::<MarkAsShipped>(|action| {
        action.button().labeled_from(ContainerSize::Md)
    })
}
```

An action without an icon keeps its label. But if the table would scroll sideways, rows show icons alone, and an action without one moves into the row's menu.

### Adding a badge

You may show a short note or a number inside the button using `count_badge`:

```rs title="src/admin/resources/orders.rs" preview="Order 10265 with a Mark as shipped button that carries a blue Beta badge."
use halogen::action::Actions;
use halogen::{Badge, Color};

use crate::admin::actions::MarkAsShipped;
use crate::admin::resources::OrderResource;

pub fn view_header_actions(
    actions: Actions<OrderResource>,
) -> Actions<OrderResource> {
    actions.add_with::<MarkAsShipped>(|action| {
        action.count_badge(Badge::new("Beta").color(Color::Info))
    })
}
```

If an action has no record, its badge may count something. Use `count_badge_with`, which runs after the page loads, so a slow query doesn't hold the page up. This link shows how many products are still drafts:

```rs title="src/admin/resources/products.rs"
use halogen::action::{Actions, ResourceUrlAction};
use halogen::widgets::ListUrl;
use halogen::{Badge, Color, Icon};

use crate::admin::resources::ProductResource;
use crate::models::{Product, ProductPolicy, ProductStatus, User};

fn drafts() -> ResourceUrlAction<ProductResource> {
    ResourceUrlAction::new("Drafts")
        .icon(Icon::Pencil)
        .badge()
        .color(Color::Gray)
        .url_with(|_user: &User| {
            ListUrl::<ProductResource>::new()
                .filter(Product::status, "draft")
                .url()
        })
        .visible_for(ProductPolicy::create)
        .count_badge_with(|user: User| async move {
            let drafts = ProductResource::scoped_query(&user)?
                .filter(Product::status.eq(ProductStatus::Draft))
                .count()
                .await?;
            Ok((drafts > 0).then(|| Badge::new(drafts)))
        })
}

pub fn index_header_actions(
    actions: Actions<ProductResource>,
    _: &(),
) -> Actions<ProductResource> {
    actions.add_resource_url(drafts())
}
```

Return `None` to show the fixed badge, or none if there isn't one. Start the count with `scoped_query` so it only includes products the user can reach. If the function fails, the button shows the same as without a count, and Laravel reports the error.

The function receives the user, so its user type must be the one your resource or page has. The panel won't start with another type. An action you [add to every resource from the panel](../resources/listing-records.md#extend-several-lists) can't count this way. Give it a fixed `count_badge` instead.

### Changing the button for each record

An action on a record may read it to choose how the button looks. For example, the button may say **Feature** or **Unfeature** depending on the product. Use `label_with`, `icon_with` and `color_with`, and `badge_with` for a badge:

```rs title="src/admin/actions/toggle_featured.rs"
use halogen::{ActionDefinition, Badge, Color, Icon};

use crate::models::Product;

fn definition(
    definition: ActionDefinition<Product, ()>,
) -> ActionDefinition<Product, ()> {
    definition
        .label_with(|product: &Product| {
            if product.featured {
                "Unfeature"
            } else {
                "Feature"
            }
        })
        .icon_with(|product| {
            if product.featured {
                Icon::StarOff
            } else {
                Icon::Star
            }
        })
        .color_with(|product| {
            if product.featured {
                Color::Gray
            } else {
                Color::Warning
            }
        })
        .badge_with(|product| (product.stock == 0).then(|| Badge::new("Sold out")))
}
```

If the badge function returns `None`, the button shows its fixed badge, or none if there isn't one.

## Adding a keyboard shortcut

If your team runs an action all day, you may give it a shortcut using `key_bindings`. This one ships the order with `Ctrl+Shift+S`, or `⌘⇧S` on a Mac:

```rs title="src/admin/resources/orders.rs"
use halogen::action::Actions;
use halogen::{Key, KeyBinding};

use crate::admin::actions::MarkAsShipped;
use crate::admin::resources::OrderResource;

fn view_header_actions(actions: Actions<OrderResource>) -> Actions<OrderResource> {
    actions.add_with::<MarkAsShipped>(|action| {
        action.key_bindings([KeyBinding::primary(Key::S).shift()])
    })
}
```

The shortcut works in a page's header and on the focused row of a list, but not on selected records. See [the command palette](../panels/command-palette.md#key-bindings) for the keys you may use and the ones Halogen keeps.

## Hiding and disabling an action

To show an action only when it makes sense, use `visible_with`, as **Cancel order** does for open orders. To keep the button in view but stop anyone from pressing it, use `disabled_with`. Here an archived product can't receive stock, and the tooltip says why:

```rs title="src/admin/actions/restock.rs"
use halogen::{Action, ActionDefinition, ActionResult, Icon};
use laravel::auth::Access;

use crate::models::{Product, ProductPolicy, ProductStatus, User};

#[derive(Action)]
pub struct Restock;
impl Action for Restock {
    type Model = Product;
    type User = User;
    type Input = ();
    fn definition(
        definition: ActionDefinition<Product, ()>,
    ) -> ActionDefinition<Product, ()> {
        definition
            .label("Receive ten units")
            .icon(Icon::PackagePlus)
            .authorization_tooltip()
            .disabled_with(|product: &Product| {
                product.status == ProductStatus::Archived
            })
            .tooltip("An archived product takes no stock.")
    }
    async fn authorize(user: &User, product: &Product) -> laravel::Result<Access> {
        Ok(ProductPolicy::update(user, product))
    }
    async fn handle(
        product: &mut Product,
        _user: &User,
        _input: (),
    ) -> laravel::Result<ActionResult> {
        let stock = product.stock + 10;
        product.update().stock(stock).await?;
        Ok(ActionResult::success("Stock received."))
    }
}
```

The server checks both again when the action runs. An action without a record passes `&()` to these functions.

### Explaining who may run it

By default, an action disappears when `authorize` denies it. You may explain the denial instead:

- `authorization_tooltip` disables the button and shows the reason in a tooltip.
- `authorization_notification` keeps the button and shows the reason in a toast when someone presses it.

Both show the message that your policy returns. If it returns none, the action stays hidden unless you set `authorization_message`. The check in this example only answers yes or no, so the action brings its own message:

```rs title="src/admin/actions/archive_order.rs"
use halogen::ActionDefinition;
use laravel::auth::Access;

use crate::models::{Order, User};

fn definition(
    definition: ActionDefinition<Order, ()>,
) -> ActionDefinition<Order, ()> {
    definition
        .authorization_notification()
        .authorization_message("Ask an admin to archive this order.")
}

async fn authorize(user: &User, _order: &Order) -> laravel::Result<Access> {
    Ok(user.is_admin().into())
}
```

## Linking to another page

If a button only opens a page, you don't need a handler. Give a `UrlAction` a label, and build its address from the record using `url_with`. Add it to a row, a menu or a record's header with `add_url`:

```rs title="src/admin/resources/customers.rs" preview="A customer row with an envelope button and an open menu offering New order, Edit and Delete."
use halogen::Icon;
use halogen::action::{ActionGroup, Actions, DeleteAction, EditAction, UrlAction};

use crate::admin::resources::{CustomerResource, OrderResource};
use crate::models::{Customer, Order};

fn email() -> UrlAction<Customer> {
    UrlAction::new("Email")
        .icon(Icon::Mail)
        .url_with(|customer: &Customer| Some(format!("mailto:{}", customer.email)))
}

fn new_order() -> UrlAction<Customer> {
    UrlAction::new("New order")
        .icon(Icon::ShoppingCart)
        .url_with(|customer: &Customer| {
            OrderResource::create_url_with(|data| {
                data.insert(Order::customer_id, customer.id);
                data.insert(Order::shipping_country, customer.country.clone());
            })
            .ok()
        })
}

pub fn record_actions(
    actions: Actions<CustomerResource>,
) -> Actions<CustomerResource> {
    actions.add_url(email()).group(
        ActionGroup::new()
            .add_url(new_order())
            .add::<EditAction>()
            .add::<DeleteAction>(),
    )
}
```

You may link to a relative path or an address that starts with `http`, `https`, `mailto` or `tel`. If you return `None` or any other scheme, the link hides. The panel won't start if you forget `url_with`.

See [resource links](../resources/labels-and-urls.md#linking) for the address of a list, a record or a [form that's already filled in](../resources/labels-and-urls.md#prefill).

### Opening the link in a tab

To keep the panel open, use `open_url_in_new_tab`. You may also show the link for some records only using `visible_with`:

```rs title="src/admin/resources/orders.rs"
use halogen::Icon;
use halogen::action::UrlAction;

use crate::models::{Order, OrderStatus};

fn track_parcel() -> UrlAction<Order> {
    UrlAction::new("Track parcel")
        .icon(Icon::MapPin)
        .url_with(|order: &Order| {
            Some(format!("https://carrier.example/track/{}", order.number))
        })
        .visible_with(|order: &Order| order.status == OrderStatus::Shipped)
        .open_url_in_new_tab()
}
```

### Checking a policy before showing a link

Halogen doesn't check where a link leads. The page it opens does that. If you want to hide the link from someone who can't open that page, pass the policy's check to `visible_for`:

```rs title="src/admin/resources/categories.rs"
use halogen::Icon;
use halogen::action::UrlAction;

use crate::admin::resources::ProductResource;
use crate::models::{Category, Product, ProductPolicy};

fn add_product() -> UrlAction<Category> {
    UrlAction::new("Add product")
        .icon(Icon::Plus)
        .url_with(|category: &Category| {
            ProductResource::create_url_with(|data| {
                data.insert(Product::category_id, category.id);
            })
            .ok()
        })
        .visible_for(ProductPolicy::create)
}
```

### Linking from a list's header

The header of a list or a create page has no record, so use `ResourceUrlAction` and add it with `add_resource_url`. The **Drafts** link in [Adding a badge](#adding-a-badge) does this to open the products list with a filter already set.

### Adding a link beside a value

You may also put a link at the end of a value on a View page using `suffix_url_action`:

```rs title="src/admin/resources/customers.rs"
use halogen::action::UrlAction;
use halogen::entries::TextEntry;

use crate::models::Customer;

fn email() -> UrlAction<Customer> {
    UrlAction::new("Email")
        .url_with(|customer: &Customer| Some(format!("mailto:{}", customer.email)))
}

fn entry() -> TextEntry<Customer, String> {
    TextEntry::new(Customer::email).suffix_url_action(email())
}
```

## Sharing an action between resources

If two resources show the same model, both may list the same action. It names the model and the user, and not a resource:

```rs title="src/admin/actions/cancel_order.rs"
use halogen::{Action, ActionDefinition, ActionResult};
use laravel::auth::Access;

use crate::models::{Order, OrderPolicy, OrderStatus, User};

#[derive(Action)]
pub struct CancelOrder;

impl Action for CancelOrder {
    type Model = Order;
    type User = User;
    type Input = ();

    fn definition(
        definition: ActionDefinition<Order, ()>,
    ) -> ActionDefinition<Order, ()> {
        definition.visible_with(|order: &Order| order.status.is_open())
    }

    async fn authorize(user: &User, order: &Order) -> laravel::Result<Access> {
        Ok(OrderPolicy::update(user, order).into())
    }

    async fn handle(
        order: &mut Order,
        _user: &User,
        _input: (),
    ) -> laravel::Result<ActionResult> {
        order.update().status(OrderStatus::Cancelled).await?;
        Ok(ActionResult::success("Order cancelled."))
    }
}
```

If an action should appear on resources with different models, [add it from the panel](../resources/listing-records.md#extend-several-lists).

## Understanding what happens on a click

When someone runs an action, the server checks everything again. It doesn't trust what the browser showed:

1. It finds the record among those the user can reach. If the record is gone, the answer is `404`.
2. It checks that the action is visible, enabled and allowed. If not, the answer is `403`.
3. It asks for a [password](modals.md#asking-for-a-password) if the action needs one, then counts the run against its [rate limit](queued-actions.md#rate-limits).
4. It validates the fields. A mistake returns `422` and shows beside its field.
5. It calls your handler.

If you turn on `database_transactions` for the panel, Halogen also locks the record and checks access once more before your handler. Return an error to undo everything the handler wrote.

### Calling another service

A call to a payment provider or carrier can take seconds. Inside a transaction, the record stays locked all that time, and a rollback can't undo what the service did.

Use `without_database_transactions` to run the handler outside a transaction:

```rs title="src/admin/actions/book_pickup.rs"
use halogen::{Action, ActionDefinition, ActionResult};

#[derive(Action)]
pub struct BookPickup;

impl Action for BookPickup {
    type Model = Order;
    type User = User;
    type Input = ();

    fn definition(
        definition: ActionDefinition<Order, ()>,
    ) -> ActionDefinition<Order, ()> {
        definition.without_database_transactions()
    }

    async fn authorize(user: &User, order: &Order) -> laravel::Result<Access> {
        Ok(OrderPolicy::ship(user, order))
    }

    async fn handle(
        order: &mut Order,
        _user: &User,
        _input: (),
    ) -> laravel::Result<ActionResult> {
        // The carrier may take seconds to answer.
        let reference = book_pickup(order).await?;
        order
            .update()
            .status(OrderStatus::Processing)
            .notes(Some(format!("Pickup {reference}")))
            .await?;
        Ok(ActionResult::success("Pickup booked."))
    }
}
```

The record isn't locked, before or while the handler runs. If several writes belong together, wrap those in `laravel::db::transaction`.

You can't use this method with [atomic bulk actions](bulk-actions.md), form actions, resource actions without a record or the built-in actions.

## Keeping an action's address

Each action has an ID that appears in its address. By default, `MarkAsShipped` becomes `mark-as-shipped`. If you rename the type, that address changes too. To keep the old ID, set it with `#[action(id = "...")]`:

```rs title="src/admin/actions/mark_as_shipped.rs"
use halogen::Action;

#[derive(Action)]
#[action(id = "mark-as-shipped")]
pub struct ShipOrder;
```

Use lowercase letters, digits and hyphens. An invalid ID doesn't compile. A link takes its ID from its label.

## Testing an action

You may run an action in a test as one of your users. This test ships an order and checks the message:

```rs title="tests/admin/mark_as_shipped_action.rs"
use app::admin::actions::MarkAsShipped;
use app::admin::resources::OrderResource;
use app::models::{Order, User};
use halogen::Status;
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;

#[laravel::test]
async fn staff_ship_an_open_order(app: Application) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    let order = Order::factory().create().await?;

    app.halogen()
        .call_action::<OrderResource, MarkAsShipped>(&order.number, ())
        .acting_as(&staff)
        .from(&app.halogen().index_url::<OrderResource>())
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(
            Status::Success,
            &format!("Order #{} shipped.", order.number),
        );
    Ok(())
}
```

See [Testing actions](../testing/actions-and-accounts.md) for input, denials and selections.

## Available methods

This table lists the methods on this page. An action also has methods for its [modal](modals.md), its [result](results-and-undo.md), a [selection](bulk-actions.md) and the [queue](queued-actions.md).

| Option | Method | Does |
|---|---|---|
| Text and color | `label`, `icon`, `color` | Name the button and set its icon and color. |
| Activity | `past_label` | Say in the activity log what a run did. |
| Per record | `label_with`, `icon_with`, `color_with`, `badge_with` | Read the text, icon, color or badge from the record. |
| Style | `button`, `link`, `icon_button`, `badge` | Choose how the action looks. |
| Border and size | `outlined`, `size` | Draw a border or change the size. |
| Icon position | `icon_position` | Put the icon before or after the label. |
| Narrow lists | `labeled_from` | Choose the width from which the label shows. |
| Badge | `count_badge`, `count_badge_with` | Show a fixed badge, or load one after the page. |
| Hint | `tooltip` | Explain the button when someone points at it. |
| Shortcut | `key_bindings` | Run the action from the keyboard. |
| Visibility | `visible_with`, `disabled_with` | Hide or disable the action. |
| Denials | `authorization_tooltip`, `authorization_notification`, `authorization_message` | Explain why the user may not run it. |
| Transactions | `without_database_transactions` | Run the handler outside a transaction. |
| ID | `#[action(id = "...")]` | Keep the action's address when you rename the type. |
| Adding | `add`, `add_with`, `add_resource_action` | List an action in one place. |
| Panel | `in_panel` | List actions for one panel only. |
| Group | `group`, `ActionGroup`, `BulkActionGroup`, `PageActionGroup` | Put actions in a menu or a section. |
| Joined buttons | `button_group` | Join a group's buttons. |
| Menu | `dropdown_placement`, `max_height` | Choose where a menu opens and how tall it is. |
| Record link | `UrlAction`, `add_url`, `url_with` | Open an address built from the record. |
| List link | `ResourceUrlAction`, `add_resource_url` | Open an address from a list's header. |
| Link options | `visible_for`, `open_url_in_new_tab` | Check a policy first or open another tab. |
| Link beside a value | `suffix_url_action` | Put a link at the end of an entry. |
