# Listing Records

Help your team find records, work from the list and use the same actions and filters on several resources.

## Introduction

The list is the page your team sees when they choose a resource in the sidebar. The `table` method chooses its columns.

You may put tabs above the table using the `tabs` method. Give each tab a filter. A tab without one, such as **All**, shows every order the user may see:

```rs title="src/admin/resources/orders.rs" preview="An Orders list with All, Pending and Shipped tabs above three searchable order numbers."
use halogen::Icon;
use halogen::form::{Form, TextInput};
use halogen::table::{Tab, Table, TextColumn};

use crate::models::{Order, OrderPolicy, OrderStatus};

#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    record_title_attribute = Order::number
)]
impl halogen::ResourceHooks for OrderResource {
    fn form(form: Form<Order>) -> Form<Order> {
        form.components([TextInput::new(Order::number).required().max_length(20)])
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table
            .columns([TextColumn::new(Order::number).searchable()])
            .tabs([
                Tab::new("all"),
                Tab::new("pending")
                    .icon(Icon::Clock)
                    .filter(Order::status, OrderStatus::Pending),
                Tab::new("shipped")
                    .icon(Icon::Truck)
                    .filter(Order::status, OrderStatus::Shipped),
            ])
    }
}
```

A tab keeps the same columns. If you need different columns as well, give the resource a [lens](lenses.md).

The tables section covers [columns](../tables/columns.md), [search](../tables/searching.md) and showing a count on each [tab](../tables/tabs-and-saved-views.md).

## Adding actions to the header

Some actions apply to the whole list, so your team shouldn't have to select a row first. You may put them above the table using `index_header_actions` and `add_resource_action`. For example, an admin may cancel every order that has waited more than two weeks for payment:

```rs title="src/admin/resources/orders.rs" preview="An Orders list with Cancel unpaid orders above the search box and three order numbers."
use halogen::action::{Actions, ResourceAction};
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::{Action, ActionDefinition, ActionResult, Icon};
use laravel::auth::Access;
use laravel::time::{Dates, ToSpan};

use crate::models::{Order, OrderPolicy, OrderStatus, User};

#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    record_title_attribute = Order::number
)]
impl halogen::ResourceHooks for OrderResource {
    fn form(form: Form<Order>) -> Form<Order> {
        form.components([TextInput::new(Order::number).required().max_length(20)])
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table.columns([TextColumn::new(Order::number).searchable()])
    }

    fn index_header_actions(actions: Actions<Self>, _: &()) -> Actions<Self> {
        actions.add_resource_action::<CancelUnpaidOrders>()
    }
}

/// Cancels the orders whose payment hasn't cleared in two weeks.
#[derive(Action)]
pub struct CancelUnpaidOrders;

impl ResourceAction<OrderResource> for CancelUnpaidOrders {
    type Input = ();

    fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
        definition
            .label("Cancel unpaid orders")
            .icon(Icon::CircleX)
            .requires_confirmation()
    }

    async fn authorize(user: &User) -> laravel::Result<Access> {
        Ok(if user.is_admin() {
            Access::allow()
        } else {
            Access::deny("Only an admin cancels unpaid orders.")
        })
    }

    async fn handle(user: &User, _input: ()) -> laravel::Result<ActionResult> {
        let cutoff = laravel::now().minus(14.days());
        let unpaid = OrderResource::scoped_query(user)?
            .filter(
                Order::status.eq(OrderStatus::Pending) & Order::placed_at.lt(cutoff),
            )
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

The [action](../actions/index.md) checks who may run it and asks for confirmation. Start its query with `scoped_query`, so it only changes orders the user can reach. The search and the selected tab don't narrow this query.

### Keeping Import and Export

If you set up [imports and exports](exporting.md), both actions appear in the header.

When you replace the header, use `add_import` and `add_export` to keep both actions. For example, you may call `transfers(actions)` in `index_header_actions`:

```rs title="src/admin/resources/orders.rs"
fn transfers(actions: Actions<OrderResource>) -> Actions<OrderResource> {
    actions.add_import().add_export()
}
```

### Choosing actions for a row or selection

By default, each row's menu offers **Edit** and **Delete**, and the toolbar offers **Delete** when someone selects records. You may replace these lists using the `record_actions` and `toolbar_actions` methods.

For example, a resource that [keeps deleted records](deleting-records.md) can offer **Restore** in both places:

```rs title="src/admin/resources/customers.rs" preview="The Customers list with Ethan Carter selected and Restore, Delete and Delete permanently buttons above the table."
fn record_actions(actions: Actions<Self>) -> Actions<Self> {
    actions.group(
        ActionGroup::new()
            .add::<EditAction>()
            .add::<DeleteAction>()
            .add::<RestoreAction>()
            .add::<ForceDeleteAction>(),
    )
}

