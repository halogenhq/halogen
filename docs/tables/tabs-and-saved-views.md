---
title: Tabs & Saved Views
description: Give a queue its own tab and let people save the way they like to see a list.
---

## Introduction

Your team may open the orders list several times a day to find what needs packing. You may give such a queue a tab above the table. Pass a list of tabs to :rust[`tabs`]:go[`Tabs`]:php[`tabs`] and make each one with :rust[`Tab::new`]:go[`table.NewTab`]:php[`Tab::make`]:

::include[../../rust/examples/shop/docs/tables/src/saved_views/tabs.rs#tables/saved-views/tabs-1]{meta='title="src/admin/resources/orders.rs" preview="The Pending tab open between All and Shipped, with one pending order."'}

::include[../../go/examples/shop/docs/tables/saved-views/tabs/admin/orders.go#tables/saved-views/tabs-1]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/app/Tables/Tabs/OrderResource.php#tables/saved-views/tabs-1]{meta='title="app/Admin/OrderResource.php"'}

The team shares these tabs. If people want to keep a search or a sort of their own, let them [save a view](#saved-views).

## Choosing a tab's records

A tab without a condition shows every record. To show the records with one value, pass the column and the value to :rust[`filter`]:go[`Filter`]:php[`filter`]. For the records without a value, pass :rust[`None`]:go[`nil`]:php[`null`].

If you need more than one value, :rust[use `constraint`]:go[use `Constraint`]:php[pass a list]. You may combine conditions, and a record must meet all of them. This tab holds the orders that still have to leave the warehouse:

::include[../../rust/examples/shop/docs/tables/src/saved_views/tabs.rs#tables/saved-views/tabs-2]{meta='title="src/admin/resources/orders.rs" preview="A Waiting to ship tab over two orders."'}

::include[../../go/examples/shop/docs/tables/saved-views/tabs/admin/queues.go#tables/saved-views/tabs-2]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/tables/tabs-and-saved-views.php#tables/saved-views/tabs-2]{meta='title="app/Admin/OrderResource.php"'}

:rust[A constraint may also compare a number or a date. To keep the values between two bounds, add a constraint for each]:go[A constraint may also compare a number or a date. To keep the values between two bounds, add a constraint for each]:php[For any other condition, add it to the query using `queryUsing`. These tabs keep the values between two bounds]:

::include[../../rust/examples/shop/docs/tables/src/saved_views/tabs.rs#tables/saved-views/tabs-bounds]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/tables/saved-views/tabs/admin/queues.go#tables/saved-views/tabs-bounds]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/tables/tabs-and-saved-views.php#tables/saved-views/tabs-bounds]{meta='title="app/Admin/OrderResource.php"'}

:::rust
Here is what you may check with a constraint:

| Condition | Keeps |
|---|---|
| `Is::Null`, `Is::NotNull` | Records without a value, or with one. |
| `Is::Above`, `Is::AtLeast` | Greater values. The second includes the bound. |
| `Is::Below`, `Is::AtMost` | Smaller values. The second includes the bound. |
| `Is::OneOf` | Any of the values you list. |
:::

:::go
Here is what you may check with a constraint:

| Condition | Keeps |
|---|---|
| `IsNull`, `IsNotNull` | Records without a value, or with one. |
| `IsAbove`, `IsAtLeast` | Greater values. The second includes the bound. |
| `IsBelow`, `IsAtMost` | Smaller values. The second includes the bound. |
| `IsOneOf` | Any of the values you list. |
:::

### Changing the query yourself

Some conditions depend on the time or on the user. In that case, change the query for each request using :rust[`scope`]:go[`Scope`]:php[the same method]. This tab shows the orders that have waited for more than three days:

::include[../../rust/examples/shop/docs/tables/src/saved_views/tabs.rs#tables/saved-views/tabs-3]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/tables/saved-views/tabs/late/orders.go#tables/saved-views/tabs-3]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/tables/tabs-and-saved-views.php#tables/saved-views/tabs-3]{meta='title="app/Admin/OrderResource.php"'}

:rust[If the condition depends on the user, use `query_with`. Its function also receives the user, so you may use it]:go[If the condition depends on the user, use `QueryFunc`. Its function receives the request's context, the query and the user, so you may use it]:php[You may also read the signed-in user with `Auth::user()`,] to show the orders assigned to them, for example.:rust[ If you use both, both apply.]:go[ If you use both, both apply.]

## Naming and counting

By default, a tab's text comes from its name. For example, `needs_review` becomes "Needs review". You may write your own using :rust[`label`]:go[`Label`]:php[`label`] and add an :rust[`icon`]:go[`Icon`]:php[`icon`].

To show how many records are waiting, use :rust[`badge_count`]:go[`BadgeCount`]:php[`badgeCount`]. The badge is gray unless you choose a :rust[`badge_color`]:go[`BadgeColor`]:php[`badgeColor`], and it stays gray while the tab is empty:

::include[../../rust/examples/shop/docs/tables/src/saved_views/tabs.rs#tables/saved-views/tabs-badge]{meta='title="src/admin/resources/orders.rs" preview="A Pending tab with a clock and an amber count of 1."'}

::include[../../go/examples/shop/docs/tables/saved-views/tabs/admin/queues.go#tables/saved-views/tabs-badge]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/tables/tabs-and-saved-views.php#tables/saved-views/tabs-badge]{meta='title="app/Admin/OrderResource.php"'}

Halogen counts all the tabs in one query after the page opens, so a slow count doesn't hold up the list. If the table has a [count limit](sorting-and-pagination.md#limiting-the-count), a badge stops there too. If the query fails, the tabs show no badges and Laravel reports the error.

## Opening another tab first

By default, the list opens on the first tab. To open another one, pass its name to :rust[`default_tab`]:go[`DefaultTab`]:php[`defaultTab`]:

::include[../../rust/examples/shop/docs/tables/src/saved_views/tabs.rs#tables/saved-views/tabs-4]{meta='title="src/admin/resources/orders.rs" preview="The All tab open after the Pending tab, over three orders and their statuses."'}

::include[../../go/examples/shop/docs/tables/saved-views/tabs/admin/orders.go#tables/saved-views/tabs-4]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/tables/tabs-and-saved-views.php#tables/saved-views/tabs-4]{meta='title="app/Admin/OrderResource.php"'}

Use the tab's name here, not its label. If no tab has that name, the panel doesn't start.

The address of the page holds the open tab, so you may link to it from anywhere in your app, as in `/admin/orders?tab=pending`.

## Showing a tab to some users [#visible-for]

If a queue belongs to some of your users, pass a policy ability to :rust[`visible_for`]:go[`VisibleFor`]:php[`visibleFor`]. The ability receives the user without a record. This tab is for the admins, who alone see what a product costs:

::include[../../rust/examples/shop/docs/tables/src/saved_views/tabs.rs#tables/saved-views/tabs-visible-for]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/tables/saved-views/tabs/admin/queues.go#tables/saved-views/tabs-visible-for]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/tables/tabs-and-saved-views.php#tables/saved-views/tabs-visible-for]{meta='title="app/Admin/ProductResource.php"'}

Halogen checks the ability on every request. For a user who doesn't pass, the list has no such tab. A link or a saved view that opens it shows the first tab that they see, and so does the list when the tab is its default. The API and MCP refuse it.

:::warning
This tidies the list, and the same records stay within reach through the other tabs. To keep records from a user, use the [policy and the query](../users/authorization.md).
:::

## Testing a tab

You may test that a tab holds the right records by opening it in a test:

::include[../../rust/examples/shop/docs/tables/tests/samples/saved_views.rs#tables/saved-views/tabs-5]{meta='title="tests/orders.rs"'}

::include[../../go/examples/shop/docs/tables/saved-views/tabs/tests/orders_test.go#tables/saved-views/tabs-5]{meta='title="tests/orders_test.go"'}

::include[../../php/examples/shop/tests/Samples/PendingTabTest.php#tables/saved-views/tabs-5]{meta='title="tests/Feature/PendingTabTest.php"'}

## Saving views [#saved-views]

A saved view lets someone return to a list the way they left it. It keeps the search, filters, sort, grouping, tab, page size and column layout under a name. Your team finds their views in the **Views** menu:

::include[../../rust/examples/shop/docs/tables/src/saved_views/mod.rs#tables/saved-views/views]{meta='title="src/admin/resources/orders.rs" preview="The open Views menu with Highest totals as the user’s default view and By country shared with the team."'}

::include[../../go/examples/shop/docs/tables/saved-views/admin/orders.go#tables/saved-views/views]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/tables/tabs-and-saved-views.php#tables/saved-views/views]{meta='title="app/Admin/OrderResource.php"'}

The menu sits at the end of the tabs, or beside **Display** if the list has none. On a phone, it's under **Display**.

While a view is open, the menu shows its name. If the user changes the list, **Edited** shows beside the name. They may save the change into the view, or choose the view again to undo it.

The person who saved a view may rename, update or delete it. They may also make it the view that the list opens with. A link with a query string still opens what the link says.

If you remove a column or a filter from the table, a view that used it still works. Halogen leaves that part out.

### Setting up the store

Halogen keeps views in your database. The installer writes :rust[the model and its migration]:go[the migration]:php[a panel that keeps them, and the migration] when you pass `--saved-views`:

:::rust
```sh
laravel halogen:install --saved-views
```
:::

:::go
```sh
laravel halogen:install --saved-views
```
:::

:::php
```sh
php artisan halogen:install --saved-views
```

If you have a panel already, publish the migration alone:

```sh
php artisan vendor:publish --tag=halogen-saved-views-migrations
```
:::

:rust[The model holds a name, an owner and the state of the list:]:go[The table holds a name, an owner and the state of the list:]

::include[../../rust/examples/shop/docs/tables/src/saved_views/mod.rs#tables/saved-views/2]{meta='title="src/models/saved_view.rs"'}

::include[../../go/examples/shop/database/migrations/migrations.go#tables/saved-views/2]{meta='title="database/migrations/migrations.go"'}

Then create the table:

:::rust
```sh
laravel migrate
```
:::

:::go
```sh
laravel migrate
```
:::

:::php
```sh
php artisan migrate
```
:::

Finally, :rust[register the store on your panel]:go[register the store on your panel]:php[turn the views on for your panel] using :rust[`saved_views`. Pass it your model:]:go[`SavedViews`. Pass the name of the table to `savedviews.New`:]:php[`savedViews`:]

::include[../../rust/examples/shop/docs/tables/src/saved_views/mod.rs#tables/saved-views/3]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/tables/saved-views/admin/panel.go#tables/saved-views/3]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Tables/Views/AdminPanelProvider.php#tables/saved-views/3]{meta='title="app/Providers/AdminPanelProvider.php"'}

Every list in the panel then has a **Views** menu, and the [command palette](../panels/command-palette.md) finds the views from any page. The palette leaves out the views of a relation manager and of a [nested resource](../resources/nested-resources.md), whose list shows the records of one parent.

### Testing a view

You may save a view in a test. This one makes a view the default and checks that the list opens with it:

::include[../../rust/examples/shop/docs/tables/tests/samples/saved_views.rs#tables/saved-views/views-test]{meta='title="tests/orders.rs"'}

::include[../../go/examples/shop/docs/tables/saved-views/tests/orders_test.go#tables/saved-views/views-test]{meta='title="tests/orders_test.go"'}

::include[../../php/examples/shop/tests/Samples/DefaultViewTest.php#tables/saved-views/views-test]{meta='title="tests/Feature/DefaultViewTest.php"'}

To change or delete a view, use :rust[`update_view` and `delete_view`]:go[`UpdateView` and `DeleteView`]:php[`updateView` and `deleteView`].

### Sharing views with the team

By default, only the person who saved a view sees it. To let people share theirs, add :rust[`share_views`]:go[`ShareViews`]:php[`shareViews`] to the resource's policy. Here, only admins may do so:

::include[../../rust/examples/shop/docs/tables/src/saved_views/mod.rs#tables/saved-views/4]{meta='title="src/models/order.rs"'}

::include[../../go/examples/shop/policies/policies.go#tables/saved-views/4]{meta='title="policies/policies.go"'}

::include[../../php/examples/shop/docs/app/Tables/Views/OrderPolicy.php#tables/saved-views/4]{meta='title="app/Policies/OrderPolicy.php"'}

:::go
Pass the ability to the resource as `ShareViews: policies.ShareOrderViews` in its `halogen.Policy`.
:::

Everyone who can open the list sees a shared view and may save a copy. Only the person who made the view can change it. If your panel has [tenants](../users/tenancy.md), a view stays within its own tenant.

## Leaving a list without views

If a list needs no views, you may remove the menu using :rust[`without_saved_views`]:go[`WithoutSavedViews`]:php[`withoutSavedViews`].

With or without saved views, the browser remembers each user's last search, filters, sort and page. If a user has a default view, the list opens with that instead. To open the list fresh each time, use :rust[`without_query_persistence`]:go[`WithoutQueryPersistence`]:php[`withoutQueryPersistence`]:

::include[../../rust/examples/shop/docs/tables/src/saved_views/mod.rs#tables/saved-views/5]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/tables/saved-views/admin/customers.go#tables/saved-views/5]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/tables/tabs-and-saved-views.php#tables/saved-views/5]{meta='title="app/Admin/CustomerResource.php"'}

## Available methods

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Tabs | `tabs`, `Tab::new` | `Tabs`, `NewTab` | `tabs`, `Tab::make` | Show tabs above the table in the order you list them. |
| First tab | `default_tab` | `DefaultTab` | `defaultTab` | Open a tab other than the first. |
| Text | `label`, `icon` | `Label`, `Icon` | `label`, `icon` | Change a tab's text and add an icon. |
| Some users | `visible_for` | `VisibleFor` | `visibleFor` | Show the tab only to the users who pass an ability. |
| One value | `filter` | `Filter` | `filter` | Keep the records with this value. |
| Condition | `constraint` | `Constraint` | | Keep the records that pass a comparison. |
| Query | `scope`, `query_with` | `Scope`, `QueryFunc` | `queryUsing` | Change the query for the user or the time. |
| Count | `badge_count`, `badge_color` | `BadgeCount`, `BadgeColor` | `badgeCount`, `badgeColor` | Show the number of records and color its badge. |
| Views | `saved_views` | `SavedViews`, `savedviews.New` | `savedViews` | Let people save views on the panel's lists. |
| Sharing | `share_views` | `ShareViews` | `shareViews` | Decide who may share a view. |
| No views | `without_saved_views` | `WithoutSavedViews` | `withoutSavedViews` | Remove the menu from one table. |
| No memory | `without_query_persistence` | `WithoutQueryPersistence` | `withoutQueryPersistence` | Forget the last search, filters, sort and page. |
