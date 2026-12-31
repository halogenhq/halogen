# Tabs & Saved Views

Give a queue its own tab and let people save the way they like to see a list.

## Introduction

Your team may open the orders list several times a day to find what needs packing. You may give such a queue a tab above the table. Pass a list of tabs to `tabs` and make each one with `Tab::new`:

```rs title="src/admin/resources/orders.rs" preview="The Pending tab open between All and Shipped, with one pending order."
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
        form.components([TextInput::new(Order::number).required()])
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table
            .columns([TextColumn::new(Order::number).searchable()])
            .tabs([
                Tab::new("all"),
                Tab::new("pending").filter(Order::status, OrderStatus::Pending),
                Tab::new("shipped").filter(Order::status, OrderStatus::Shipped),
            ])
    }
}
```

These tabs are the same for everyone. If people want to keep a search or a sort of their own, let them [save a view](#saved-views).

## Choosing a tab's records

A tab without a condition shows every record. To show the records with one value, pass the column and the value to `filter`. For the records without a value, pass `None`.

If you need more than one value, use `constraint`. You may combine conditions, and a record must meet all of them. This tab holds the orders that still have to leave the warehouse:

```rs title="src/admin/resources/orders.rs" preview="A Waiting to ship tab over two orders."
Tab::new("to_ship")
    .label("Waiting to ship")
    .constraint(
        Order::status,
        Is::OneOf(vec![OrderStatus::Pending, OrderStatus::Processing]),
    )
    .constraint(Order::shipped_at, Is::Null),
```

A constraint may also compare a number or a date. To keep the values between two bounds, add a constraint for each:

```rs title="src/admin/resources/orders.rs"
Tab::new("medium")
    .label("$100 to $500")
    .constraint(Order::total, Is::AtLeast(Decimal::from(100)))
    .constraint(Order::total, Is::Below(Decimal::from(500))),
Tab::new("large")
    .label("$500 and more")
    .constraint(Order::total, Is::AtLeast(Decimal::from(500))),
```

Here is what you may check with a constraint:

| Condition | Keeps |
|---|---|
| `Is::Null`, `Is::NotNull` | Records without a value, or with one. |
| `Is::Above`, `Is::AtLeast` | Greater values. The second includes the bound. |
| `Is::Below`, `Is::AtMost` | Smaller values. The second includes the bound. |
| `Is::OneOf` | Any of the values you list. |

### Changing the query yourself

Some conditions depend on the time or on the user. In that case, change the query for each request using `scope`. This tab shows the orders that have waited for more than three days:

```rs title="src/admin/resources/orders.rs"
Tab::new("late")
    .constraint(Order::shipped_at, Is::Null)
    .scope(|query: Builder<Order>| {
        query.filter(Order::placed_at.lt(Timestamp::now() - 3.days()))
    }),
```

If the condition depends on the user, use `query_with`. Its function also receives the user, so you may use it to show the orders assigned to them, for example. If you use both, both apply.

## Naming and counting

By default, a tab's text comes from its name. For example, `needs_review` becomes "Needs review". You may write your own using `label` and add an `icon`.

To show how many records are waiting, use `badge_count`. The badge is gray unless you choose a `badge_color`, and it stays gray while the tab is empty:

```rs title="src/admin/resources/orders.rs" preview="A Pending tab with a clock and an amber count of 1."
Tab::new("pending")
    .filter(Order::status, OrderStatus::Pending)
    .icon(Icon::Clock)
    .badge_count()
    .badge_color(Color::Warning),
```

Halogen counts all the tabs in one query after the page opens, so a slow count doesn't hold up the list. If the table has a [count limit](sorting-and-pagination.md#limiting-the-count), a badge stops there too. If the query fails, the tabs show no badges and Laravel reports the error.

## Opening another tab first

By default, the list opens on the first tab. To open another one, pass its name to `default_tab`:

```rs title="src/admin/resources/orders.rs" preview="The All tab open after the Pending tab, over three orders and their statuses."
fn table(table: Table<Order>) -> Table<Order> {
    table
        .columns((
            TextColumn::new(Order::number),
            TextColumn::new(Order::status),
        ))
        .tabs([
            Tab::new("pending").filter(Order::status, OrderStatus::Pending),
            Tab::new("all"),
        ])
        .default_tab("all")
}
```

Use the tab's name here, not its label. If no tab has that name, the panel doesn't start.

The address of the page holds the open tab, so you may link to it from anywhere in your app, as in `/admin/orders?tab=pending`.

## Testing a tab

You may test that a tab holds the right records by opening it in a test:

```rs title="tests/orders.rs"
use app::admin::resources::OrderResource;
use app::models::{Order, OrderStatus, User};
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_pending_tab_holds_pending_orders(
    app: Application,
) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    let pending = create!(Order::factory() { status: OrderStatus::Pending }).await?;
    let shipped = create!(Order::factory() { status: OrderStatus::Shipped }).await?;

    for (order, count) in [(&pending, 1), (&shipped, 0)] {
        app.halogen()
            .query([("tab", "pending")])
            .search(&order.number)
            .index::<OrderResource>()
            .acting_as(&staff)
            .await
            .assert_halogen()
            .assert_count_table_records(count);
    }
    Ok(())
}
```

## Saving views

A saved view lets someone return to a list the way they left it. It keeps the search, filters, sort, grouping, tab, page size and column layout under a name. Your team finds their views in the **Views** menu:

```rs title="src/admin/resources/orders.rs" preview="The open Views menu with Highest totals as the user’s default view and By country shared with the team."
table.columns((
    TextColumn::new(Order::number).searchable(),
    TextColumn::new(Order::shipping_country)
        .label("Ships to")
        .sortable(),
    TextColumn::new(Order::total).money("USD").sortable(),
))
```

The menu sits at the end of the tabs, or beside **Display** if the list has none. On a phone, it's under **Display**.

While a view is open, the menu shows its name. If the user changes the list, **Edited** shows beside the name. They may save the change into the view, or choose the view again to undo it.

The person who saved a view may rename, update or delete it. They may also make it the view that the list opens with. A link with a query string still opens what the link says.

If you remove a column or a filter from the table, a view that used it still works. Halogen leaves that part out.

### Setting up the store

Halogen keeps views in your database. The installer writes the model and its migration when you pass `--saved-views`:

```sh
laravel halogen:install --saved-views
```

The model holds a name, an owner and the state of the list:

```rs title="src/models/saved_view.rs"
use halogen::schema::props::TableState;
use laravel::db::Json;
use laravel::model::model;
use laravel::str::Ulid;
use laravel::time::Timestamp;

/// A list's state that a user keeps under a name, which the list's Views menu
/// applies.
#[model(table = "saved_views")]
#[derive(halogen::SavedViewStore)]
pub struct SavedView {
    pub id: Ulid,
    pub user_id: i64,
    pub panel: String,
    pub resource: String,
    pub name: String,
    pub state: Json<TableState>,
    pub shared: bool,
    pub is_default: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
```

Then create the table:

```sh
laravel migrate
```

Finally, register the store on your panel using `saved_views`. Pass it your model:

```rs title="src/admin/mod.rs"
.saved_views::<SavedView>()
```

Every list in the panel then has a **Views** menu, and the [command palette](../panels/command-palette.md) finds the views from any page. The palette leaves out the views of a relation manager and of a [nested resource](../resources/nested-resources.md), whose list shows the records of one parent.

### Testing a view

You may save a view in a test. This one makes a view the default and checks that the list opens with it:

```rs title="tests/orders.rs"
use halogen::testing::SavedViewChoice;

let staff = User::factory().staff().create().await?;

app.halogen()
    .query([("tab", "pending")])
    .save_view::<OrderResource>(SavedViewChoice::new("To pack").as_default())
    .acting_as(&staff)
    .await
    .assert_redirect_back();

app.halogen()
    .index::<OrderResource>()
    .acting_as(&staff)
    .await
    .assert_redirect_to("/admin/orders?tab=pending");
```

To change or delete a view, use `update_view` and `delete_view`.

### Sharing views with the team

By default, only the person who saved a view sees it. To let people share theirs, add `share_views` to the resource's policy. Here, only admins may do so:

```rs title="src/models/order.rs"
use laravel::auth::policy;

use crate::models::User;

pub struct OrderPolicy;

#[policy]
impl OrderPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    /// Admins share their views of the orders with the team.
    pub fn share_views(user: &User) -> bool {
        user.is_admin()
    }
}
```

Everyone who can open the list sees a shared view and may save a copy. Only the person who made the view can change it. If your panel has [tenants](../users/tenancy.md), a view stays within its own tenant.

## Leaving a list without views

If a list needs no views, you may remove the menu using `without_saved_views`.

With or without saved views, the browser remembers each user's last search, filters, sort and page. If a user has a default view, the list opens with that instead. To open the list fresh each time, use `without_query_persistence`:

```rs title="src/admin/resources/customers.rs"
table.without_saved_views().without_query_persistence()
```

## Available methods

| Option | Method | Does |
|---|---|---|
| Tabs | `tabs`, `Tab::new` | Show tabs above the table in the order you list them. |
| First tab | `default_tab` | Open a tab other than the first. |
| Text | `label`, `icon` | Change a tab's text and add an icon. |
| One value | `filter` | Keep the records with this value. |
| Condition | `constraint` | Keep the records that pass a comparison. |
| Query | `scope`, `query_with` | Change the query for the user or the time. |
| Count | `badge_count`, `badge_color` | Show the number of records and color its badge. |
| Views | `saved_views` | Let people save views on the panel's lists. |
| Sharing | `share_views` | Decide who may share a view. |
| No views | `without_saved_views` | Remove the menu from one table. |
| No memory | `without_query_persistence` | Forget the last search, filters, sort and page. |