fn toolbar_actions(actions: BulkActions<Self>) -> BulkActions<Self> {
    actions
        .add::<DeleteBulkAction>()
        .add::<RestoreBulkAction>()
        .add::<ForceDeleteBulkAction>()
}
```

## Showing a summary

You may show [widgets](../widgets/index.md) above the table using the `header_widgets` method, and below it using `footer_widgets`. A resource's widgets appear on its record pages too. To keep one on the list, use the `on` method:

```rs title="src/admin/resources/orders.rs"
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::widgets::{WidgetPage, Widgets};

use crate::admin::widgets::{OrdersByStatus, RevenuePerWeek};
use crate::models::{Order, OrderPolicy, User};

#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    record_title_attribute = Order::number
)]
impl halogen::ResourceHooks for OrderResource {
    fn form(form: Form<Order>) -> Form<Order> {
        form.components([TextInput::new(Order::number).required().max_length(20)])
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table.columns([TextColumn::new(Order::number).searchable()])
    }

    fn header_widgets(widgets: Widgets<User>) -> Widgets<User> {
        widgets.add_with::<OrdersByStatus>(|widget| widget.on(WidgetPage::Index))
    }

    fn footer_widgets(widgets: Widgets<User>) -> Widgets<User> {
        widgets.add_with::<RevenuePerWeek>(|widget| widget.on(WidgetPage::Index))
    }
}
```

## Explaining an empty list

When a list has no records, you may tell your team what to expect. Use `empty_state_heading`, `empty_state_description` and `empty_state_icon` to change the message and its icon:

```rs preview="An empty Orders list with a shopping cart, No orders yet and a message about checkout."
table
    .empty_state_heading("No orders yet")
    .empty_state_description("Orders show here once a customer checks out.")
    .empty_state_icon(Icon::ShoppingCart)
```

If the user can do something to fill the list, you may offer an action there using the `empty_state_action` method. The action must be in the list's header too. For example, an admin may sync the supplier's catalog:

```rs title="src/admin/resources/products.rs"
use halogen::action::{Actions, ResourceAction};
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::{Action, ActionDefinition, ActionResult, Icon};
use laravel::auth::Access;

use crate::models::{Product, ProductPolicy, User};

#[halogen::resource(
    model = Product,
    policy = ProductPolicy,
    record_title_attribute = Product::name
)]
impl halogen::ResourceHooks for ProductResource {
    fn form(form: Form<Product>) -> Form<Product> {
        form.components([TextInput::new(Product::name).required()])
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table
            .columns([TextColumn::new(Product::name)])
            .empty_state_action::<SyncSupplierCatalog>()
    }

    fn index_header_actions(actions: Actions<Self>, _: &()) -> Actions<Self> {
        actions.add_resource_action::<SyncSupplierCatalog>()
    }
}

/// Pulls the supplier's catalog into the shop's products, as drafts.
#[derive(Action)]
pub struct SyncSupplierCatalog;

impl ResourceAction<ProductResource> for SyncSupplierCatalog {
    type Input = ();

    fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
        definition
            .label("Sync supplier catalog")
            .icon(Icon::RefreshCw)
    }

    async fn authorize(user: &User) -> laravel::Result<Access> {
        Ok(ProductPolicy::create(user))
    }

    async fn handle(_user: &User, _input: ()) -> laravel::Result<ActionResult> {
        let synced = supplier::sync_catalog().await?;
        Ok(ActionResult::success(format!(
            "{synced} products synced as drafts."
        )))
    }
}
```

## Making room for more columns

A resource's pages use the panel's content width. If your table has many columns, you may let them fill the window using the `max_content_width` method:

```rs title="src/admin/resources/orders.rs" preview="The Orders list using the full page width for the Number column."
#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    max_content_width = Width::Full,
    record_title_attribute = Order::number
)]
```

To change the title, subheading or last breadcrumb, use [page headings](labels-and-urls.md#name-individual-records).

## Creating and editing in modals

If the form is short, your team may not need to leave the list. The `simple` method opens Create and Edit in modals over the table:

```rs title="src/admin/resources/categories.rs" preview="The Categories list with the actions menu open for Headphones, offering Edit and Delete."
use halogen::Icon;
use halogen::form::{Derive, Form, Select, TextInput};
use halogen::table::{Table, TextColumn};

