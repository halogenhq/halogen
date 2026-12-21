---
title: Tabs and saved views
description: Offer named queues on tabs and let users save a list’s query and column layout.
type: how-to
related:
  - tables/search
  - tables/filters
  - tables/layout
  - resources/list-page
---

Use tabs for queues you define and saved views for combinations that people choose themselves.

::include[../../rust/examples/shop/docs/tables/src/saved_views/tabs.rs#tables/saved-views/tabs-1]{meta='title="src/admin/resources/orders.rs" preview="Orders 10263, 10264 and 10265 under the tabs All, Pending, Processing and Shipped with their icons, open on All, with a count of 1 on Pending and on Processing."'}

::include[../../go/examples/shop/docs/tables/saved-views/tabs/admin/orders.go#tables/saved-views/tabs-1]{meta='title="admin/orders.go"'}

## Tabs

| Option | Rust | Go | Does |
|---|---|---|---|
| Queues | `tabs` | `Tabs` | Show the tabs in declaration order. |
| Title | `label`, `icon` | `Label`, `Icon` | Replace the tab’s name and add an icon. |
| Condition | `filter`, `constraint` | `Filter`, `Constraint` | Match a field value or apply a comparison. |
| Presence | `Is::Null`, `Is::NotNull` | `IsNull`, `IsNotNull` | Check whether a field has a value. |
| Bounds | `Is::Above`, `Is::AtLeast`, `Is::Below`, `Is::AtMost` | `IsAbove`, `IsAtLeast`, `IsBelow`, `IsAtMost` | Set an exclusive or inclusive bound. |
| Membership | `Is::OneOf` | `IsOneOf` | Match any listed value. |
| Custom condition | `query_with` | `QueryFunc` | Narrow the query further for the user. |
| Badge | `badge_count`, `badge_color` | `BadgeCount`, `BadgeColor` | Count the tab’s records and choose the badge color. |
| Initial tab | `default_tab` | `DefaultTab` | Open a declared tab by name. Otherwise the first opens. |

Combine conditions when both must hold. For a condition that depends on the user or several fields, use a query callback.

::include[../../rust/examples/shop/docs/tables/src/saved_views/tabs.rs#tables/saved-views/tabs-2]

::include[../../go/examples/shop/docs/tables/saved-views/tabs/admin/orders.go#tables/saved-views/tabs-2]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/tables/src/saved_views/tabs.rs#tables/saved-views/tabs-3]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/tables/saved-views/tabs/late/orders.go#tables/saved-views/tabs-3]{meta='title="admin/orders.go"'}

### Open another tab first

Use the tab’s name even when its visible label changes. A name outside the declared tabs fails the boot check.

::include[../../rust/examples/shop/docs/tables/src/saved_views/tabs.rs#tables/saved-views/tabs-4]{meta='preview="The Pending and All tabs with All selected above orders 10263, 10264 and 10265 and their statuses."'}

::include[../../go/examples/shop/docs/tables/saved-views/tabs/admin/orders.go#tables/saved-views/tabs-4]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/tables/tests/samples/saved_views.rs#tables/saved-views/tabs-5]{meta='title="tests/orders.rs"'}

::include[../../go/examples/shop/docs/tables/saved-views/tabs/tests/orders_test.go#tables/saved-views/tabs-5]{meta='title="tests/orders_test.go"'}

## Saved views

A view keeps the query and column layout under a name. The owner can rename it, replace its contents, delete it or make it the default. The default applies when the list opens without a query.

:::rust
Create the table for the model that derives `SavedViewStore`. Register the model with `Panel::saved_views`.
:::

:::go
Create the store’s table in a migration. Pass `savedviews.New` the same table name and register the store with `Panel.SavedViews`.
:::

::include[../../rust/examples/shop/docs/tables/src/saved_views.rs#tables/saved-views/2]{meta='title="src/models/saved_view.rs"'}

::include[../../go/examples/shop/database/migrations/migrations.go#tables/saved-views/2]{meta='title="database/migrations/migrations.go"'}

::include[../../rust/examples/shop/docs/tables/src/saved_views.rs#tables/saved-views/3]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/tables/saved-views/admin/panel.go#tables/saved-views/3]{meta='title="admin/panel.go"'}

### Share views with the team

The resource policy must allow :rust[`share_views`]:go[`ShareViews`]. Other users can apply a shared view or save their own copy. Only the owner can change it. Views stay within the tenant.

::include[../../rust/examples/shop/docs/tables/src/saved_views.rs#tables/saved-views/4]{meta='title="src/models/order.rs"'}

::include[../../go/examples/shop/policies/policies.go#tables/saved-views/4]{meta='title="policies/policies.go"'}

### Leave a list without views

Use :rust[`without_saved_views`]:go[`WithoutSavedViews`] to remove **Views** from one table. The browser also remembers a user’s last query independently. Set :rust[`without_query_persistence`]:go[`WithoutQueryPersistence`] to forget it when they leave.

::include[../../rust/examples/shop/docs/tables/src/saved_views.rs#tables/saved-views/5]

::include[../../go/examples/shop/docs/tables/saved-views/admin/customers.go#tables/saved-views/5]{meta='title="admin/customers.go"'}
