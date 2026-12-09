---
title: Save and share views
description: Let each user keep a list's query and column layout under a name, share it with the team when the policy allows, and open the list on their default view.
type: how-to
related:
  - tables/tabs
  - tables/layout
  - panels/tenancy
  - testing/tables
prerequisites:
  - tables
filament: Saved views
---

Let a member of the staff keep "Pending orders to Germany" one click away, and let an admin share "Orders over $500" with the whole team.

Before you start: a panel with at least one resource, as in [Tables](index.md).

## Store the views

A view lives in a table of your application, since `halogen` itself names no database driver. The installer writes its model and migration:

```text
laravel halogen:install --saved-views
```

The model is marked `#[halogen::saved_view(user = User)]`, which implements Halogen's store for it, with typed queries that filter each view by its owner or its sharing:

```rust,standalone_crate {title="src/models/saved_view.rs"}
# use app::*;
use halogen::schema::props::TableState;
use laravel::db::Json;
use laravel::model::model;
use laravel::str::Ulid;
use laravel::time::Timestamp;

use crate::models::User;

/// A list's state that a user keeps under a name, which the list's Views menu applies.
#[model(table = "saved_views")]
#[halogen::saved_view(user = User)]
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
# fn main() {}
```

Its migration creates the `saved_views` table with a ULID key, `user_id` under a foreign key that cascades on delete, the `panel`, the `resource`'s slug, the `name`, the `state` as JSON, `shared`, `is_default` and the timestamps, with an index on the panel, the resource and the user. Then the panel names the store:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
# use laravel::model::model;
# #[model(table = "saved_views")]
# #[halogen::saved_view(user = User)]
# pub struct SavedView {
#     pub id: laravel::str::Ulid,
#     pub user_id: i64,
#     pub panel: String,
#     pub resource: String,
#     pub name: String,
#     pub state: laravel::db::Json<halogen::schema::props::TableState>,
#     pub shared: bool,
#     pub is_default: bool,
#     pub created_at: laravel::time::Timestamp,
#     pub updated_at: laravel::time::Timestamp,
# }
use halogen::Panel;

use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel).saved_views::<SavedView>()
}
# fn main() {}
```

Every list of the panel shows a **Views** menu in its **View** menu, beside the column manager. [`halogen:doctor`](../production/doctor.md) names a missing table.

## What a view keeps

A view keeps everything the list's URL holds apart from the page: its search, column searches, filters, sort, group, tab and page size. It also keeps the [column layout](layout.md#let-users-arrange-their-columns): the columns' visibility, order, pins and widths, and the rows' density.

Applying a view writes its query to the URL, as every change of the list does, so the address shows what the list holds and a link to it opens the same list. A view's state passes through the table's whitelist as it's saved and again each time it's applied, so a view that names a filter, a column, a sort, a group or a tab the table doesn't have applies without it. A view none of whose filters the table has still keeps the table's default filters off.

## Save, rename and set a default

From the menu, a user saves the list as a view, saves the list's state into one of their own views, renames, deletes, shares or stops sharing one, and makes it their default. The menu lists the user's own views first and then those colleagues share, each in name order, and marks the view the list shows.

A user has at most one default view of a list, and marking another replaces it. A visit to the list without a query, from the navigation, the command palette or a bookmark of the bare list, goes to the default view's query, ahead of the query the browser remembers. The list's own visits stay where they are, so a user who clears the search stays on the cleared list.

## Share views with the team

Sharing takes the resource's policy's `share_views` method, which the policy may leave out. Without it, nobody shares a view of the list. With it, the users whom both `view_any` and `share_views` allow share theirs with every user of the panel:

```rust,standalone_crate {title="src/models/order.rs"}
# use app::*;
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
# fn main() {}
```

A colleague applies a shared view or saves a copy, which is theirs. Only its owner changes a view: every change is filtered by the user's key, so a change to another user's view, shared or not, answers `404`.

In a panel with [tenants](../panels/tenancy.md), each tenant's views stay apart, since a view names the tenant's own records, and a view is shared with the users of its tenant alone. The tenant's key, rather than its slug, ties a view to its tenant, so a renamed tenant keeps its views.

## Leave a list without views

`without_saved_views()` takes the **Views** menu off a list whose state nobody comes back to, or whose searches are private in themselves, such as a list searched by customers' email addresses. Its views' endpoints answer `404`:

```rust,standalone_crate
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Customer>) -> Table<Customer> {
table.without_saved_views().without_query_persistence()
# }
# fn main() {}
```

`without_query_persistence()` also keeps the browser from remembering the list's last query, so a search for a customer's address is forgotten as soon as the user leaves the list. A guest has no views, so a list open to guests shows no menu.

## The endpoints

| Request | Does |
|---|---|
| `POST {panel}/{resource}/saved-views` | Saves a view |
| `PATCH {panel}/{resource}/saved-views/{id}` | Renames it, saves the list into it, shares it or makes it the default |
| `DELETE {panel}/{resource}/saved-views/{id}` | Deletes it |

Each sits under the tenant's path in a panel with tenants, behind the list's own `view_any`, and answers with a redirect back to the list. Each change waits until no other request is in flight, so another response doesn't swallow its toast. [Test tables](../testing/tables.md) shows how a test saves, changes and applies views.

## See also

- Guide: [Lay out a table on every screen](layout.md)
- Guide: [Add tabs to a list](tabs.md)
- Guide: [Multi-tenancy](../panels/tenancy.md)
- Testing: [Test tables](../testing/tables.md)