use crate::admin::Department;
use crate::models::{Category, CategoryPolicy};

#[halogen::resource(
    model = Category,
    policy = CategoryPolicy,
    simple,
    navigation_icon = Icon::FolderTree,
    navigation_group = Department::Catalog,
    navigation_sort = 2,
    record_title_attribute = Category::name
)]
impl halogen::ResourceHooks for CategoryResource {
    fn form(form: Form<Category>) -> Form<Category> {
        form.components((
            TextInput::new(Category::name).required().max_length(255),
            TextInput::new(Category::slug)
                .derive_from(Category::name, Derive::Slug)
                .required()
                .max_length(255)
                .unique(),
            Select::tree(Category::parent_id, Category::name, Category::parent_id)
                .label("Parent")
                .ignore_record(),
        ))
    }

    fn table(table: Table<Category>) -> Table<Category> {
        table.columns((
            TextColumn::new(Category::name).sortable().searchable(),
            TextColumn::new(Category::slug),
        ))
    }
}
```

If validation fails, the modal stays open so the user can correct the fields. Saving refreshes the list. You may [replace the modal's save](lifecycle-hooks.md#replacing-writes) without changing how other edits are saved.

The modals are as wide as the [form](editing-records.md#adjusting-the-form-width), if you set its width. They have no header actions. [Links to Create and Edit](labels-and-urls.md#linking) open the same modals. View keeps its own page.

By default, the create form has a second button that saves the record and starts another. You may remove it using the `without_create_another` method on the table:

```rs title="src/admin/resources/categories.rs"
fn table(table: Table<Category>) -> Table<Category> {
    table
        .columns([TextColumn::new(Category::name).searchable()])
        .without_create_another()
}
```

### Sliding the form in from the side

To open the Edit form in a side panel, use the `slide_over` method on the Edit action. You may set its width using `modal_width`:

```rs title="src/admin/resources/categories.rs"
use halogen::Width;
use halogen::action::{Actions, DeleteAction, EditAction};
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Category, CategoryPolicy};

#[halogen::resource(model = Category, policy = CategoryPolicy, simple)]
impl halogen::ResourceHooks for CategoryResource {
    fn form(form: Form<Category>) -> Form<Category> {
        form.components([TextInput::new(Category::name).required()])
    }
    fn table(table: Table<Category>) -> Table<Category> {
        table.columns([TextColumn::new(Category::name)])
    }
    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions
            .add_with::<EditAction>(|edit| {
                edit.slide_over().modal_width(Width::Large)
            })
            .add::<DeleteAction>()
    }
}
```

## Extending several resources

If several lists need the same action, column or filter, you may add it once using the `resources_with` method on the panel. Halogen calls your function for each resource, so you may choose which ones to change by their slug.

Give each action, column and filter a name that the resource and its lenses don't already use.

### Adding a column and a row action

In this example, your team can flag any record for an admin, and the customers list shows how often each customer changed:

```rs title="src/admin/mod.rs"
use std::collections::BTreeMap;

use halogen::action::PanelRecordAction;
use halogen::json::Value;
use halogen::{
    Action, ActionDefinition, ActionResult, Icon, Notification, Panel, PanelColumn,
    RecordAbility, ResourceIdentity,
};
use halogen_react::React;

use crate::models::{ActivityEntry, Role, User};
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .resources_with(|resource, additions| {
            // An order's items list under their order, which is what an admin looks at.
            if resource.parent_model().is_some() {
                return additions;
            }
            let additions = additions.add_record_action::<FlagForAdmin>();
            // The log keys its entries by ID, as a customer's URL does.
            if resource.slug() != "customers" {
                return additions;
            }
            additions.add_column(
                PanelColumn::new("changes", changes)
                    .label("Changes")
                    .placeholder("0")
                    .toggleable()
                    .toggleable_hidden_by_default(),
            )
        })
}

/// How many changes the activity log holds for each listed customer.
async fn changes(
    slug: &str,
    keys: &[String],
    _user: Option<&User>,
) -> laravel::Result<BTreeMap<String, Value>> {
    let entries = ActivityEntry::query()
        .filter(
            ActivityEntry::resource.eq(slug) & ActivityEntry::record_key.is_in(keys),
        )
        .get()
        .await?;
    let mut counts: BTreeMap<String, u64> = BTreeMap::new();
    for key in entries.into_iter().filter_map(|entry| entry.record_key) {
        *counts.entry(key).or_default() += 1;
    }
    Ok(counts
        .into_iter()
        .map(|(key, count)| (key, Value::from(count)))
        .collect())
}

/// Asks the shop's admins to look at a record that seems wrong, from any list.
#[derive(Action)]
pub struct FlagForAdmin;

impl PanelRecordAction<User> for FlagForAdmin {
    type Input = ();

    const ABILITY: RecordAbility = RecordAbility::View;

    fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
        definition.label("Flag for an admin").icon(Icon::Flag)
    }

    async fn handle(
        user: &User,
        resource: &dyn ResourceIdentity<User>,
        key: &str,
        _input: (),
    ) -> laravel::Result<ActionResult> {
        let admins = User::query()
            .filter(User::role.eq(Role::Admin))
            .get()
            .await?;
        for admin in &admins {
            Notification::new(format!(
                "{} flagged {} {key}",
                user.name,
                resource.slug()
            ))
            .send_to_database(admin)
            .await?;
        }
        Ok(ActionResult::success("The admins will take a look."))
    }
}
```

`add_column` adds the column, and `PanelColumn::new` loads its values for a whole page of records at once. Your function receives the route keys of the listed records and returns a value for each. The `label` method sets the heading, and `placeholder` shows a zero when there is no value. The `toggleable` method lets the user hide the column, and `toggleable_hidden_by_default` starts with it hidden.

`add_record_action` adds `PanelRecordAction` to each row. By default, the user needs permission to update the record. In this example, `ABILITY` lets anyone who can view a record flag it.

### Offering actions in other places

You may also add an action to the list's header, to a record's page or to a selection:

```rs title="src/admin/mod.rs"
fn review(panel: Panel<User>) -> Panel<User> {
    panel.resources_with(|_, additions| {
        additions
            .add_header_action::<RequestReview>()
            .add_record_header_action::<FlagForAdmin>()
            .add_bulk_action::<FlagSelection>()
    })
}

#[derive(Action)]
struct RequestReview;

impl PanelResourceAction<User> for RequestReview {
    type Input = ();

    fn definition(action: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
        action.label("Request review")
    }

    async fn handle(
        user: &User,
        resource: &dyn ResourceIdentity<User>,
        _: (),
    ) -> laravel::Result<ActionResult> {
        let message =
            format!("{} asked you to review {}", user.name, resource.slug());
        for admin in User::query()
            .filter(User::role.eq(Role::Admin))
            .get()
            .await?
        {
            Notification::new(message.clone())
                .send_to_database(&admin)
                .await?;
        }
        Ok(ActionResult::success("Review requested."))
    }
}

#[derive(Action)]
struct FlagSelection;

impl PanelBulkAction<User> for FlagSelection {
    type Input = ();
    const ABILITY: RecordAbility = RecordAbility::View;

    fn definition(action: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
        action
            .atomic()
            .success_notification_title("Records flagged")
            .failure_notification_title("Could not flag the selection")
    }

    async fn handle(
        user: &User,
        resource: &dyn ResourceIdentity<User>,
        key: &str,
        _: &(),
    ) -> laravel::Result<bool> {
        FlagForAdmin::handle(user, resource, key, ()).await?;
        Ok(true)
    }
}
```

- `add_header_action` takes `PanelResourceAction`, which runs on the whole list. By default, the user needs access to the list. You may ask for another ability with `ABILITY`.
- `add_record_header_action` puts a record action above an individual record.
- `add_bulk_action` takes `PanelBulkAction`, which runs on the selected records. Halogen checks each record separately and reports the ones it refused.

If an error on one record should undo the changes to the others, use the `atomic` method. It needs a resource with a model.

You may change the messages your team sees using `success_notification_title` and `failure_notification_title`.

### Filtering by related records

You may add a filter to the resources you choose using `add_filter` with `PanelFilter::new`. This filter finds products by their tags:

```rs title="src/admin/mod.rs"
use halogen::{Panel, PanelFilter};
use halogen_react::React;
use laravel::db::{self, Builder};

use crate::models::{Tag, User};
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .resources_with(|resource, additions| match resource.slug() {
            "products" => additions.add_filter(
                PanelFilter::new("tagged", tagged)
                    .label("Tagged")
                    .placeholder("Choose tags")
                    .always_visible()
                    .multiple()
                    .search_results_with(tags_matching)
                    .option_labels_with(tag_labels),
            ),
            _ => additions,
        })
}

/// The products of the chosen tags, from the `product_tag` join table.
fn tagged(_slug: &str, tags: &[String], _user: Option<&User>) -> Builder {
    db::table("product_tag")
        .select(["product_id"])
        .filter(db::col("tag_id").is_in(ids(tags)))
}

/// The first 50 tags whose name holds `search`, by name.
async fn tags_matching(search: String) -> laravel::Result<Vec<(i64, String)>> {
    let tags = Tag::query()
        .filter(Tag::name.contains(search))
        .order_by(Tag::name.asc())
        .limit(50)
        .get()
        .await?;
    Ok(tags.into_iter().map(|tag| (tag.id, tag.name)).collect())
}

/// The chosen tags that still exist.
async fn tag_labels(keys: Vec<String>) -> laravel::Result<Vec<(i64, String)>> {
    let tags = Tag::query().filter(Tag::id.is_in(ids(&keys))).get().await?;
    Ok(tags.into_iter().map(|tag| (tag.id, tag.name)).collect())
}

fn ids(keys: &[String]) -> Vec<i64> {
    keys.iter().filter_map(|key| key.parse().ok()).collect()
}
```

Its query must select a single column containing the matching primary keys. Here the join table supplies the product IDs for the chosen tags.

The `multiple` method lets the user choose several tags. The `always_visible` method keeps the filter on the page, so the user doesn't have to pick it from **Add filter** first.

The `search_results_with` method finds tags as the user types. You also need `option_labels_with`, which returns the names of tags that are already chosen, such as when someone follows a link to the filtered list.

If there are only a few choices, you may pass their values and labels to `options` instead:

```rs title="src/admin/mod.rs"
fn featured_tags() -> PanelFilter<User> {
    PanelFilter::new("tagged", tagged).options([(1, "Wireless"), (4, "Gift idea")])
}
```

## Available methods

These methods arrange the list and extend the resources on a panel.

| Option | Method | Does |
|---|---|---|
| List | `table`, `tabs` | Define columns and switch between subsets. |
| Header | `index_header_actions`, `add_resource_action` | Run an action without a record. |
| Scope | `scoped_query` | Query the records this user can reach. |
| Files | `add_import`, `add_export` | Place the file actions in a header of your own. |
| Rows | `record_actions`, `toolbar_actions` | Choose row and bulk actions. |
| Summaries | `header_widgets`, `footer_widgets`, `on` | Put widgets above or below the list. |
| Empty list | `empty_state_heading`, `empty_state_description`, `empty_state_icon`, `empty_state_action` | Explain an empty table and offer a header action. |
| Width | `max_content_width` | Change the width of the resource's pages. |
| Modals | `simple`, `slide_over`, `modal_width` | Create and edit over the list. |
| Repeat entry | `without_create_another` | Hide **Create and add another**. |
| Several resources | `resources_with` | Extend each resource on the panel. |
| Column | `add_column`, `PanelColumn::new` | Load values for the listed records. |
| Visibility | `toggleable`, `toggleable_hidden_by_default` | Let users choose when the column appears. |
| List action | `add_header_action`, `PanelResourceAction` | Act on a list. |
| Record action | `add_record_action`, `add_record_header_action`, `PanelRecordAction` | Act on a row or record page. |
| Selection | `add_bulk_action`, `PanelBulkAction`, `atomic` | Act on the selected records, all or none if you choose. |
| Permission | `ABILITY` | Choose the policy check. |
| Feedback | `success_notification_title`, `failure_notification_title` | Set the result messages. |
| Filter | `add_filter`, `PanelFilter::new` | Filter the list by related records. |
| Text | `label`, `placeholder` | Set column or filter text. |
| Choices | `multiple`, `always_visible`, `promoted`, `options` | Allow several values, keep the filter visible, put it beside the search or supply choices. |
| Search | `search_results_with`, `option_labels_with` | Search for choices and name the chosen ones. |
